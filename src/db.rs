//! Lapisan SQLite Hariku.
//!

use crate::models::{
    ActivityInterval, AppProcessSession, FocusSegment, MusicEndReason, MusicSession,
};
use rusqlite::{params, Connection};
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;

/// Versi skema saat ini. Migrasi dilakukan bertahap berdasarkan
/// PRAGMA user_version, bukan dengan menghapus data pengguna.
const SCHEMA_VERSION: i64 = 3;

/// Lapisan database tipis di atas satu koneksi SQLite.
pub struct Db {
    conn: Connection,
}

impl Db {
    /// Membuka (dan bila perlu membuat) database pada `path`.
    /// Direktori induk dibuat otomatis bila belum ada.
    pub fn open(path: &Path) -> Result<Self, rusqlite::Error> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).ok();
            }
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    /// Membuat tabel pada instalasi baru atau menaikkan versi skema.
    /// Sekarang baru versi 1; fungsi ini sengaja dipisah supaya migrasi
    fn migrate(&self) -> Result<(), rusqlite::Error> {
        let version: i64 = self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version >= SCHEMA_VERSION {
            return Ok(());
        }
        if version < 1 {
            self.conn.execute_batch(
                "
            CREATE TABLE IF NOT EXISTS focus_sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                app_id TEXT NOT NULL,
                window_title TEXT,
                started_at INTEGER NOT NULL,
                ended_at INTEGER NOT NULL,
                day TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_focus_day ON focus_sessions(day);
            CREATE INDEX IF NOT EXISTS idx_focus_app ON focus_sessions(app_id);

            CREATE TABLE IF NOT EXISTS music_sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                player TEXT NOT NULL,
                track_id TEXT NOT NULL DEFAULT '',
                title TEXT NOT NULL,
                artist TEXT NOT NULL DEFAULT '',
                album TEXT NOT NULL DEFAULT '',
                length_us INTEGER NOT NULL DEFAULT 0,
                started_at INTEGER NOT NULL,
                ended_at INTEGER NOT NULL,
                played_seconds INTEGER NOT NULL DEFAULT 0,
                end_reason TEXT NOT NULL,
                is_replay INTEGER NOT NULL DEFAULT 0,
                day TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_music_day ON music_sessions(day);
            CREATE INDEX IF NOT EXISTS idx_music_track ON music_sessions(title, artist);

            CREATE TABLE IF NOT EXISTS activity_intervals (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                started_at INTEGER NOT NULL,
                ended_at INTEGER NOT NULL,
                day TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_activity_day ON activity_intervals(day);

            CREATE TABLE IF NOT EXISTS notes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                day TEXT NOT NULL,
                mood TEXT,
                body TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_notes_day ON notes(day);

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
            )?;
        }
        if version < 2 {
            // v2 menambah pencatat aplikasi terbuka berdasarkan proses.
            self.conn.execute_batch(
                "
                CREATE TABLE IF NOT EXISTS app_sessions (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    app_id TEXT NOT NULL,
                    started_at INTEGER NOT NULL,
                    ended_at INTEGER NOT NULL,
                    day TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_app_sessions_day ON app_sessions(day);
                CREATE INDEX IF NOT EXISTS idx_app_sessions_app ON app_sessions(app_id);
                ",
            )?;
        }
        if version < 3 {
            // v3 menambah kolom art_url pada sesi musik untuk cover.
            self.conn.execute(
                "ALTER TABLE music_sessions ADD COLUMN art_url TEXT NOT NULL DEFAULT ''",
                [],
            )?;
        }
        self.conn
            .pragma_update(None, "user_version", SCHEMA_VERSION)?;
        Ok(())
    }

    // --- Penulisan sesi dari daemon ---

    pub fn insert_focus_segment(&self, seg: &FocusSegment) -> Result<usize, rusqlite::Error> {
        if seg.seconds() <= 0 {
            return Ok(0);
        }
        self.conn.execute(
            "INSERT INTO focus_sessions (app_id, window_title, started_at, ended_at, day)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                seg.app_id,
                seg.window_title,
                seg.started_at,
                seg.ended_at,
                seg.day
            ],
        )
    }

    pub fn insert_process_session(&self, s: &AppProcessSession) -> Result<usize, rusqlite::Error> {
        if s.seconds() <= 0 {
            return Ok(0);
        }
        self.conn.execute(
            "INSERT INTO app_sessions (app_id, started_at, ended_at, day)
             VALUES (?1, ?2, ?3, ?4)",
            params![s.app_id, s.started_at, s.ended_at, s.day],
        )
    }

    pub fn insert_music_session(&self, s: &MusicSession) -> Result<usize, rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO music_sessions
             (player, track_id, title, artist, album, length_us, started_at, ended_at,
              played_seconds, end_reason, is_replay, art_url, day)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                s.player,
                s.track_id,
                s.title,
                s.artist,
                s.album,
                s.length_us,
                s.started_at,
                s.ended_at,
                s.played_seconds,
                s.end_reason.as_str(),
                s.is_replay as i64,
                s.art_url,
                s.day
            ],
        )
    }

    pub fn insert_activity_interval(
        &self,
        iv: &ActivityInterval,
    ) -> Result<usize, rusqlite::Error> {
        if iv.seconds() <= 0 {
            return Ok(0);
        }
        self.conn.execute(
            "INSERT INTO activity_intervals (kind, started_at, ended_at, day)
             VALUES (?1, ?2, ?3, ?4)",
            params![iv.kind.as_str(), iv.started_at, iv.ended_at, iv.day],
        )
    }

    // --- Settings ---

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, rusqlite::Error> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<usize, rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
    }

    /// Status pause perekaman. Disimpan di database supaya bertahan
    /// saat daemon restart, dan bisa dibalik oleh CLI, dashboard,
    pub fn is_paused(&self) -> bool {
        self.get_setting("paused")
            .ok()
            .flatten()
            .map(|v| v == "1")
            .unwrap_or(false)
    }

    pub fn set_paused(&self, paused: bool) -> Result<(), rusqlite::Error> {
        self.set_setting("paused", if paused { "1" } else { "0" })?;
        Ok(())
    }

    /// Daftar aplikasi privat: durasinya tetap dicatat, tetapi judul
    /// window dibuang sebelum disimpan.
    pub fn private_apps(&self) -> Vec<String> {
        match self.get_setting("private_apps") {
            Ok(Some(raw)) => serde_json::from_str(&raw).unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    pub fn set_private_apps(&self, apps: &[String]) -> Result<(), rusqlite::Error> {
        let raw = serde_json::to_string(apps).unwrap_or_else(|_| "[]".to_string());
        self.set_setting("private_apps", &raw)?;
        Ok(())
    }

    // --- Jurnal ---

    pub fn add_note(
        &self,
        day: &str,
        mood: Option<&str>,
        body: &str,
        created_at: i64,
    ) -> Result<usize, rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO notes (day, mood, body, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![day, mood, body, created_at],
        )
    }

    pub fn notes_for_day(&self, day: &str) -> Result<Vec<NoteRow>, rusqlite::Error> {
        self.query_notes(
            "SELECT day, mood, body, created_at FROM notes WHERE day = ?1 ORDER BY created_at",
            params![day],
        )
    }

    pub fn notes_for_month(&self, month: &str) -> Result<Vec<NoteRow>, rusqlite::Error> {
        self.query_notes(
            "SELECT day, mood, body, created_at FROM notes WHERE substr(day,1,7) = ?1 ORDER BY day, created_at",
            params![month],
        )
    }

    fn query_notes(
        &self,
        sql: &str,
        args: impl rusqlite::Params,
    ) -> Result<Vec<NoteRow>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map(args, |row| {
            Ok(NoteRow {
                day: row.get(0)?,
                mood: row.get(1)?,
                body: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    // --- Penghapusan (privasi pengguna) ---

    /// Menghapus semua data pada satu hari. Mengembalikan jumlah baris
    /// terhapus per tabel untuk dilaporkan ke pengguna.
    pub fn delete_by_day(&self, day: &str) -> Result<DeleteCounts, rusqlite::Error> {
        Ok(DeleteCounts {
            focus: self
                .conn
                .execute("DELETE FROM focus_sessions WHERE day = ?1", params![day])?,
            music: self
                .conn
                .execute("DELETE FROM music_sessions WHERE day = ?1", params![day])?,
            activity: self.conn.execute(
                "DELETE FROM activity_intervals WHERE day = ?1",
                params![day],
            )?,
            notes: self
                .conn
                .execute("DELETE FROM notes WHERE day = ?1", params![day])?,
            processes: self
                .conn
                .execute("DELETE FROM app_sessions WHERE day = ?1", params![day])?,
        })
    }

    /// Menghapus data satu aplikasi berdasarkan app_id fokus atau
    /// nama player musik yang sama persis.
    pub fn delete_by_app(&self, app_id: &str) -> Result<DeleteCounts, rusqlite::Error> {
        Ok(DeleteCounts {
            focus: self.conn.execute(
                "DELETE FROM focus_sessions WHERE app_id = ?1",
                params![app_id],
            )?,
            music: self.conn.execute(
                "DELETE FROM music_sessions WHERE player = ?1",
                params![app_id],
            )?,
            activity: 0,
            notes: 0,
            processes: self.conn.execute(
                "DELETE FROM app_sessions WHERE app_id = ?1",
                params![app_id],
            )?,
        })
    }

    // --- Laporan ---

    fn sum_where(&self, sql: &str, args: impl rusqlite::Params) -> i64 {
        let mut stmt = match self.conn.prepare(sql) {
            Ok(s) => s,
            Err(_) => return 0,
        };
        stmt.query_row(args, |row| row.get::<_, Option<i64>>(0))
            .ok()
            .flatten()
            .unwrap_or(0)
    }

    fn top_apps(&self, day_filter: &str, value: &str) -> Vec<AppTotal> {
        // day_filter adalah kondisi SQL statis dari kode sendiri
        // ("day = ?1" atau "substr(day,1,7) = ?1"), bukan input pengguna,
        let sql = format!(
            "SELECT app_id, SUM(ended_at - started_at) AS secs, COUNT(*) AS segs
             FROM focus_sessions WHERE {day_filter}
             GROUP BY app_id ORDER BY secs DESC LIMIT 10"
        );
        let mut stmt = match self.conn.prepare(&sql) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let apps = stmt
            .query_map(params![value], |row| {
                Ok(AppTotal {
                    app_id: row.get(0)?,
                    seconds: row.get(1)?,
                    segments: row.get(2)?,
                    example_title: None,
                })
            })
            .ok();
        let mut out: Vec<AppTotal> = match apps {
            Some(rows) => rows.filter_map(|r| r.ok()).collect(),
            None => Vec::new(),
        };
        // Judul contoh diambil terpisah per aplikasi agar query utama tetap
        // sederhana dan judul privat (NULL) tidak pernah bocor.
        for app in out.iter_mut() {
            let filter2 = day_filter.replace("?1", "?2");
            let sql_t = format!(
                "SELECT window_title FROM focus_sessions
                 WHERE app_id = ?1 AND {filter2} AND window_title IS NOT NULL
                 ORDER BY started_at DESC LIMIT 1"
            );
            if let Ok(mut st) = self.conn.prepare(&sql_t) {
                app.example_title = st
                    .query_row(rusqlite::params![app.app_id, value], |row| {
                        row.get::<_, String>(0)
                    })
                    .ok();
            }
        }
        out
    }

    fn top_tracks(&self, day_filter: &str, value: &str) -> Vec<TrackTotal> {
        let sql = format!(
            "SELECT title, artist, played_seconds, end_reason, is_replay, art_url
             FROM music_sessions WHERE {day_filter} ORDER BY started_at DESC"
        );
        let mut stmt = match self.conn.prepare(&sql) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows: Vec<(String, String, i64, String, i64, String)> =
            match stmt.query_map(params![value], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            }) {
                Ok(mapped) => mapped.filter_map(|r| r.ok()).collect(),
                Err(_) => Vec::new(),
            };
        let mut totals: HashMap<(String, String), TrackTotal> = HashMap::new();
        for (title, artist, played, reason, is_replay, art_url) in rows {
            let entry = totals
                .entry((title.clone(), artist.clone()))
                .or_insert(TrackTotal {
                    title,
                    artist,
                    played_seconds: 0,
                    plays: 0,
                    skips: 0,
                    completions: 0,
                    replays: 0,
                    art_url: None,
                });
            entry.played_seconds += played;
            entry.plays += 1;
            if reason == "skipped" {
                entry.skips += 1;
            }
            if reason == "completed" {
                entry.completions += 1;
            }
            entry.replays += is_replay;
            if entry.art_url.is_none() && !art_url.is_empty() {
                entry.art_url = crate::icons::art_to_data_uri(&art_url);
            }
        }
        let mut out: Vec<TrackTotal> = totals.into_values().collect();
        out.sort_by(|a, b| {
            b.played_seconds
                .cmp(&a.played_seconds)
                .then_with(|| a.title.cmp(&b.title))
        });
        out.truncate(10);
        out
    }

    fn opened_apps(&self, day_filter: &str, value: &str) -> Vec<OpenedAppTotal> {
        let sql = format!(
            "SELECT app_id, SUM(ended_at - started_at) AS secs, COUNT(*) AS sessions
             FROM app_sessions WHERE {day_filter}
             GROUP BY app_id ORDER BY secs DESC, app_id ASC LIMIT 20"
        );
        let mut collected: Vec<OpenedAppTotal> = match self.conn.prepare(&sql) {
            Ok(mut stmt) => match stmt.query_map(params![value], |row| {
                Ok(OpenedAppTotal {
                    app_id: row.get(0)?,
                    seconds: row.get(1)?,
                    sessions: row.get(2)?,
                    icon: None,
                })
            }) {
                Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
                Err(_) => Vec::new(),
            },
            Err(_) => Vec::new(),
        };
        for app in &mut collected {
            app.icon = crate::icons::app_icon_data_uri(&app.app_id);
        }
        collected
    }

    fn project_totals(&self, day: &str) -> Vec<ProjectTotal> {
        let mut totals: HashMap<(String, String), i64> = HashMap::new();
        let rows = (|| -> Result<Vec<(String, String, i64)>, rusqlite::Error> {
            let mut stmt = self.conn.prepare(
                "SELECT app_id, window_title, ended_at - started_at
                 FROM focus_sessions WHERE day = ?1 AND window_title IS NOT NULL",
            )?;
            let mapped = stmt.query_map(params![day], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })?;
            let mut out = Vec::new();
            for r in mapped {
                out.push(r?);
            }
            Ok(out)
        })();
        if let Ok(rows) = rows {
            for (app_id, title, secs) in rows {
                if secs <= 0 {
                    continue;
                }
                if let Some(folder) = parse_project_folder(&app_id, &title) {
                    *totals.entry((folder, app_id)).or_insert(0) += secs;
                }
            }
        }
        let mut out: Vec<ProjectTotal> = totals
            .into_iter()
            .map(|((folder, app_id), seconds)| ProjectTotal {
                icon: crate::icons::app_icon_data_uri(&app_id),
                folder,
                app_id,
                seconds,
            })
            .collect();
        out.sort_by(|a, b| {
            b.seconds
                .cmp(&a.seconds)
                .then_with(|| a.folder.cmp(&b.folder))
        });
        out
    }

    /// Ringkasan satu hari untuk tile dashboard dan CLI `today`.
    pub fn day_summary(&self, day: &str) -> Result<DaySummary, rusqlite::Error> {
        let focus_sql =
            "SELECT COALESCE(SUM(ended_at - started_at),0) FROM focus_sessions WHERE day = ?1";
        let (first_active, last_active) = {
            let mut stmt = self.conn.prepare(
                "SELECT MIN(started_at), MAX(ended_at) FROM activity_intervals
                 WHERE day = ?1 AND kind = 'active'",
            )?;
            stmt.query_row(params![day], |row| {
                Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, Option<i64>>(1)?))
            })?
        };
        Ok(DaySummary {
            day: day.to_string(),
            active_seconds: self.sum_where(focus_sql, params![day]),
            laptop_on_seconds: self.sum_where(
                "SELECT COALESCE(SUM(ended_at - started_at),0) FROM activity_intervals WHERE day = ?1",
                params![day],
            ),
            idle_seconds: self.sum_where(
                "SELECT COALESCE(SUM(ended_at - started_at),0) FROM activity_intervals WHERE day = ?1 AND kind = 'idle'",
                params![day],
            ),
            first_active_at: first_active,
            last_active_at: last_active,
            top_apps: self.top_apps("day = ?1", day),
            top_tracks: self.top_tracks("day = ?1", day),
            opened_apps: self.opened_apps("day = ?1", day),
            projects: self.project_totals(day),
            notes: self.notes_for_day(day)?,
        })
    }

    /// Ringkasan satu bulan untuk tile "Bulan Ini" dan CLI `month`.
    /// Format bulan adalah `YYYY-MM`.
    pub fn month_summary(&self, month: &str) -> Result<MonthSummary, rusqlite::Error> {
        let active_days: i64 = {
            let mut stmt = self.conn.prepare(
                "SELECT COUNT(DISTINCT day) FROM (
                    SELECT day FROM focus_sessions WHERE substr(day,1,7) = ?1
                    UNION SELECT day FROM app_sessions WHERE substr(day,1,7) = ?1
                )",
            )?;
            stmt.query_row(params![month], |row| row.get(0))?
        };
        let top_artists = {
            let mut stmt = self.conn.prepare(
                "SELECT artist, SUM(played_seconds) AS played, COUNT(*) AS plays
                 FROM music_sessions WHERE substr(day,1,7) = ?1 AND artist <> ''
                 GROUP BY artist ORDER BY played DESC LIMIT 10",
            )?;
            let rows = stmt.query_map(params![month], |row| {
                Ok(ArtistTotal {
                    artist: row.get(0)?,
                    played_seconds: row.get(1)?,
                    plays: row.get(2)?,
                })
            })?;
            rows.filter_map(|r| r.ok()).collect()
        };
        Ok(MonthSummary {
            month: month.to_string(),
            active_days,
            focus_seconds: self.sum_where(
                "SELECT COALESCE(SUM(ended_at - started_at),0) FROM focus_sessions WHERE substr(day,1,7) = ?1",
                params![month],
            ),
            music_seconds: self.sum_where(
                "SELECT COALESCE(SUM(played_seconds),0) FROM music_sessions WHERE substr(day,1,7) = ?1",
                params![month],
            ),
            laptop_on_seconds: self.sum_where(
                "SELECT COALESCE(SUM(ended_at - started_at),0) FROM activity_intervals WHERE substr(day,1,7) = ?1",
                params![month],
            ),
            top_apps: self.top_apps("substr(day,1,7) = ?1", month),
            top_tracks: self.top_tracks("substr(day,1,7) = ?1", month),
            opened_apps: self.opened_apps("substr(day,1,7) = ?1", month),
            top_artists,
            notes: self.notes_for_month(month)?,
        })
    }

    /// Ringkasan satu tahun untuk timeline aktivitas dan streak dashboard.
    pub fn year_summary(
        &self,
        year: i64,
        reference_day: &str,
    ) -> Result<YearSummary, rusqlite::Error> {
        use chrono::Datelike;
        let year_prefix = format!("{:04}", year);
        let mut per_day: HashMap<String, i64> = HashMap::new();
        for table in ["activity_intervals", "app_sessions"] {
            let sql = format!(
                "SELECT day, SUM(ended_at - started_at) FROM {table}
                 WHERE substr(day,1,4) = ?1 GROUP BY day"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![year_prefix], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?;
            for row in rows {
                if let Ok((day, secs)) = row {
                    let entry = per_day.entry(day).or_insert(0);
                    *entry = (*entry).max(secs);
                }
            }
        }
        let mut days: Vec<YearDay> = per_day
            .into_iter()
            .filter(|(_, secs)| *secs > 0)
            .map(|(day, seconds)| YearDay { day, seconds })
            .collect();
        days.sort_by(|a, b| a.day.cmp(&b.day));
        let active: std::collections::BTreeSet<chrono::NaiveDate> = days
            .iter()
            .filter_map(|d| chrono::NaiveDate::parse_from_str(&d.day, "%Y-%m-%d").ok())
            .collect();

        let mut best_month: Option<BestMonth> = None;
        for m in 1..=12u32 {
            let month_key = format!("{:04}-{:02}", year, m);
            let count = active
                .iter()
                .filter(|d| d.year() == year as i32 && d.month() == m)
                .count() as i64;
            if count == 0 {
                continue;
            }
            let first = chrono::NaiveDate::from_ymd_opt(year as i32, m, 1).unwrap();
            let next = if m == 12 {
                chrono::NaiveDate::from_ymd_opt(year as i32 + 1, 1, 1).unwrap()
            } else {
                chrono::NaiveDate::from_ymd_opt(year as i32, m + 1, 1).unwrap()
            };
            let days_in_month = (next - first).num_days();
            let percent = (count * 100 + days_in_month / 2) / days_in_month;
            let candidate = BestMonth {
                month: month_key,
                active_days: count,
                days_in_month,
                percent,
            };
            let better = match &best_month {
                None => true,
                Some(current) => candidate.active_days > current.active_days,
            };
            if better {
                best_month = Some(candidate);
            }
        }

        let mut best_streak: i64 = 0;
        let mut run: i64 = 0;
        let mut prev: Option<chrono::NaiveDate> = None;
        for date in &active {
            run = match prev {
                Some(p) if (*date - p).num_days() == 1 => run + 1,
                _ => 1,
            };
            best_streak = best_streak.max(run);
            prev = Some(*date);
        }

        let reference = chrono::NaiveDate::parse_from_str(reference_day, "%Y-%m-%d")
            .unwrap_or_else(|_| chrono::Local::now().date_naive());
        let anchor = if active.contains(&reference) {
            Some(reference)
        } else {
            let yesterday = reference - chrono::Duration::days(1);
            if active.contains(&yesterday) {
                Some(yesterday)
            } else {
                None
            }
        };
        let mut current_streak: i64 = 0;
        if let Some(mut cursor) = anchor {
            while active.contains(&cursor) {
                current_streak += 1;
                cursor -= chrono::Duration::days(1);
            }
        }

        let monday_offset = reference.weekday().num_days_from_monday() as i64;
        let monday = reference - chrono::Duration::days(monday_offset);
        let week: Vec<bool> = (0..7)
            .map(|i| active.contains(&(monday + chrono::Duration::days(i))))
            .collect();

        Ok(YearSummary {
            year,
            total_active_days: days.len() as i64,
            days,
            best_month,
            current_streak,
            best_streak,
            week,
        })
    }

    /// Kondisi fokus terkini menurut database (segmen terakhir per hari ini).
    /// Dipakai CLI `status` dan dashboard saat daemon tidak menjawab.
    pub fn last_focus(&self) -> Result<Option<FocusSegment>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT app_id, window_title, started_at, ended_at, day
             FROM focus_sessions ORDER BY ended_at DESC LIMIT 1",
        )?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            Ok(Some(FocusSegment {
                app_id: row.get(0)?,
                window_title: row.get(1)?,
                started_at: row.get(2)?,
                ended_at: row.get(3)?,
                day: row.get(4)?,
            }))
        } else {
            Ok(None)
        }
    }
}

// --- Baris hasil laporan (serializable untuk CLI JSON dan dashboard) ---

#[derive(Debug, Clone, Serialize)]
pub struct AppTotal {
    pub app_id: String,
    pub seconds: i64,
    pub segments: i64,
    /// Judul window contoh terakhir. None pada aplikasi privat.
    pub example_title: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrackTotal {
    pub title: String,
    pub artist: String,
    pub played_seconds: i64,
    pub plays: i64,
    pub skips: i64,
    pub completions: i64,
    pub replays: i64,
    pub art_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ArtistTotal {
    pub artist: String,
    pub played_seconds: i64,
    pub plays: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoteRow {
    pub day: String,
    pub mood: Option<String>,
    pub body: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeleteCounts {
    pub focus: usize,
    pub music: usize,
    pub activity: usize,
    pub notes: usize,
    pub processes: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpenedAppTotal {
    pub app_id: String,
    pub seconds: i64,
    pub sessions: i64,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectTotal {
    pub folder: String,
    pub app_id: String,
    pub seconds: i64,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DaySummary {
    pub day: String,
    pub active_seconds: i64,
    pub laptop_on_seconds: i64,
    pub idle_seconds: i64,
    pub first_active_at: Option<i64>,
    pub last_active_at: Option<i64>,
    pub top_apps: Vec<AppTotal>,
    pub top_tracks: Vec<TrackTotal>,
    pub opened_apps: Vec<OpenedAppTotal>,
    pub projects: Vec<ProjectTotal>,
    pub notes: Vec<NoteRow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MonthSummary {
    pub month: String,
    pub active_days: i64,
    pub focus_seconds: i64,
    pub music_seconds: i64,
    pub laptop_on_seconds: i64,
    pub top_apps: Vec<AppTotal>,
    pub top_tracks: Vec<TrackTotal>,
    pub opened_apps: Vec<OpenedAppTotal>,
    pub top_artists: Vec<ArtistTotal>,
    pub notes: Vec<NoteRow>,
}

/// Mengambil nama folder project dari judul window editor.
pub fn parse_project_folder(app_id: &str, title: &str) -> Option<String> {
    let app = app_id.to_lowercase();
    let is_zed = app.contains("zed");
    let is_code_family = app.contains("antigravity")
        || app.contains("code")
        || app.contains("codium")
        || app.contains("visual studio");
    if !is_zed && !is_code_family {
        return None;
    }
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return None;
    }
    if is_zed {
        let base = trimmed.strip_suffix(" - Zed").unwrap_or(trimmed).trim();
        let mut parts: Vec<&str> = base
            .split(" · ")
            .map(|p| p.trim())
            .filter(|p| !p.is_empty())
            .collect();
        if parts.len() < 2 {
            parts = base
                .split(" - ")
                .map(|p| p.trim())
                .filter(|p| !p.is_empty())
                .collect();
        }
        if parts.len() >= 2 {
            return Some(parts[parts.len() - 1].to_string());
        }
        let only = parts.first()?;
        if only.contains('.') {
            return None;
        }
        return Some(only.to_string());
    }
    let mut parts: Vec<&str> = trimmed
        .split(" - ")
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .collect();
    if let Some(last) = parts.last() {
        let lower = last.to_lowercase();
        if lower.contains("visual studio code")
            || lower.contains("antigravity")
            || lower.contains("codium")
            || lower == "code"
        {
            parts.pop();
        }
    }
    if parts.len() >= 2 {
        return Some(parts[parts.len() - 1].to_string());
    }
    let only = parts.first()?;
    if only.contains('.') {
        return None;
    }
    Some(only.to_string())
}

#[derive(Debug, Clone, Serialize)]
pub struct YearDay {
    pub day: String,
    pub seconds: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BestMonth {
    pub month: String,
    pub active_days: i64,
    pub days_in_month: i64,
    pub percent: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct YearSummary {
    pub year: i64,
    pub total_active_days: i64,
    pub days: Vec<YearDay>,
    pub best_month: Option<BestMonth>,
    pub current_streak: i64,
    pub best_streak: i64,
    pub week: Vec<bool>,
}

/// Memastikan enum alasan akhir lagu konsisten dengan string di database.
pub fn reason_from_str(s: &str) -> MusicEndReason {
    match s {
        "completed" => MusicEndReason::Completed,
        "skipped" => MusicEndReason::Skipped,
        "restarted" => MusicEndReason::Restarted,
        "player_closed" => MusicEndReason::PlayerClosed,
        _ => MusicEndReason::Interrupted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ActivityKind as K, AppProcessSession, MusicEndReason as R};

    fn temp_db() -> (Db, std::path::PathBuf) {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path =
            std::env::temp_dir().join(format!("hariku-test-{}-{uniq}-{n}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        (Db::open(&path).unwrap(), path)
    }

    fn seg(app: &str, start: i64, end: i64, day: &str) -> FocusSegment {
        FocusSegment {
            app_id: app.to_string(),
            window_title: Some("judul".to_string()),
            started_at: start,
            ended_at: end,
            day: day.to_string(),
        }
    }

    #[test]
    fn laporan_harian_mengagregasi_aplikasi_dan_triples() {
        let (db, path) = temp_db();
        db.insert_focus_segment(&seg("code", 100, 3700, "2026-12-26"))
            .unwrap();
        db.insert_focus_segment(&seg("code", 4000, 4600, "2026-12-26"))
            .unwrap();
        db.insert_focus_segment(&seg("brave", 5000, 6800, "2026-12-26"))
            .unwrap();
        db.insert_activity_interval(&ActivityInterval {
            kind: K::Active,
            started_at: 100,
            ended_at: 6800,
            day: "2026-12-26".into(),
        })
        .unwrap();
        db.insert_music_session(&MusicSession {
            player: "brave".into(),
            track_id: "t1".into(),
            title: "Lagu A".into(),
            artist: "Artis A".into(),
            album: String::new(),
            art_url: "https://example.com/cover.jpg".to_string(),
            length_us: 200_000_000,
            started_at: 200,
            ended_at: 400,
            played_seconds: 200,
            end_reason: R::Completed,
            is_replay: false,
            day: "2026-12-26".into(),
        })
        .unwrap();
        db.insert_process_session(&AppProcessSession {
            app_id: "brave-browser".into(),
            started_at: 100,
            ended_at: 3700,
            day: "2026-12-26".into(),
        })
        .unwrap();

        let day = db.day_summary("2026-12-26").unwrap();
        assert_eq!(day.opened_apps[0].app_id, "brave-browser");
        assert_eq!(day.opened_apps[0].seconds, 3600);
        assert_eq!(day.active_seconds, 3600 + 600 + 1800);
        assert_eq!(day.top_apps[0].app_id, "code");
        assert_eq!(day.top_apps[0].seconds, 4200);
        assert_eq!(day.first_active_at, Some(100));
        assert_eq!(day.top_tracks[0].played_seconds, 200);
        assert_eq!(
            day.top_tracks[0].art_url.as_deref(),
            Some("https://example.com/cover.jpg")
        );

        let month = db.month_summary("2026-12").unwrap();
        assert_eq!(month.active_days, 1);
        assert_eq!(month.music_seconds, 200);
        assert_eq!(month.top_artists[0].artist, "Artis A");

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn pause_dan_aplikasi_privat_tersimpan() {
        let (db, path) = temp_db();
        assert!(!db.is_paused());
        db.set_paused(true).unwrap();
        assert!(db.is_paused());
        db.set_private_apps(&["keepassxc".into(), "brave".into()])
            .unwrap();
        assert_eq!(db.private_apps(), vec!["keepassxc", "brave"]);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn hapus_per_hari_dan_aplikasi() {
        let (db, path) = temp_db();
        db.insert_focus_segment(&seg("code", 100, 200, "2026-12-26"))
            .unwrap();
        db.insert_focus_segment(&seg("code", 100, 200, "2026-12-27"))
            .unwrap();
        let counts = db.delete_by_app("code").unwrap();
        assert_eq!(counts.focus, 2);
        db.insert_focus_segment(&seg("brave", 100, 200, "2026-12-26"))
            .unwrap();
        db.add_note("2026-12-26", Some("senang"), "hari ini", 100)
            .unwrap();
        let counts = db.delete_by_day("2026-12-26").unwrap();
        assert_eq!(counts.focus, 1);
        assert_eq!(counts.notes, 1);
        assert!(db.day_summary("2026-12-26").unwrap().top_apps.is_empty());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn folder_proyek_diekstrak_dari_judul_editor() {
        assert_eq!(
            parse_project_folder("antigravity", "main.rs - hariku - Antigravity").as_deref(),
            Some("hariku")
        );
        assert_eq!(
            parse_project_folder("code", "lib.rs - blog - Visual Studio Code").as_deref(),
            Some("blog")
        );
        assert_eq!(
            parse_project_folder("zed", "main.rs · hariku - Zed").as_deref(),
            Some("hariku")
        );
        assert_eq!(parse_project_folder("zed", "main.rs - Zed"), None);
        assert_eq!(
            parse_project_folder("brave-browser", "Video - hariku - Brave"),
            None
        );
    }

    #[test]
    fn total_proyek_mengagregasi_judul_editor() {
        let (db, path) = temp_db();
        let seg_titled = |app: &str, title: &str, start: i64, end: i64| FocusSegment {
            app_id: app.to_string(),
            window_title: Some(title.to_string()),
            started_at: start,
            ended_at: end,
            day: "2026-12-26".to_string(),
        };
        db.insert_focus_segment(&seg_titled("zed", "a.rs · hariku - Zed", 0, 3700))
            .unwrap();
        db.insert_focus_segment(&seg_titled(
            "antigravity",
            "b.rs - hariku - Antigravity",
            0,
            200,
        ))
        .unwrap();
        db.insert_focus_segment(&seg_titled(
            "code",
            "c.md - blog - Visual Studio Code",
            0,
            4000,
        ))
        .unwrap();
        let day = db.day_summary("2026-12-26").unwrap();
        assert_eq!(day.projects.len(), 3);
        assert_eq!(day.projects[0].folder, "blog");
        assert!(day
            .projects
            .iter()
            .any(|p| p.folder == "hariku" && p.app_id == "zed" && p.seconds == 3700));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn ringkasan_tahun_menghitung_streak_dan_bulan_terbaik() {
        let (db, path) = temp_db();
        let at = |day: &str, start: i64| ActivityInterval {
            kind: K::Active,
            started_at: start,
            ended_at: start + 3600,
            day: day.to_string(),
        };
        for (day, start) in [
            ("2026-09-10", 10),
            ("2026-12-25", 20),
            ("2026-12-26", 30),
            ("2026-12-28", 40),
        ] {
            db.insert_activity_interval(&at(day, start)).unwrap();
        }
        let year = db.year_summary(2026, "2026-12-26").unwrap();
        assert_eq!(year.total_active_days, 4);
        assert_eq!(year.current_streak, 2);
        assert_eq!(year.best_streak, 2);
        let best = year.best_month.expect("bulan terbaik ada");
        assert_eq!(best.month, "2026-12");
        assert_eq!(best.active_days, 3);
        assert_eq!(year.week.len(), 7);
        let _ = std::fs::remove_file(path);
    }
}

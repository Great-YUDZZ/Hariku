//! State machine pencatat aktivitas.
//!

use crate::models::*;
use std::collections::HashMap;

/// Hasil sekali pemrosesan event: baris-baris yang siap disimpan.
#[derive(Debug, Default)]
pub struct TrackerOutput {
    pub focus: Vec<FocusSegment>,
    pub activity: Vec<ActivityInterval>,
    pub music: Vec<MusicSession>,
    pub processes: Vec<AppProcessSession>,
}

/// Keadaan global sistem yang memengaruhi pencatatan.
#[derive(Debug, Clone, Copy, Default)]
struct SystemState {
    idle: bool,
    locked: bool,
    asleep: bool,
    paused: bool,
}

#[derive(Debug)]
struct OpenFocus {
    app_id: String,
    title: Option<String>,
    started_at: i64,
    day: String,
}

#[derive(Debug)]
struct OpenActivity {
    kind: ActivityKind,
    started_at: i64,
    day: String,
}

/// Pencatat fokus aplikasi, judul window, dan interval aktivitas sistem.
#[derive(Debug, Default)]
pub struct FocusTracker {
    state: SystemState,
    current: Option<OpenFocus>,
    activity: Option<OpenActivity>,
    /// Fokus terakhir yang diketahui, untuk dibuka lagi setelah idle,
    /// lock, atau sleep selesai. Dikosongkan saat pause agar tidak
    last_focus: Option<(String, Option<String>)>,
}

impl FocusTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Jenis interval yang seharusnya sedang terbuka sekarang.
    fn desired_kind(&self) -> Option<ActivityKind> {
        if self.state.paused {
            return None;
        }
        if self.state.asleep {
            Some(ActivityKind::Asleep)
        } else if self.state.locked {
            Some(ActivityKind::Locked)
        } else if self.state.idle {
            Some(ActivityKind::Idle)
        } else {
            Some(ActivityKind::Active)
        }
    }

    fn close_focus(&mut self, at: i64, out: &mut TrackerOutput) {
        if let Some(cur) = self.current.take() {
            if at > cur.started_at {
                out.focus.push(FocusSegment {
                    app_id: cur.app_id,
                    window_title: cur.title,
                    started_at: cur.started_at,
                    ended_at: at,
                    day: cur.day,
                });
            }
        }
    }

    fn open_focus(&mut self, app_id: &str, title: Option<String>, at: i64, day: &str) {
        self.current = Some(OpenFocus {
            app_id: app_id.to_string(),
            title,
            started_at: at,
            day: day.to_string(),
        });
    }

    fn close_activity(&mut self, at: i64, out: &mut TrackerOutput) {
        if let Some(cur) = self.activity.take() {
            if at > cur.started_at {
                out.activity.push(ActivityInterval {
                    kind: cur.kind,
                    started_at: cur.started_at,
                    ended_at: at,
                    day: cur.day,
                });
            }
        }
    }

    /// Menyelaraskan interval terbuka dengan keadaan sistem terkini:
    /// menutup yang lama dan membuka yang baru bila jenisnya berubah.
    fn refresh_activity(&mut self, at: i64, day: &str, out: &mut TrackerOutput) {
        match self.desired_kind() {
            None => self.close_activity(at, out),
            Some(kind) => {
                let same = matches!(&self.activity, Some(a) if a.kind == kind);
                if !same {
                    self.close_activity(at, out);
                    self.activity = Some(OpenActivity {
                        kind,
                        started_at: at,
                        day: day.to_string(),
                    });
                }
            }
        }
    }

    /// Membuka kembali segmen untuk fokus terakhir bila sistem aktif.
    fn reopen_last_focus(&mut self, at: i64, day: &str) {
        if self.desired_kind() == Some(ActivityKind::Active) && self.current.is_none() {
            if let Some((app, title)) = self.last_focus.clone() {
                self.open_focus(&app, title, at, day);
            }
        }
    }

    /// Fokus berpindah ke aplikasi (dan judul) tertentu.
    pub fn focus(
        &mut self,
        app_id: &str,
        title: Option<String>,
        at: i64,
        day: &str,
        out: &mut TrackerOutput,
    ) {
        if self.state.paused {
            return;
        }
        self.last_focus = Some((app_id.to_string(), title.clone()));
        self.refresh_activity(at, day, out);
        if self.desired_kind() != Some(ActivityKind::Active) {
            self.close_focus(at, out);
            return;
        }
        let same = matches!(&self.current, Some(c) if c.app_id == app_id && c.title == title);
        if same {
            return;
        }
        self.close_focus(at, out);
        self.open_focus(app_id, title, at, day);
    }

    /// Judul window aplikasi yang sedang difokuskan berubah, misalnya
    /// tab browser berpindah atau file editor berganti. Segmen ditutup
    pub fn title_change(
        &mut self,
        app_id: &str,
        title: Option<String>,
        at: i64,
        day: &str,
        out: &mut TrackerOutput,
    ) {
        if self.state.paused {
            return;
        }
        // Hanya catat sebagai fokus terakhir bila memang aplikasi aktifnya.
        let is_current_app =
            matches!(&self.current, Some(c) if c.app_id == app_id) || self.current.is_none();
        if is_current_app {
            self.last_focus = Some((app_id.to_string(), title.clone()));
        }
        if self.desired_kind() != Some(ActivityKind::Active) {
            return;
        }
        let same_title = matches!(&self.current, Some(c) if c.app_id == app_id && c.title == title);
        if same_title {
            return;
        }
        self.close_focus(at, out);
        self.open_focus(app_id, title, at, day);
        self.refresh_activity(at, day, out);
    }

    /// Status idle berubah. Saat idle mulai, segmen fokus ditutup agar
    /// waktu ditinggal tidak terhitung sebagai waktu aplikasi.
    pub fn idle_changed(&mut self, idle: bool, at: i64, day: &str, out: &mut TrackerOutput) {
        if self.state.idle == idle {
            return;
        }
        self.state.idle = idle;
        if idle {
            self.close_focus(at, out);
        }
        self.refresh_activity(at, day, out);
        if !idle {
            self.reopen_last_focus(at, day);
        }
    }

    pub fn lock_changed(&mut self, locked: bool, at: i64, day: &str, out: &mut TrackerOutput) {
        if self.state.locked == locked {
            return;
        }
        self.state.locked = locked;
        if locked {
            self.close_focus(at, out);
        }
        self.refresh_activity(at, day, out);
        if !locked {
            self.reopen_last_focus(at, day);
        }
    }

    pub fn sleep_changed(&mut self, asleep: bool, at: i64, day: &str, out: &mut TrackerOutput) {
        if self.state.asleep == asleep {
            return;
        }
        self.state.asleep = asleep;
        if asleep {
            self.close_focus(at, out);
        }
        self.refresh_activity(at, day, out);
        if !asleep {
            self.reopen_last_focus(at, day);
        }
    }

    /// Pause menghentikan semua pencatatan. Resume sengaja tidak membuka
    /// segmen secara otomatis; event fokus berikutnya dari ekstensi
    pub fn set_paused(&mut self, paused: bool, at: i64, day: &str, out: &mut TrackerOutput) {
        if self.state.paused == paused {
            return;
        }
        self.state.paused = paused;
        if paused {
            self.close_focus(at, out);
            self.close_activity(at, out);
            self.last_focus = None;
        } else {
            self.refresh_activity(at, day, out);
        }
    }

    pub fn is_paused(&self) -> bool {
        self.state.paused
    }

    /// Aplikasi dan judul yang sedang difokuskan, bila ada.
    pub fn current_focus(&self) -> Option<(String, Option<String>)> {
        self.current
            .as_ref()
            .map(|c| (c.app_id.clone(), c.title.clone()))
    }

    /// app_id yang sedang difokuskan, bila ada.
    pub fn current_app_id(&self) -> Option<&str> {
        self.current.as_ref().map(|c| c.app_id.as_str())
    }

    /// Penanganan pergantian hari: segmen yang terbuka sebelum tengah
    /// malam ditutup tepat di batas hari dan dibuka lagi untuk hari baru.
    pub fn tick(&mut self, at: i64, day: &str, day_start: i64, out: &mut TrackerOutput) {
        // Tanpa event ekstensi sekalipun, daemon tetap membuka interval
        // aktivitas sejak start sehingga jam laptop menyala tercatat.
        self.refresh_activity(at, day, out);
        if let Some(cur) = &self.current {
            if cur.day != day {
                let app = cur.app_id.clone();
                let title = cur.title.clone();
                self.close_focus(day_start, out);
                if self.desired_kind() == Some(ActivityKind::Active) {
                    self.open_focus(&app, title, day_start, day);
                }
            }
        }
        let activity_rollover = matches!(&self.activity, Some(a) if a.day != day);
        if activity_rollover {
            let kind = self.activity.as_ref().unwrap().kind;
            self.close_activity(day_start, out);
            if self.desired_kind() == Some(kind) {
                self.activity = Some(OpenActivity {
                    kind,
                    started_at: day_start,
                    day: day.to_string(),
                });
            }
        }
        let _ = at;
    }

    /// Checkpoint berkala: menutup segmen terbuka pada `at` lalu membuka
    /// lagi, supaya pekerjaan daemon yang terputus hanya kehilangan
    pub fn checkpoint(&mut self, at: i64, day: &str, out: &mut TrackerOutput) {
        if let Some(cur) = self.current.take() {
            if at > cur.started_at {
                out.focus.push(FocusSegment {
                    app_id: cur.app_id.clone(),
                    window_title: cur.title.clone(),
                    started_at: cur.started_at,
                    ended_at: at,
                    day: cur.day.clone(),
                });
            }
            if self.desired_kind() == Some(ActivityKind::Active) {
                self.open_focus(&cur.app_id, cur.title, at, day);
            }
        }
        if let Some(act) = self.activity.take() {
            if at > act.started_at {
                out.activity.push(ActivityInterval {
                    kind: act.kind,
                    started_at: act.started_at,
                    ended_at: at,
                    day: act.day.clone(),
                });
            }
            if self.desired_kind() == Some(act.kind) {
                self.activity = Some(OpenActivity {
                    kind: act.kind,
                    started_at: at,
                    day: day.to_string(),
                });
            }
        }
    }

    /// Menutup semua segmen terbuka (untuk shutdown daemon yang rapi).
    pub fn finish(&mut self, at: i64, out: &mut TrackerOutput) {
        self.close_focus(at, out);
        self.close_activity(at, out);
    }
}

/// Pencatat aplikasi terbuka per aplikasi dari snapshot set app_id.
/// Satu entri per aplikasi supaya proses helper tidak menggandakan durasi.
#[derive(Debug, Default)]
pub struct ProcessTracker {
    open: HashMap<String, (i64, String)>,
}

impl ProcessTracker {
    pub fn new() -> Self {
        Self::default()
    }

    fn close_app(&mut self, app_id: &str, at: i64, out: &mut TrackerOutput) {
        if let Some((started_at, day)) = self.open.remove(app_id) {
            if at > started_at {
                out.processes.push(AppProcessSession {
                    app_id: app_id.to_string(),
                    started_at,
                    ended_at: at,
                    day,
                });
            }
        }
    }

    /// Menyelaraskan aplikasi terbuka dengan snapshot app_id ke waktu mulai prosesnya.
    pub fn observe(
        &mut self,
        apps: &HashMap<String, (i64, String)>,
        at: i64,
        day: &str,
        day_start: i64,
        out: &mut TrackerOutput,
    ) {
        let rollovers: Vec<String> = self
            .open
            .iter()
            .filter(|(_, (_, open_day))| open_day != day)
            .map(|(app, _)| app.clone())
            .collect();
        for app in rollovers {
            self.close_app(&app, day_start, out);
            if apps.contains_key(&app) {
                self.open.insert(app.clone(), (day_start, day.to_string()));
            }
        }
        let gone: Vec<String> = self
            .open
            .keys()
            .filter(|app| !apps.contains_key(*app))
            .cloned()
            .collect();
        for app in gone {
            self.close_app(&app, at, out);
        }
        for (app, (started_at, started_day)) in apps {
            self.open
                .entry(app.clone())
                .or_insert_with(|| (*started_at, started_day.clone()));
        }
    }

    /// Menutup lalu membuka lagi semua sesi, untuk checkpoint berkala.
    pub fn checkpoint(&mut self, at: i64, day: &str, out: &mut TrackerOutput) {
        let apps: Vec<String> = self.open.keys().cloned().collect();
        for app in apps {
            self.close_app(&app, at, out);
            self.open.insert(app.clone(), (at, day.to_string()));
        }
    }

    /// Menutup semua sesi terbuka, untuk pause dan shutdown.
    pub fn finish(&mut self, at: i64, out: &mut TrackerOutput) {
        let apps: Vec<String> = self.open.keys().cloned().collect();
        for app in apps {
            self.close_app(&app, at, out);
        }
    }

    pub fn is_open(&self, app_id: &str) -> bool {
        self.open.contains_key(app_id)
    }

    /// Snapshot aplikasi terbuka sekarang beserta durasi terbukanya.
    pub fn open_snapshot(&self, now: i64) -> Vec<(String, i64)> {
        let mut out: Vec<(String, i64)> = self
            .open
            .iter()
            .map(|(app, (started_at, _))| (app.clone(), (now - *started_at).max(0)))
            .collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out
    }
}

// --- Pencatat musik ---

#[derive(Debug)]
struct OpenTrack {
    identity: TrackIdentity,
    album: String,
    art_url: String,
    length_us: i64,
    started_at: i64,
    day: String,
    last_poll_at: i64,
    last_position_us: Option<i64>,
    played_us: i64,
    max_position_us: i64,
    last_status: String,
}

/// True bila posisi meloncat mundur dari tengah lagu ke dalam lima
/// detik pertama: ciri pengguna memutar ulang lagu yang sama.
fn delta_is_restart(last_pos_us: i64, pos_us: i64) -> bool {
    last_pos_us > 30_000_000 && pos_us < 5_000_000 && last_pos_us - pos_us > 3_000_000
}

/// Pencatat sesi lagu dari snapshot polling MPRIS.
///
#[derive(Debug, Default)]
pub struct MusicTracker {
    // Satu lagu terbuka per player, supaya browser dan player lain
    // yang sama-sama terlihat di bus tidak saling memfinalisasi.
    current_by_player: std::collections::HashMap<String, OpenTrack>,
    /// Sesi terakhir yang benar-benar disimpan, untuk deteksi replay.
    last_saved: Option<(TrackIdentity, MusicEndReason)>,
}

impl MusicTracker {
    pub fn new() -> Self {
        Self::default()
    }

    fn compute_is_replay(&self, identity: &TrackIdentity) -> bool {
        match &self.last_saved {
            Some((prev_identity, reason)) => {
                prev_identity.same_track(identity)
                    && matches!(
                        reason,
                        MusicEndReason::Completed | MusicEndReason::Restarted
                    )
            }
            None => false,
        }
    }

    fn start_track(&mut self, snap: &PlayerSnapshot, at: i64, day: &str, _is_replay_hint: bool) {
        // Status replay sesi ini dihitung saat finalisasi dari sesi
        // tersimpan sebelumnya, bukan disimpan di OpenTrack.
        let player = snap.player.clone();
        self.current_by_player.insert(
            player,
            OpenTrack {
                identity: snap.identity(),
                album: snap.album.clone(),
                art_url: snap.art_url.clone(),
                length_us: snap.length_us,
                started_at: at,
                day: day.to_string(),
                last_poll_at: at,
                last_position_us: snap.position_us,
                played_us: 0,
                max_position_us: snap.position_us.unwrap_or(0),
                last_status: snap.playback_status.clone(),
            },
        );
    }

    /// Menutup lagu berjalan dan menyimpan sesi bila durasi dengarnya
    /// masuk akal (minimal 2 detik) agar snapshot sesaat tidak jadi noise.
    fn finalize_player(
        &mut self,
        player: &str,
        at: i64,
        reason: MusicEndReason,
        out: &mut TrackerOutput,
    ) -> Option<TrackIdentity> {
        let cur = self.current_by_player.remove(player)?;
        let played_seconds = cur.played_us / 1_000_000;
        if played_seconds >= 2 {
            // Replay adalah sifat sesi ini terhadap sesi sebelumnya.
            // Karena itu `is_replay` sesi yang baru ditutup dihitung dari
            let is_replay = self.compute_is_replay(&cur.identity);
            let identity = cur.identity.clone();
            out.music.push(MusicSession {
                player: cur.identity.player.clone(),
                track_id: cur.identity.track_id.clone(),
                title: cur.identity.title.clone(),
                artist: cur.identity.artist.clone(),
                album: cur.album.clone(),
                art_url: cur.art_url.clone(),
                length_us: cur.length_us,
                started_at: cur.started_at,
                ended_at: at,
                played_seconds,
                end_reason: reason,
                is_replay,
                day: cur.day.clone(),
            });
            self.last_saved = Some((identity.clone(), reason));
            Some(identity)
        } else {
            None
        }
    }

    fn reason_for_track_change(&self, cur: &OpenTrack) -> MusicEndReason {
        let near_end =
            cur.length_us > 0 && cur.max_position_us >= cur.length_us.saturating_sub(3_000_000);
        if near_end {
            MusicEndReason::Completed
        } else {
            MusicEndReason::Skipped
        }
    }

    /// Memproses satu snapshot polling dari sebuah player.
    pub fn snapshot(
        &mut self,
        snap: &PlayerSnapshot,
        at: i64,
        day: &str,
        day_start: i64,
        out: &mut TrackerOutput,
    ) {
        // Pergantian hari di tengah lagu: tutup sesi kemarin di batas hari.
        let rollover = matches!(self.current_by_player.get(&snap.player), Some(c) if c.day != day);
        if rollover {
            self.finalize_player(&snap.player, day_start, MusicEndReason::Interrupted, out);
        }

        if snap.title.trim().is_empty() {
            // Player melaporkan tidak ada lagu, lagunya dianggap berhenti.
            self.finalize_player(&snap.player, at, MusicEndReason::PlayerClosed, out);
            return;
        }

        let identity = snap.identity();
        let track_changed = match self.current_by_player.get(&snap.player) {
            None => false,
            Some(cur) => !cur.identity.same_track(&identity),
        };
        if track_changed {
            let reason = {
                let cur = self.current_by_player.get(&snap.player).unwrap();
                self.reason_for_track_change(cur)
            };
            self.finalize_player(&snap.player, at, reason, out);
        }

        if !self.current_by_player.contains_key(&snap.player) {
            self.start_track(snap, at, day, false);
            return;
        }

        // Deteksi restart manual lagu yang sama sebelum meminjam current
        // secara mutable, karena finalize perlu meminjam self juga.
        let is_restart = {
            let cur = self.current_by_player.get(&snap.player).unwrap();
            match (snap.position_us, cur.last_position_us) {
                (Some(pos), Some(last_pos)) => snap.is_playing() && delta_is_restart(last_pos, pos),
                _ => false,
            }
        };
        if is_restart {
            let restart_snap = snap.clone();
            self.finalize_player(&snap.player, at, MusicEndReason::Restarted, out);
            self.start_track(&restart_snap, at, day, true);
            return;
        }

        // Lagu yang sama: akumulasikan waktu dengar dari delta posisi.
        let cur = self.current_by_player.get_mut(&snap.player).unwrap();
        cur.last_status = snap.playback_status.clone();
        if snap.length_us > 0 {
            cur.length_us = snap.length_us;
        }
        if !snap.album.is_empty() {
            cur.album = snap.album.clone();
        }
        if !snap.art_url.is_empty() {
            cur.art_url = snap.art_url.clone();
        }
        if snap.is_playing() {
            let elapsed_us = ((at - cur.last_poll_at).max(0)) * 1_000_000;
            match (snap.position_us, cur.last_position_us) {
                (Some(pos), Some(last_pos)) => {
                    let delta = pos - last_pos;
                    if delta == 0 {
                        // Posisi tidak berubah antar-poll: properti Position
                        // pada beberapa player memang tidak auto-update.
                        cur.played_us += elapsed_us;
                    } else if delta > 0 {
                        // Lonjakan maju karena seek hanya dihitung sebesar
                        // waktu dinding, bukan sebesar lompatannya.
                        cur.played_us += delta.min(elapsed_us + 2_000_000);
                    }
                    if pos > cur.max_position_us {
                        cur.max_position_us = pos;
                    }
                }
                (Some(pos), None) => {
                    if pos > cur.max_position_us {
                        cur.max_position_us = pos;
                    }
                }
                (None, _) => {
                    // Player tanpa posisi: pakai waktu dinding sebagai aproksimasi.
                    cur.played_us += elapsed_us;
                }
            }
        }
        cur.last_poll_at = at;
        if snap.position_us.is_some() {
            cur.last_position_us = snap.position_us;
        }
    }

    /// Player yang menghilang dari bus (browser ditutup, tab media berhenti).
    pub fn player_gone(&mut self, player: &str, at: i64, out: &mut TrackerOutput) {
        self.finalize_player(player, at, MusicEndReason::PlayerClosed, out);
    }

    /// Mengakhiri semua lagu berjalan untuk pause perekaman atau shutdown.
    pub fn interrupt(&mut self, at: i64, out: &mut TrackerOutput) {
        let players: Vec<String> = self.current_by_player.keys().cloned().collect();
        for player in players {
            self.finalize_player(&player, at, MusicEndReason::Interrupted, out);
        }
    }

    /// artUrl lagu yang sedang tercatat dan diprioritaskan untuk status.
    pub fn current_art(&self) -> Option<String> {
        let mut tracks: Vec<&OpenTrack> = self.current_by_player.values().collect();
        tracks.sort_by_key(|c| c.started_at);
        let chosen = tracks
            .iter()
            .rev()
            .find(|c| c.last_status == "Playing")
            .or_else(|| tracks.last())?;
        if chosen.art_url.is_empty() {
            None
        } else {
            Some(chosen.art_url.clone())
        }
    }

    /// Lagu yang sedang diprioritaskan untuk status now playing.
    pub fn current_identity(&self) -> Option<TrackIdentity> {
        let mut tracks: Vec<&OpenTrack> = self.current_by_player.values().collect();
        tracks.sort_by_key(|c| c.started_at);
        tracks
            .iter()
            .rev()
            .find(|c| c.last_status == "Playing")
            .or_else(|| tracks.last())
            .map(|c| c.identity.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: &str = "2026-12-26";
    const NEXT_DAY: &str = "2026-12-27";

    #[test]
    fn fokus_berpindah_menutup_segmen_sebelumnya() {
        let mut t = FocusTracker::new();
        let mut out = TrackerOutput::default();
        t.focus("code", Some("main.rs".into()), 100, DAY, &mut out);
        t.focus("brave", Some("YouTube Music".into()), 400, DAY, &mut out);
        t.finish(600, &mut out);
        assert_eq!(out.focus.len(), 2);
        assert_eq!(out.focus[0].app_id, "code");
        assert_eq!(out.focus[0].seconds(), 300);
        assert_eq!(out.focus[1].app_id, "brave");
        assert_eq!(out.focus[1].seconds(), 200);
    }

    #[test]
    fn idle_tidak_terhitung_sebagai_waktu_aplikasi() {
        let mut t = FocusTracker::new();
        let mut out = TrackerOutput::default();
        t.focus("code", Some("main.rs".into()), 100, DAY, &mut out);
        // User pergi selama 300 detik tepat setelah 100 detik aktif.
        t.idle_changed(true, 200, DAY, &mut out);
        t.idle_changed(false, 500, DAY, &mut out);
        t.focus("brave", Some("x".into()), 600, DAY, &mut out);
        t.finish(700, &mut out);
        let code_secs: i64 = out
            .focus
            .iter()
            .filter(|f| f.app_id == "code")
            .map(|f| f.seconds())
            .sum();
        assert_eq!(code_secs, 200); // 100 sebelum idle + 100 sesudahnya
                                    // Interval idle tercatat terpisah selama 300 detik.
        let idle_total: i64 = out
            .activity
            .iter()
            .filter(|a| a.kind == ActivityKind::Idle)
            .map(|a| a.seconds())
            .sum();
        assert_eq!(idle_total, 300);
    }

    #[test]
    fn lock_dan_pause_menghentikan_pencatatan() {
        let mut t = FocusTracker::new();
        let mut out = TrackerOutput::default();
        t.focus("code", None, 100, DAY, &mut out);
        t.lock_changed(true, 200, DAY, &mut out);
        t.lock_changed(false, 800, DAY, &mut out);
        t.set_paused(true, 900, DAY, &mut out);
        t.focus("brave", None, 950, DAY, &mut out); // diabaikan saat pause
        t.set_paused(false, 1000, DAY, &mut out);
        t.focus("brave", None, 1100, DAY, &mut out);
        t.finish(1200, &mut out);
        let total: i64 = out.focus.iter().map(|f| f.seconds()).sum();
        assert_eq!(total, 300); // 100 + 100 + 100, lock dan pause tidak ikut
    }

    #[test]
    fn tengah_malam_memecah_segmen_di_batas_hari() {
        let mut t = FocusTracker::new();
        let mut out = TrackerOutput::default();
        let day_start_next = 2000;
        t.focus("code", None, 1900, DAY, &mut out);
        t.tick(2100, NEXT_DAY, day_start_next, &mut out);
        t.finish(2200, &mut out);
        assert_eq!(out.focus.len(), 2);
        assert_eq!(out.focus[0].day, DAY);
        assert_eq!(out.focus[0].seconds(), 100);
        assert_eq!(out.focus[1].day, NEXT_DAY);
        assert_eq!(out.focus[1].seconds(), 200);
    }

    fn snap(title: &str, artist: &str, pos_s: i64, status: &str) -> PlayerSnapshot {
        PlayerSnapshot {
            player: "brave".into(),
            playback_status: status.into(),
            track_id: String::new(),
            title: title.into(),
            artist: artist.into(),
            album: String::new(),
            art_url: String::new(),
            length_us: 200_000_000,
            position_us: Some(pos_s * 1_000_000),
        }
    }

    #[test]
    fn lagu_selesai_natural_bukan_skip() {
        let mut t = MusicTracker::new();
        let mut out = TrackerOutput::default();
        t.snapshot(&snap("A", "Artis", 0, "Playing"), 100, DAY, 0, &mut out);
        t.snapshot(&snap("A", "Artis", 10, "Playing"), 110, DAY, 0, &mut out);
        t.snapshot(&snap("A", "Artis", 198, "Playing"), 298, DAY, 0, &mut out);
        // Pindah lagu tepat setelah posisi mencapai hampir akhir.
        t.snapshot(&snap("B", "Artis", 0, "Playing"), 300, DAY, 0, &mut out);
        t.interrupt(400, &mut out);
        assert_eq!(out.music[0].end_reason, MusicEndReason::Completed);
        assert_eq!(out.music[0].title, "A");
    }

    #[test]
    fn pindah_lagu_di_tengah_adalah_skip() {
        let mut t = MusicTracker::new();
        let mut out = TrackerOutput::default();
        t.snapshot(&snap("A", "Artis", 0, "Playing"), 100, DAY, 0, &mut out);
        t.snapshot(&snap("A", "Artis", 20, "Playing"), 120, DAY, 0, &mut out);
        t.snapshot(&snap("B", "Artis", 0, "Playing"), 125, DAY, 0, &mut out);
        t.interrupt(200, &mut out);
        assert_eq!(out.music[0].end_reason, MusicEndReason::Skipped);
        assert!(out.music[0].played_seconds >= 20);
    }

    #[test]
    fn restart_lagu_sama_di_tengah_adalah_replay() {
        let mut t = MusicTracker::new();
        let mut out = TrackerOutput::default();
        t.snapshot(&snap("A", "Artis", 0, "Playing"), 100, DAY, 0, &mut out);
        t.snapshot(&snap("A", "Artis", 90, "Playing"), 190, DAY, 0, &mut out);
        // Posisi meloncat ke 1 detik: restart manual lagu yang sama.
        t.snapshot(&snap("A", "Artis", 1, "Playing"), 192, DAY, 0, &mut out);
        t.snapshot(&snap("A", "Artis", 199, "Playing"), 390, DAY, 0, &mut out);
        t.snapshot(&snap("B", "Artis", 0, "Playing"), 392, DAY, 0, &mut out);
        t.interrupt(500, &mut out);
        assert_eq!(out.music.len(), 2);
        assert_eq!(out.music[0].end_reason, MusicEndReason::Restarted);
        assert!(out.music[1].is_replay);
        assert_eq!(out.music[1].end_reason, MusicEndReason::Completed);
    }

    #[test]
    fn pause_tidak_menambah_durasi_dengar() {
        let mut t = MusicTracker::new();
        let mut out = TrackerOutput::default();
        t.snapshot(&snap("A", "Artis", 0, "Playing"), 100, DAY, 0, &mut out);
        t.snapshot(&snap("A", "Artis", 10, "Paused"), 110, DAY, 0, &mut out);
        t.snapshot(&snap("A", "Artis", 10, "Paused"), 200, DAY, 0, &mut out);
        t.snapshot(&snap("A", "Artis", 20, "Playing"), 210, DAY, 0, &mut out);
        t.snapshot(&snap("A", "Artis", 30, "Playing"), 220, DAY, 0, &mut out);
        t.interrupt(220, &mut out);
        assert_eq!(out.music.len(), 1);
        assert_eq!(out.music[0].played_seconds, 20);
    }

    #[test]
    fn tick_tanpa_event_membuka_interval_aktif() {
        let mut t = FocusTracker::new();
        let mut out = TrackerOutput::default();
        t.tick(100, DAY, 0, &mut out);
        t.finish(400, &mut out);
        assert!(out.focus.is_empty());
        assert_eq!(out.activity.len(), 1);
        assert_eq!(out.activity[0].kind, ActivityKind::Active);
        assert_eq!(out.activity[0].seconds(), 300);
    }

    #[test]
    fn dua_player_tercatat_tanpa_saling_memfinalisasi() {
        let mut other = snap("X", "Artis Lain", 0, "Playing");
        other.player = "player-lain".into();
        let mut t = MusicTracker::new();
        let mut out = TrackerOutput::default();
        // Snapshot dua player bergantian seperti batch polling daemon.
        t.snapshot(&snap("A", "Artis", 0, "Playing"), 100, DAY, 0, &mut out);
        t.snapshot(&other, 100, DAY, 0, &mut out);
        t.snapshot(&snap("A", "Artis", 10, "Playing"), 110, DAY, 0, &mut out);
        let mut other2 = snap("X", "Artis Lain", 10, "Playing");
        other2.player = "player-lain".into();
        t.snapshot(&other2, 110, DAY, 0, &mut out);
        t.interrupt(120, &mut out);
        assert_eq!(out.music.len(), 2);
        assert!(out
            .music
            .iter()
            .any(|m| m.title == "A" && m.played_seconds >= 10));
        assert!(out
            .music
            .iter()
            .any(|m| m.title == "X" && m.played_seconds >= 10));
    }

    #[test]
    fn proses_terbuka_tercatat_dan_tertutup_saat_hilang() {
        let mut t = ProcessTracker::new();
        let mut out = TrackerOutput::default();
        let mut apps: HashMap<String, (i64, String)> = HashMap::new();
        apps.insert("brave-browser".to_string(), (100, DAY.to_string()));
        apps.insert("code".to_string(), (100, DAY.to_string()));
        t.observe(&apps, 100, DAY, 0, &mut out);
        apps.remove("code");
        t.observe(&apps, 250, DAY, 0, &mut out);
        t.checkpoint(400, DAY, &mut out);
        t.finish(500, &mut out);
        let code_secs: i64 = out
            .processes
            .iter()
            .filter(|p| p.app_id == "code")
            .map(|p| p.seconds())
            .sum();
        let brave_secs: i64 = out
            .processes
            .iter()
            .filter(|p| p.app_id == "brave-browser")
            .map(|p| p.seconds())
            .sum();
        assert_eq!(code_secs, 150);
        assert_eq!(brave_secs, 400);
    }

    #[test]
    fn snapshot_proses_terbuka_terurut_durasi() {
        let mut t = ProcessTracker::new();
        let mut out = TrackerOutput::default();
        let mut apps: HashMap<String, (i64, String)> = HashMap::new();
        apps.insert("brave-browser".to_string(), (100, DAY.to_string()));
        t.observe(&apps, 100, DAY, 0, &mut out);
        apps.insert("code".to_string(), (200, DAY.to_string()));
        t.observe(&apps, 200, DAY, 0, &mut out);
        let snap = t.open_snapshot(400);
        assert_eq!(snap[0], ("brave-browser".to_string(), 300));
        assert_eq!(snap[1], ("code".to_string(), 200));
    }

    #[test]
    fn proses_lama_memakai_waktu_mulai_aslinya() {
        let mut t = ProcessTracker::new();
        let mut out = TrackerOutput::default();
        let mut apps: HashMap<String, (i64, String)> = HashMap::new();
        apps.insert("brave-browser".to_string(), (100, DAY.to_string()));
        t.observe(&apps, 1000, DAY, 0, &mut out);
        let snap = t.open_snapshot(1600);
        assert_eq!(snap[0], ("brave-browser".to_string(), 1500));
    }
}

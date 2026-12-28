//! Daemon utama: soket event, soket kontrol, polling bus, agregator.
//! Satu loop pemilik tracker dan database agar tidak ada race condition.

use crate::bus::{poll_open_apps, poll_players, watch_login1, SystemEvent};
use crate::config::{day_and_start, now_ts, Config};
use crate::db::Db;
use crate::models::PlayerSnapshot;
use crate::protocol::{ControlCommand, ControlResponse, GnomeEvent};
use crate::tracker::{FocusTracker, MusicTracker, ProcessTracker, TrackerOutput};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{mpsc, oneshot};
use tokio::time::{interval, Duration};

type SharedDb = Arc<Mutex<Db>>;

enum DaemonEvent {
    Gnome(GnomeEvent),
    System(SystemEvent),
    Snapshots(Vec<PlayerSnapshot>),
    Processes(HashMap<String, i64>),
    Tick,
    Control {
        command: ControlCommand,
        reply: oneshot::Sender<ControlResponse>,
    },
}

fn log(msg: impl std::fmt::Display) {
    eprintln!("[hariku] {msg}");
}

fn persist(db: &SharedDb, out: &TrackerOutput) {
    let guard = db.lock().unwrap();
    for seg in &out.focus {
        if let Err(e) = guard.insert_focus_segment(seg) {
            log(format!("gagal simpan segmen fokus: {e}"));
        }
    }
    for iv in &out.activity {
        if let Err(e) = guard.insert_activity_interval(iv) {
            log(format!("gagal simpan interval: {e}"));
        }
    }
    for s in &out.music {
        if let Err(e) = guard.insert_music_session(s) {
            log(format!("gagal simpan sesi musik: {e}"));
        }
    }
    for s in &out.processes {
        if let Err(e) = guard.insert_process_session(s) {
            log(format!("gagal simpan sesi proses: {e}"));
        }
    }
}

fn is_private(db: &SharedDb, app_id: &str) -> bool {
    db.lock()
        .unwrap()
        .private_apps()
        .iter()
        .any(|a| a == app_id)
}

fn filtered_title(db: &SharedDb, app_id: &str, title: Option<String>) -> Option<String> {
    if is_private(db, app_id) {
        return None;
    }
    title.filter(|t| !t.trim().is_empty())
}

fn bind_unix(path: &Path) -> std::io::Result<UnixListener> {
    if path.exists() {
        std::fs::remove_file(path).ok();
    }
    let listener = UnixListener::bind(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).ok();
    }
    Ok(listener)
}

async fn event_socket_server(path: PathBuf, tx: mpsc::Sender<DaemonEvent>) {
    let listener = match bind_unix(&path) {
        Ok(l) => l,
        Err(e) => {
            log(format!("tidak bisa bind soket event: {e}"));
            return;
        }
    };
    log(format!("soket event aktif di {}", path.display()));
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            continue;
        };
        let tx = tx.clone();
        tokio::spawn(async move {
            let reader = BufReader::new(stream);
            let mut lines = reader.lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if line.trim().is_empty() {
                    continue;
                }
                match serde_json::from_str::<GnomeEvent>(&line) {
                    Ok(GnomeEvent::Hello { version }) => {
                        log(format!("ekstensi GNOME tersambung, versi={version:?}"));
                    }
                    Ok(event) => {
                        if tx.send(DaemonEvent::Gnome(event)).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => log(format!("event JSON tidak valid: {e}")),
                }
            }
        });
    }
}

type PathBuf = std::path::PathBuf;

async fn control_socket_server(path: PathBuf, tx: mpsc::Sender<DaemonEvent>) {
    let listener = match bind_unix(&path) {
        Ok(l) => l,
        Err(e) => {
            log(format!("tidak bisa bind soket kontrol: {e}"));
            return;
        }
    };
    log(format!("soket kontrol aktif di {}", path.display()));
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            continue;
        };
        let tx = tx.clone();
        tokio::spawn(async move {
            let (read_half, mut write_half) = stream.into_split();
            let mut lines = BufReader::new(read_half).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if line.trim().is_empty() {
                    continue;
                }
                let response = match serde_json::from_str::<ControlCommand>(&line) {
                    Ok(command) => {
                        let (reply_tx, reply_rx) = oneshot::channel();
                        if tx
                            .send(DaemonEvent::Control {
                                command,
                                reply: reply_tx,
                            })
                            .await
                            .is_err()
                        {
                            ControlResponse::err("daemon sekarat")
                        } else {
                            reply_rx
                                .await
                                .unwrap_or_else(|_| ControlResponse::err("daemon tidak menjawab"))
                        }
                    }
                    Err(e) => ControlResponse::err(format!("perintah tidak valid: {e}")),
                };
                let text = serde_json::to_string(&response).unwrap_or_default();
                if write_half.write_all(text.as_bytes()).await.is_err() {
                    break;
                }
                if write_half.write_all(b"\n").await.is_err() {
                    break;
                }
            }
        });
    }
}

struct AggregatorState {
    focus: FocusTracker,
    music: MusicTracker,
    processes: ProcessTracker,
    known_players: HashSet<String>,
    last_checkpoint_ts: i64,
}

impl AggregatorState {
    fn apply_gnome(&mut self, db: &SharedDb, event: GnomeEvent, out: &mut TrackerOutput) {
        let at = event.at().unwrap_or_else(now_ts);
        let (day, _) = day_and_start(at);
        match event {
            GnomeEvent::Focus { app_id, title, .. } => {
                let title = filtered_title(db, &app_id, title);
                self.focus.focus(&app_id, title, at, &day, out);
            }
            GnomeEvent::Title { app_id, title, .. } => {
                let title = filtered_title(db, &app_id, Some(title));
                self.focus.title_change(&app_id, title, at, &day, out);
            }
            GnomeEvent::Idle { idle, .. } => self.focus.idle_changed(idle, at, &day, out),
            GnomeEvent::Lock { locked, .. } => self.focus.lock_changed(locked, at, &day, out),
            GnomeEvent::Hello { .. } => {}
        }
    }

    fn apply_system(&mut self, event: SystemEvent, out: &mut TrackerOutput) {
        let at = now_ts();
        let (day, _) = day_and_start(at);
        match event {
            SystemEvent::PrepareForSleep(sleeping) => {
                self.focus.sleep_changed(sleeping, at, &day, out)
            }
            SystemEvent::Locked(locked) => self.focus.lock_changed(locked, at, &day, out),
        }
    }

    fn apply_snapshots(
        &mut self,
        db: &SharedDb,
        snapshots: Vec<PlayerSnapshot>,
        out: &mut TrackerOutput,
    ) {
        if db.lock().unwrap().is_paused() {
            self.known_players.clear();
            return;
        }
        let at = now_ts();
        let (day, day_start) = day_and_start(at);
        let current_players: HashSet<String> = snapshots.iter().map(|s| s.player.clone()).collect();
        let gone: Vec<String> = self
            .known_players
            .difference(&current_players)
            .cloned()
            .collect();
        for player in gone {
            self.music.player_gone(&player, at, out);
        }
        self.known_players = current_players;
        for snap in &snapshots {
            self.music.snapshot(snap, at, &day, day_start, out);
        }
    }

    fn apply_processes(
        &mut self,
        db: &SharedDb,
        apps: &HashMap<String, i64>,
        out: &mut TrackerOutput,
    ) {
        if db.lock().unwrap().is_paused() {
            return;
        }
        let at = now_ts();
        let (day, day_start) = day_and_start(at);
        let transformed: HashMap<String, (i64, String)> = apps
            .iter()
            .map(|(app, start)| {
                let started = if *start > 0 { *start } else { at };
                let (started_day, _) = day_and_start(started);
                (app.clone(), (started, started_day))
            })
            .collect();
        self.processes
            .observe(&transformed, at, &day, day_start, out);
    }

    fn apply_tick(&mut self, cfg: &Config, out: &mut TrackerOutput) {
        let at = now_ts();
        let (day, day_start) = day_and_start(at);
        self.focus.tick(at, &day, day_start, out);
        if at - self.last_checkpoint_ts >= cfg.checkpoint_seconds as i64 {
            self.focus.checkpoint(at, &day, out);
            self.processes.checkpoint(at, &day, out);
            self.last_checkpoint_ts = at;
        }
    }

    fn handle_control(&mut self, db: &SharedDb, command: ControlCommand) -> ControlResponse {
        let at = now_ts();
        let (day, _) = day_and_start(at);
        let mut out = TrackerOutput::default();
        let response = match command {
            ControlCommand::Ping => ControlResponse::ok("pong"),
            ControlCommand::Status => {
                let guard = db.lock().unwrap();
                let data = serde_json::json!({
                    "paused": guard.is_paused(),
                    "private_apps": guard.private_apps(),
                    "current_focus": self.focus.current_focus(),
                    "now_playing": self.music.current_identity().map(|id| {
                        serde_json::json!({
                            "player": id.player,
                            "title": id.title,
                            "artist": id.artist,
                            "art_url": self.music.current_art().and_then(|u| crate::icons::art_to_data_uri(&u)),
                        })
                    }),
                    "known_players": self.known_players.iter().collect::<Vec<_>>(),
                    "open_apps": self
                        .processes
                        .open_snapshot(at)
                        .iter()
                        .map(|(app, secs)| serde_json::json!({"app_id": app, "seconds": secs, "icon": crate::icons::app_icon_data_uri(app)}))
                        .collect::<Vec<_>>(),
                });
                ControlResponse::ok_data("status", data)
            }
            ControlCommand::Pause => {
                db.lock().unwrap().set_paused(true).ok();
                self.focus.set_paused(true, at, &day, &mut out);
                self.music.interrupt(at, &mut out);
                self.processes.finish(at, &mut out);
                ControlResponse::ok("perekaman dijeda")
            }
            ControlCommand::Resume => {
                db.lock().unwrap().set_paused(false).ok();
                self.focus.set_paused(false, at, &day, &mut out);
                ControlResponse::ok("perekaman dilanjutkan")
            }
            ControlCommand::PrivateList => {
                let apps = db.lock().unwrap().private_apps();
                ControlResponse::ok_data("daftar privat", serde_json::json!(apps))
            }
            ControlCommand::PrivateAdd { app_id } => {
                let mut apps = db.lock().unwrap().private_apps();
                if !apps.contains(&app_id) {
                    apps.push(app_id.clone());
                    apps.sort();
                    db.lock().unwrap().set_private_apps(&apps).ok();
                }
                ControlResponse::ok_data(
                    format!("{app_id} sekarang privat"),
                    serde_json::json!(apps),
                )
            }
            ControlCommand::PrivateRemove { app_id } => {
                let mut apps = db.lock().unwrap().private_apps();
                apps.retain(|a| a != &app_id);
                db.lock().unwrap().set_private_apps(&apps).ok();
                ControlResponse::ok_data(
                    format!("{app_id} tidak lagi privat"),
                    serde_json::json!(apps),
                )
            }
            ControlCommand::DeleteDay { day: target } => {
                // Segmen yang sedang terbuka dibuang agar tidak muncul lagi.
                let mut discard = TrackerOutput::default();
                self.focus.checkpoint(at, &day, &mut discard);
                self.music.interrupt(at, &mut discard);
                match db.lock().unwrap().delete_by_day(&target) {
                    Ok(counts) => ControlResponse::ok_data(
                        format!("data hari {target} dihapus"),
                        serde_json::json!(counts),
                    ),
                    Err(e) => ControlResponse::err(format!("gagal menghapus: {e}")),
                }
            }
            ControlCommand::DeleteApp { app_id } => {
                let mut discard = TrackerOutput::default();
                if self.focus.current_app_id() == Some(app_id.as_str()) {
                    self.focus.checkpoint(at, &day, &mut discard);
                }
                match db.lock().unwrap().delete_by_app(&app_id) {
                    Ok(counts) => ControlResponse::ok_data(
                        format!("data aplikasi {app_id} dihapus"),
                        serde_json::json!(counts),
                    ),
                    Err(e) => ControlResponse::err(format!("gagal menghapus: {e}")),
                }
            }
            ControlCommand::NoteAdd {
                day: note_day,
                mood,
                body,
            } => {
                let target_day = note_day.unwrap_or(day.clone());
                match db
                    .lock()
                    .unwrap()
                    .add_note(&target_day, mood.as_deref(), &body, at)
                {
                    Ok(_) => ControlResponse::ok("jurnal tersimpan"),
                    Err(e) => ControlResponse::err(format!("gagal menyimpan jurnal: {e}")),
                }
            }
        };
        persist(db, &out);
        response
    }
}

/// Menjalankan daemon sampai sinyal interupsi atau channel ditutup.
pub async fn run(cfg: Config) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    cfg.ensure_runtime_dir();
    let db = Arc::new(Mutex::new(Db::open(&cfg.db_path)?));
    let (tx, mut rx) = mpsc::channel::<DaemonEvent>(256);

    let mut state = AggregatorState {
        focus: FocusTracker::new(),
        music: MusicTracker::new(),
        processes: ProcessTracker::new(),
        known_players: HashSet::new(),
        last_checkpoint_ts: now_ts(),
    };
    if db.lock().unwrap().is_paused() {
        let (day, _) = day_and_start(now_ts());
        let mut out = TrackerOutput::default();
        state.focus.set_paused(true, now_ts(), &day, &mut out);
    }

    tokio::spawn(event_socket_server(cfg.events_socket.clone(), tx.clone()));
    tokio::spawn(control_socket_server(
        cfg.control_socket.clone(),
        tx.clone(),
    ));

    // Poller MPRIS dan watcher login1 pada koneksi bus yang sama.
    let poll_tx = tx.clone();
    let poll_seconds = cfg.mpris_poll_seconds;
    tokio::spawn(async move {
        let conn = loop {
            match zbus::Connection::session().await {
                Ok(c) => break c,
                Err(e) => {
                    log(format!("bus sesi belum siap, coba lagi: {e}"));
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
            }
        };
        let (sys_tx, mut sys_rx) = mpsc::channel::<SystemEvent>(64);
        let watch_conn = conn.clone();
        tokio::spawn(async move {
            if let Err(e) = watch_login1(watch_conn, sys_tx).await {
                log(format!("watcher login1 berhenti: {e}"));
            }
        });
        let forward_tx = poll_tx.clone();
        tokio::spawn(async move {
            while let Some(event) = sys_rx.recv().await {
                if forward_tx.send(DaemonEvent::System(event)).await.is_err() {
                    break;
                }
            }
        });
        let mut timer = interval(Duration::from_secs(poll_seconds.max(1)));
        loop {
            timer.tick().await;
            let snapshots = poll_players(&conn).await;
            if poll_tx
                .send(DaemonEvent::Snapshots(snapshots))
                .await
                .is_err()
            {
                break;
            }
        }
    });

    let process_tx = tx.clone();
    tokio::spawn(async move {
        let mut timer = interval(Duration::from_secs(5));
        loop {
            timer.tick().await;
            let apps = poll_open_apps();
            if process_tx.send(DaemonEvent::Processes(apps)).await.is_err() {
                break;
            }
        }
    });

    let tick_tx = tx.clone();
    tokio::spawn(async move {
        let mut timer = interval(Duration::from_secs(5));
        loop {
            timer.tick().await;
            if tick_tx.send(DaemonEvent::Tick).await.is_err() {
                break;
            }
        }
    });

    log("daemon berjalan");
    let ctrl_c = tokio::signal::ctrl_c();
    tokio::pin!(ctrl_c);
    loop {
        tokio::select! {
            biased;
            _ = &mut ctrl_c => {
                log("sinyal interupsi diterima, menutup sesi terbuka");
                break;
            }
            event = rx.recv() => {
                let Some(event) = event else { break };
                let mut out = TrackerOutput::default();
                match event {
                    DaemonEvent::Gnome(e) => state.apply_gnome(&db, e, &mut out),
                    DaemonEvent::System(e) => state.apply_system(e, &mut out),
                    DaemonEvent::Snapshots(s) => state.apply_snapshots(&db, s, &mut out),
                    DaemonEvent::Processes(apps) => state.apply_processes(&db, &apps, &mut out),
                    DaemonEvent::Tick => state.apply_tick(&cfg, &mut out),
                    DaemonEvent::Control { command, reply } => {
                        let response = state.handle_control(&db, command);
                        reply.send(response).ok();
                        continue;
                    }
                }
                persist(&db, &out);
            }
        }
    }

    let mut out = TrackerOutput::default();
    state.focus.finish(now_ts(), &mut out);
    state.music.interrupt(now_ts(), &mut out);
    state.processes.finish(now_ts(), &mut out);
    persist(&db, &out);
    log("daemon berhenti dengan rapi");
    Ok(())
}

/// Mengirim satu perintah kontrol dan membaca satu baris jawaban.
pub async fn send_control(
    cfg: &Config,
    command: &ControlCommand,
) -> Result<ControlResponse, Box<dyn std::error::Error + Send + Sync>> {
    let mut stream = tokio::time::timeout(
        Duration::from_secs(5),
        UnixStream::connect(&cfg.control_socket),
    )
    .await??;
    let request = serde_json::to_string(command)?;
    stream.write_all(request.as_bytes()).await?;
    stream.write_all(b"\n").await?;
    let mut lines = BufReader::new(stream).lines();
    let line = tokio::time::timeout(Duration::from_secs(5), lines.next_line())
        .await??
        .ok_or("soket kontrol ditutup tanpa jawaban")?;
    let response: ControlResponse = serde_json::from_str(&line)?;
    Ok(response)
}

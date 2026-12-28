//! Polling MPRIS dan sinyal login1 lewat zbus.
//! Raw call dipakai supaya tidak tergantung macro proxy zbus.

use crate::models::PlayerSnapshot;
use std::collections::{HashMap, HashSet};
use zbus::zvariant::{OwnedValue, Value};
use zbus::Connection;

/// Event sistem dari login1 untuk daemon.
#[derive(Debug, Clone, Copy)]
pub enum SystemEvent {
    PrepareForSleep(bool),
    Locked(bool),
}

fn value_to_string(value: &Value) -> Option<String> {
    match value {
        Value::Str(s) => Some(s.to_string()),
        Value::ObjectPath(p) => Some(p.to_string()),
        // Nilai metadata a{sv} terbungkus Variant yang perlu dibuka.
        Value::Value(inner) => value_to_string(inner),
        _ => None,
    }
}

fn value_to_string_list(value: &Value) -> Vec<String> {
    match value {
        Value::Str(s) => vec![s.to_string()],
        Value::Array(arr) => arr.iter().filter_map(value_to_string).collect(),
        Value::Value(inner) => value_to_string_list(inner),
        _ => Vec::new(),
    }
}

fn value_to_i64(value: &Value) -> Option<i64> {
    match value {
        Value::U64(n) => i64::try_from(*n).ok(),
        Value::I64(n) => Some(*n),
        Value::I32(n) => Some(*n as i64),
        Value::Value(inner) => value_to_i64(inner),
        _ => None,
    }
}

/// Memanggil org.freedesktop.DBus.Properties.GetAll pada satu antarmuka.
async fn get_all(
    conn: &Connection,
    destination: &str,
    path: &str,
    interface: &str,
) -> Result<HashMap<String, OwnedValue>, Box<dyn std::error::Error + Send + Sync>> {
    let reply = conn
        .call_method(
            Some(destination),
            path,
            Some("org.freedesktop.DBus.Properties"),
            "GetAll",
            &interface,
        )
        .await?;
    let body = reply.body().deserialize::<HashMap<String, OwnedValue>>()?;
    Ok(body)
}

/// Mengambil daftar nama unik di session bus.
async fn list_names(
    conn: &Connection,
) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
    let reply = conn
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "ListNames",
            &(),
        )
        .await?;
    let names = reply.body().deserialize::<Vec<String>>()?;
    Ok(names)
}

/// Mengambil snapshot semua player MPRIS yang sedang terlihat di bus.
pub async fn poll_players(conn: &Connection) -> Vec<PlayerSnapshot> {
    let names = match list_names(conn).await {
        Ok(n) => n,
        Err(_) => return Vec::new(),
    };
    let mut snapshots = Vec::new();
    for name in names {
        let Some(suffix) = name.strip_prefix("org.mpris.MediaPlayer2.") else {
            continue;
        };
        // playerctld adalah agregator, bukan sumber lagu yang sebenarnya.
        if suffix.starts_with("playerctld") {
            continue;
        }
        let props = match get_all(
            conn,
            &name,
            "/org/mpris/MediaPlayer2",
            "org.mpris.MediaPlayer2.Player",
        )
        .await
        {
            Ok(p) => p,
            Err(_) => continue,
        };
        let get = |key: &str| props.get(key).map(|v| &**v);
        let status = get("PlaybackStatus")
            .and_then(value_to_string)
            .unwrap_or_else(|| "Stopped".to_string());
        let position_us = get("Position").and_then(value_to_i64);
        let (mut title, mut artist, mut album, mut length_us, mut track_id, mut art_url) = (
            String::new(),
            String::new(),
            String::new(),
            0i64,
            String::new(),
            String::new(),
        );
        if let Some(Value::Dict(dict)) = get("Metadata") {
            for (key, val) in dict.iter() {
                let Some(key_str) = value_to_string(key) else {
                    continue;
                };
                match key_str.as_str() {
                    "xesam:title" => title = value_to_string(val).unwrap_or_default(),
                    "xesam:artist" => artist = value_to_string_list(val).join(", "),
                    "xesam:album" => album = value_to_string(val).unwrap_or_default(),
                    "mpris:length" => length_us = value_to_i64(val).unwrap_or(0),
                    "mpris:trackid" => track_id = value_to_string(val).unwrap_or_default(),
                    "mpris:artUrl" => art_url = value_to_string(val).unwrap_or_default(),
                    _ => {}
                }
            }
        }
        snapshots.push(PlayerSnapshot {
            player: suffix.to_string(),
            playback_status: status,
            track_id,
            title,
            artist,
            album,
            art_url,
            length_us,
            position_us,
        });
    }
    snapshots
}

/// Peta nama binary ke app_id dari berkas desktop, dibangun sekali.
fn desktop_app_map() -> &'static HashMap<String, String> {
    static MAP: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
    MAP.get_or_init(|| {
        let mut map: HashMap<String, String> = HashMap::new();
        let mut dirs = vec![std::path::PathBuf::from("/usr/share/applications")];
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.is_empty() {
                dirs.push(std::path::PathBuf::from(xdg).join("applications"));
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(std::path::PathBuf::from(home).join(".local/share/applications"));
        }
        for dir in dirs {
            let Ok(read_dir) = std::fs::read_dir(&dir) else {
                continue;
            };
            let mut paths: Vec<std::path::PathBuf> = read_dir
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "desktop"))
                .collect();
            paths.sort();
            for path in paths {
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                let mut exec: Option<String> = None;
                let mut wm_class: Option<String> = None;
                let mut no_display = false;
                let mut in_entry = false;
                for line in text.lines() {
                    let line = line.trim();
                    if line.starts_with('[') {
                        in_entry = line == "[Desktop Entry]";
                        continue;
                    }
                    if !in_entry {
                        continue;
                    }
                    if let Some(v) = line.strip_prefix("Exec=") {
                        exec = Some(v.to_string());
                    } else if line == "NoDisplay=true" {
                        no_display = true;
                    } else if let Some(v) = line.strip_prefix("StartupWMClass=") {
                        wm_class = Some(v.trim().to_string());
                    }
                }
                if no_display {
                    continue;
                }
                let Some(exec) = exec else { continue };
                if exec_binary_name(&exec).is_none() {
                    continue;
                }
                let stem = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let app_id = wm_class.filter(|s| !s.is_empty()).unwrap_or(stem);
                for alias in exec_aliases(&exec) {
                    // Alias binary yang sama dipakai banyak entri, misalnya
                    // Brave dan PWA nya. Yang pertama menang agar stabil.
                    map.entry(alias).or_insert_with(|| app_id.clone());
                }
                map.entry(app_id.clone()).or_insert(app_id);
            }
        }
        map
    })
}

fn exec_binary_name(exec: &str) -> Option<String> {
    let mut tokens = exec.split_whitespace();
    let mut token = tokens.next()?.trim_matches('"');
    if token == "env" {
        token = tokens.find(|t| !t.contains('='))?.trim_matches('"');
    }
    let base = token.rsplit('/').next().unwrap_or(token);
    if base.is_empty() {
        None
    } else {
        Some(base.to_string())
    }
}

/// Alias nama binary dari Exec: token asli, target symlink, dan binary di script wrapper.
fn exec_aliases(exec: &str) -> Vec<String> {
    let mut aliases: Vec<String> = Vec::new();
    let mut token = exec
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_matches('"');
    if token == "env" {
        if let Some(next) = exec.split_whitespace().find(|t| !t.contains('=')) {
            token = next.trim_matches('"');
        }
    }
    let mut push = |name: &str, aliases: &mut Vec<String>| {
        if !name.is_empty() && !aliases.iter().any(|a| a == name) {
            aliases.push(name.to_string());
        }
    };
    if let Some(base) = exec_binary_name(token) {
        push(&base, &mut aliases);
    }
    let resolved: Option<std::path::PathBuf> = if token.contains('/') {
        Some(std::path::PathBuf::from(token))
    } else {
        std::env::var_os("PATH").and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|dir| dir.join(token))
                .find(|p| p.exists())
        })
    };
    if let Some(path) = resolved {
        let canonical = std::fs::canonicalize(&path).unwrap_or(path.clone());
        if let Some(name) = canonical
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
        {
            push(&name, &mut aliases);
        }
        if let Ok(text) = std::fs::read_to_string(&canonical) {
            let head: String = text.chars().take(65536).collect();
            for alias in script_executable_aliases(&head) {
                push(&alias, &mut aliases);
            }
        }
        if let Some(dir) = canonical.parent() {
            let canonical_name = canonical
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if canonical_name.starts_with(&format!("{name}-")) {
                        push(&name, &mut aliases);
                    }
                }
            }
        }
    }
    aliases
}

/// Nama binary dari token bertanda path di dalam teks script wrapper.
fn script_executable_aliases(text: &str) -> Vec<String> {
    let mut aliases: Vec<String> = Vec::new();
    for raw in text.split_whitespace() {
        let token = raw.trim_matches(|c| matches!(c, '"' | '\'' | ';' | '|' | '&' | ')'));
        if !token.contains('/') {
            continue;
        }
        let starts_ok = token.starts_with('/')
            || token.starts_with('$')
            || token.starts_with('.')
            || token.starts_with('~');
        if !starts_ok {
            continue;
        }
        let base = token.rsplit('/').next().unwrap_or("");
        let clean: String = base
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
            .collect();
        if clean.len() >= 2 && !aliases.contains(&clean) {
            aliases.push(clean);
        }
    }
    aliases
}

/// Komponen sesi yang sengaja tidak dihitung sebagai aplikasi terbuka pengguna.
fn is_session_component(app_id: &str) -> bool {
    app_id == "org.gnome.Shell"
        || app_id.starts_with("xdg-desktop-portal")
        || app_id.starts_with("org.freedesktop.Xwayland")
        || app_id.starts_with("org.freedesktop.IBus.Panel")
        || app_id == "org.gnome.Evolution-alarm-notify"
        || app_id.starts_with("org.gnome.RemoteDesktop.")
}

/// Nama binary dari entri autostart bawaan, dibangun sekali.
fn autostart_binaries() -> &'static HashSet<String> {
    static SET: std::sync::OnceLock<HashSet<String>> = std::sync::OnceLock::new();
    SET.get_or_init(|| {
        let mut dirs = vec![std::path::PathBuf::from("/etc/xdg/autostart")];
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(std::path::PathBuf::from(home).join(".config/autostart"));
        }
        let mut set = HashSet::new();
        for dir in dirs {
            let Ok(read_dir) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in read_dir.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.extension().is_none_or(|x| x != "desktop") {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                for line in text.lines() {
                    if let Some(exec) = line.trim().strip_prefix("Exec=") {
                        if let Some(binary) = exec_binary_name(exec) {
                            set.insert(binary);
                        }
                        break;
                    }
                }
            }
        }
        set
    })
}

/// True bila proses berjalan sebagai layanan systemd, bukan aplikasi sesi pengguna.
fn in_systemd_service(pid: u32) -> bool {
    let Ok(text) = std::fs::read_to_string(format!("/proc/{pid}/cgroup")) else {
        return false;
    };
    let Some(path) = text.lines().last() else {
        return false;
    };
    let mut seen_user_manager = false;
    for segment in path.split('/') {
        if segment.contains('@') && segment.ends_with(".service") {
            seen_user_manager = true;
            continue;
        }
        if segment.ends_with(".service") {
            return true;
        }
        let _ = seen_user_manager;
    }
    false
}

/// Waktu boot sistem dari /proc/stat untuk mengubah tick proses menjadi epoch.
fn boot_time() -> Option<i64> {
    let text = std::fs::read_to_string("/proc/stat").ok()?;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("btime ") {
            return v.trim().parse::<i64>().ok();
        }
    }
    None
}

/// Field starttime (field 22) dari teks /proc/<pid>/stat.
fn parse_process_start_ticks(stat_text: &str) -> Option<u64> {
    let close = stat_text.rfind(')')?;
    let fields: Vec<&str> = stat_text[close + 1..].split_whitespace().collect();
    fields.get(19)?.parse::<u64>().ok()
}

/// Waktu mulai proses sebagai epoch detik, dengan USER_HZ umum 100.
fn process_start_epoch(pid: u32, btime: i64) -> Option<i64> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let ticks = parse_process_start_ticks(&text)?;
    Some(btime + (ticks / 100) as i64)
}

/// Mengambil peta app_id yang sedang terbuka ke waktu mulai proses paling awalnya.
pub fn poll_open_apps() -> HashMap<String, i64> {
    let map = desktop_app_map();
    let self_pid = std::process::id();
    let btime = boot_time().unwrap_or(0);
    let mut apps: HashMap<String, i64> = HashMap::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return apps;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let name = entry.file_name();
        let Ok(pid) = name.to_string_lossy().parse::<u32>() else {
            continue;
        };
        if pid == self_pid {
            continue;
        }
        let Ok(cmdline) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
            continue;
        };
        if cmdline.is_empty() {
            continue;
        }
        let first = cmdline.split(|b| *b == 0).next().unwrap_or(&[]);
        let binary = String::from_utf8_lossy(first);
        let base = binary.rsplit('/').next().unwrap_or("");
        if base.is_empty() || base == "hariku" {
            continue;
        }
        // Hanya aplikasi yang dibuka pengguna, bukan layanan bawaan.
        if base == "distrobox"
            || base == "distrobox-enter"
            || base == "podman"
            || base == "docker"
            || base == "conmon"
        {
            continue;
        }
        if String::from_utf8_lossy(&cmdline)
            .to_lowercase()
            .contains("distrobox")
        {
            continue;
        }
        if autostart_binaries().contains(base) {
            continue;
        }
        if in_systemd_service(pid) {
            continue;
        }
        if let Some(app_id) = map.get(base) {
            if is_session_component(app_id) {
                continue;
            }
            // Mode service aplikasi tidak dihitung sebagai aplikasi terbuka.
            if String::from_utf8_lossy(&cmdline).contains("--gapplication-service") {
                continue;
            }
            if let Some(start) = process_start_epoch(pid, btime) {
                let entry = apps.entry(app_id.clone()).or_insert(start);
                if start < *entry {
                    *entry = start;
                }
            }
        }
    }
    if std::env::var_os("HARIKU_DEBUG_PROCESSES").is_some() {
        let brave_entries: Vec<(&String, &String)> = map
            .iter()
            .filter(|(k, v)| k.contains("brave") || v.contains("brave"))
            .collect();
        let mut sorted: Vec<&String> = apps.keys().collect();
        sorted.sort();
        eprintln!("[hariku-debug] brave map={brave_entries:?} apps={sorted:?}");
    }
    apps
}

/// Mencari path sesi login1 milik proses ini untuk sinyal Lock/Unlock.
async fn session_path(
    conn: &Connection,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let pid = std::process::id();
    let reply = conn
        .call_method(
            Some("org.freedesktop.login1"),
            "/org/freedesktop/login1",
            Some("org.freedesktop.login1.Manager"),
            "GetSessionByPID",
            &pid,
        )
        .await?;
    let path = reply.body().deserialize::<zbus::zvariant::OwnedValue>()?;
    Ok(value_to_string(&path).unwrap_or_default())
}

/// Mendengarkan PrepareForSleep dan Lock/Unlock, meneruskan ke channel.
pub async fn watch_login1(
    conn: Connection,
    tx: tokio::sync::mpsc::Sender<SystemEvent>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use futures_util::StreamExt;
    use zbus::MessageStream;

    let session = session_path(&conn).await.unwrap_or_default();

    let rules = [
        "type='signal',sender='org.freedesktop.login1',interface='org.freedesktop.login1.Manager',member='PrepareForSleep'",
        "type='signal',sender='org.freedesktop.login1',interface='org.freedesktop.login1.Session',member='Lock'",
        "type='signal',sender='org.freedesktop.login1',interface='org.freedesktop.login1.Session',member='Unlock'",
    ];
    for rule in rules {
        conn.call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "AddMatch",
            &rule,
        )
        .await?;
    }

    let mut stream = MessageStream::from(&conn);
    while let Some(Ok(message)) = stream.next().await {
        let header = message.header();
        let member = header.member().map(|m| m.to_string()).unwrap_or_default();
        let path = header.path().map(|p| p.to_string()).unwrap_or_default();
        let event = match member.as_str() {
            "PrepareForSleep" => {
                let sleeping: bool = message.body().deserialize().unwrap_or(false);
                Some(SystemEvent::PrepareForSleep(sleeping))
            }
            "Lock" if session.is_empty() || path == session => Some(SystemEvent::Locked(true)),
            "Unlock" if session.is_empty() || path == session => Some(SystemEvent::Locked(false)),
            _ => None,
        };
        if let Some(event) = event {
            if tx.send(event).await.is_err() {
                break;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alias_script_wrapper_menemukan_binary_utama() {
        let script = "#!/bin/bash\n\"$HERE/brave\" \"$@\" || true\n";
        let aliases = script_executable_aliases(script);
        assert!(aliases.contains(&"brave".to_string()));
    }

    #[test]
    fn komponen_sesi_terfilter() {
        assert!(is_session_component("org.gnome.Shell"));
        assert!(is_session_component("xdg-desktop-portal-gtk"));
        assert!(!is_session_component("brave-browser"));
    }

    #[test]
    fn tick_mulai_proses_dibaca_dari_stat() {
        let fields: Vec<&str> = std::iter::repeat("0").take(19).collect();
        let filler = fields.join(" ");
        let stat = format!("123 (brave) {filler} 456789 0 0");
        assert_eq!(parse_process_start_ticks(&stat), Some(456789));
    }
}

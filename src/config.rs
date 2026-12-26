//! Konfigurasi daemon dan helper waktu lokal.
//!
//! Path mengikuti XDG di Linux: data di `~/.local/share/hariku`,
//! konfigurasi di `~/.config/hariku`, soket di `$XDG_RUNTIME_DIR`.
//! Environment variable `HARIKU_DB`, `HARIKU_EVENTS_SOCKET`, dan
//! `HARIKU_CONTROL_SOCKET` bisa menimpanya, terutama untuk pengujian.

use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub db_path: PathBuf,
    pub events_socket: PathBuf,
    pub control_socket: PathBuf,
    /// Ambang idle dalam menit. Nilai ini juga dipakai ekstensi GNOME
    /// sebagai timeout idle monitor, jadi keduanya harus selaras.
    pub idle_threshold_minutes: u64,
    /// Interval polling MPRIS dalam detik.
    pub mpris_poll_seconds: u64,
    /// Interval checkpoint segmen dalam detik.
    pub checkpoint_seconds: u64,
}

#[derive(Debug, Deserialize, Default)]
struct FileConfig {
    daemon: Option<DaemonSection>,
}

#[derive(Debug, Deserialize, Default)]
struct DaemonSection {
    idle_threshold_minutes: Option<u64>,
    mpris_poll_seconds: Option<u64>,
    checkpoint_seconds: Option<u64>,
}

fn xdg_data_home() -> PathBuf {
    if let Ok(v) = std::env::var("XDG_DATA_HOME") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".local/share")
}

fn xdg_config_home() -> PathBuf {
    if let Ok(v) = std::env::var("XDG_CONFIG_HOME") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".config")
}

fn runtime_dir() -> PathBuf {
    if let Ok(v) = std::env::var("XDG_RUNTIME_DIR") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    std::env::temp_dir()
}

impl Config {
    /// Memuat konfigurasi, membaca file TOML opsional bila ada.
    /// File yang tidak valid tidak menggagalkan daemon: nilai default
    /// dipakai dan peringatan ditulis ke log standar.
    pub fn load() -> Self {
        let data_dir = xdg_data_home().join("hariku");
        let runtime = runtime_dir().join("hariku");
        let mut cfg = Self {
            db_path: std::env::var("HARIKU_DB")
                .map(PathBuf::from)
                .unwrap_or_else(|_| data_dir.join("hariku.db")),
            events_socket: std::env::var("HARIKU_EVENTS_SOCKET")
                .map(PathBuf::from)
                .unwrap_or_else(|_| runtime.join("events.sock")),
            control_socket: std::env::var("HARIKU_CONTROL_SOCKET")
                .map(PathBuf::from)
                .unwrap_or_else(|_| runtime.join("control.sock")),
            idle_threshold_minutes: 5,
            mpris_poll_seconds: 2,
            checkpoint_seconds: 60,
        };

        let config_path = xdg_config_home().join("hariku").join("config.toml");
        if let Ok(text) = std::fs::read_to_string(&config_path) {
            match toml::from_str::<FileConfig>(&text) {
                Ok(parsed) => {
                    if let Some(section) = parsed.daemon {
                        if let Some(v) = section.idle_threshold_minutes {
                            cfg.idle_threshold_minutes = v.max(1);
                        }
                        if let Some(v) = section.mpris_poll_seconds {
                            cfg.mpris_poll_seconds = v.max(1);
                        }
                        if let Some(v) = section.checkpoint_seconds {
                            cfg.checkpoint_seconds = v.max(5);
                        }
                    }
                }
                Err(err) => {
                    eprintln!("[hariku] config.toml tidak valid, memakai default: {err}");
                }
            }
        }
        cfg
    }

    /// Direktori soket harus ada sebelum bind.
    pub fn ensure_runtime_dir(&self) {
        if let Some(parent) = self.events_socket.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        if let Some(parent) = self.control_socket.parent() {
            std::fs::create_dir_all(parent).ok();
        }
    }
}

/// Bagian hari lokal dari sebuah timestamp dan timestamp tengah
/// malam lokal di awal hari yang sama. Dipakai tracker untuk
/// memecah segmen tepat di pergantian hari.
pub fn day_and_start(ts: i64) -> (String, i64) {
    use chrono::TimeZone;
    let dt = chrono::Local.timestamp_opt(ts, 0).single().unwrap_or_else(|| chrono::Local::now());
    let day = dt.format("%Y-%m-%d").to_string();
    let start_naive = dt.date_naive().and_hms_opt(0, 0, 0).unwrap_or_default();
    let start = chrono::Local
        .from_local_datetime(&start_naive)
        .earliest()
        .map(|d| d.timestamp())
        .unwrap_or(ts);
    (day, start)
}

/// Format jam lokal HH:MM dari timestamp untuk tampilan CLI.
pub fn format_ts(ts: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|d| d.format("%H:%M").to_string())
        .unwrap_or_else(|| "--:--".to_string())
}

/// Timestamp sekarang dalam detik.
pub fn now_ts() -> i64 {
    chrono::Local::now().timestamp()
}

/// String hari lokal hari ini, dan timestamp awal harinya.
pub fn today_parts() -> (String, i64, i64) {
    let ts = now_ts();
    let (day, start) = day_and_start(ts);
    (day, ts, start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hari_dan_awal_hari_konsisten() {
        let (day, start) = day_and_start(1_700_000_000);
        assert_eq!(day.len(), 10);
        assert!(start <= 1_700_000_000);
        assert!(1_700_000_000 - start < 86_400);
        // Timestamp tepat di awal hari harus memetakan ke awal hari itu.
        let (day2, start2) = day_and_start(start);
        assert_eq!(day, day2);
        assert_eq!(start, start2);
    }
}

//! Protokol soket Unix lokal antara komponen Hariku.
//!
//! Ada dua soket teks JSON-lines:
//! - soket event: ekstensi GNOME menulis event fokus dan idle,
//!   daemon tidak pernah menjawab di soket ini.
//! - soket kontrol: CLI dan dashboard mengirim perintah dan membaca
//!   satu baris JSON jawaban per perintah.
//!
//! Kontrak lengkapnya didokumentasikan di `docs/API.md`. Waktu event
//! memakai waktu terima daemon bila field `at` kosong, supaya tidak ada
//! masalah perbedaan jam antar proses.

use serde::{Deserialize, Serialize};

/// Event dari ekstensi GNOME Shell.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GnomeEvent {
    /// Salam pembuka setelah tersambung, untuk log.
    Hello {
        #[serde(default)]
        version: Option<String>,
    },
    /// Window fokus berpindah aplikasi.
    Focus {
        app_id: String,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        at: Option<i64>,
    },
    /// Judul window aplikasi fokus berubah di dalam aplikasi yang sama.
    Title {
        app_id: String,
        title: String,
        #[serde(default)]
        at: Option<i64>,
    },
    /// Status idle global dari idle monitor GNOME berubah.
    Idle {
        idle: bool,
        #[serde(default)]
        at: Option<i64>,
    },
    /// Layar terkunci atau terbuka menurut GNOME Shell.
    Lock {
        locked: bool,
        #[serde(default)]
        at: Option<i64>,
    },
}

impl GnomeEvent {
    /// Timestamp dari payload bila dikirim pengirim, selain itu None
    /// dan pemanggil memakai waktu sekarang.
    pub fn at(&self) -> Option<i64> {
        match self {
            GnomeEvent::Focus { at, .. }
            | GnomeEvent::Title { at, .. }
            | GnomeEvent::Idle { at, .. }
            | GnomeEvent::Lock { at, .. } => *at,
            GnomeEvent::Hello { .. } => None,
        }
    }
}

/// Perintah kontrol dari CLI dan dashboard.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum ControlCommand {
    Ping,
    Status,
    Pause,
    Resume,
    PrivateList,
    PrivateAdd { app_id: String },
    PrivateRemove { app_id: String },
    DeleteDay { day: String },
    DeleteApp { app_id: String },
    /// day kosong berarti hari ini menurut daemon.
    NoteAdd {
        #[serde(default)]
        day: Option<String>,
        #[serde(default)]
        mood: Option<String>,
        body: String,
    },
}

/// Jawaban generik soket kontrol: satu baris JSON per perintah.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlResponse {
    pub ok: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl ControlResponse {
    pub fn ok(message: impl Into<String>) -> Self {
        Self {
            ok: true,
            message: message.into(),
            data: None,
        }
    }

    pub fn ok_data(message: impl Into<String>, data: serde_json::Value) -> Self {
        Self {
            ok: true,
            message: message.into(),
            data: Some(data),
        }
    }

    pub fn err(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: message.into(),
            data: None,
        }
    }
}

//! Model data inti Hariku.
//!
//! File ini hanya berisi struktur data polos (tanpa logika I/O) supaya
//! dipakai bersama oleh daemon, lapisan database, tracker, dan CLI.
//! Waktu selalu disimpan sebagai Unix timestamp (detik) agar tidak ambigu
//! lintas zona waktu; kolom `day` adalah tanggal lokal `YYYY-MM-DD` yang
//! diturunkan darinya untuk query laporan per hari dan per bulan.

/// Satu segmen aplikasi aktif yang berkesinambungan.
///
/// Segmen ditutup setiap kali fokus berpindah aplikasi, user menjadi idle,
/// layar terkunci, sistem tidur, perekaman dijeda, tengah malam, atau
/// checkpoint berkala. Satu sesi panjang karena itu bisa tersimpan sebagai
/// beberapa baris segmen; laporan memakai SUM atas semua segmen.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct FocusSegment {
    /// Identifier aplikasi (wm_class dari GNOME, misalnya "brave-browser").
    pub app_id: String,
    /// Judul window saat segmen berjalan. None untuk aplikasi privat,
    /// yang judulnya sengaja tidak disimpan demi privasi.
    pub window_title: Option<String>,
    /// Waktu mulai segmen (Unix detik).
    pub started_at: i64,
    /// Waktu selesai segmen (Unix detik).
    pub ended_at: i64,
    /// Tanggal lokal dari `started_at`, format `YYYY-MM-DD`.
    pub day: String,
}

impl FocusSegment {
    /// Durasi segmen dalam detik. Tidak pernah negatif karena tracker
    /// menjaga invarian ended_at >= started_at.
    pub fn seconds(&self) -> i64 {
        (self.ended_at - self.started_at).max(0)
    }
}

/// Jenis interval aktivitas sistem untuk menghitung jam laptop menyala,
/// jam idle, dan rentang aktifitas harian.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityKind {
    /// User sedang aktif dan aplikasi sedang difokuskan catatannya.
    Active,
    /// User tidak memberi input melewati ambang idle.
    Idle,
    /// Layar terkunci (Wayland session lock / login1).
    Locked,
    /// Sistem dalam keadaan suspend/sleep.
    Asleep,
}

impl ActivityKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ActivityKind::Active => "active",
            ActivityKind::Idle => "idle",
            ActivityKind::Locked => "locked",
            ActivityKind::Asleep => "asleep",
        }
    }
}

/// Satu interval keadaan sistem yang berkesinambungan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityInterval {
    pub kind: ActivityKind,
    pub started_at: i64,
    pub ended_at: i64,
    pub day: String,
}

impl ActivityInterval {
    pub fn seconds(&self) -> i64 {
        (self.ended_at - self.started_at).max(0)
    }
}

/// Alasan sebuah sesi lagu berakhir. Disimpan apa adanya supaya definisi
/// skip dan replay bisa dihitung ulang dari data mentah kapan pun.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicEndReason {
    /// Lagu didengar sampai selesai (atau autoplay lagu berikutnya).
    Completed,
    /// Pengguna berpindah ke lagu lain sebelum lagu ini selesai.
    Skipped,
    /// Pengguna memutar ulang lagu yang sama dari awal di tengah jalan.
    Restarted,
    /// Player ditutup atau berhenti merespons sebelum lagu selesai.
    PlayerClosed,
    /// Daemon berhenti atau perekaman dijeda di tengah lagu.
    Interrupted,
}

impl MusicEndReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            MusicEndReason::Completed => "completed",
            MusicEndReason::Skipped => "skipped",
            MusicEndReason::Restarted => "restarted",
            MusicEndReason::PlayerClosed => "player_closed",
            MusicEndReason::Interrupted => "interrupted",
        }
    }
}

/// Satu sesi mendengarkan sebuah lagu dari sebuah player MPRIS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MusicSession {
    /// Nama player, misalnya bus name MPRIS milik Brave.
    pub player: String,
    /// MPRIS trackid bila tersedia. Bisa kosong pada player tertentu.
    pub track_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Panjang lagu dalam mikrodetik dari metadata MPRIS (mpris:length).
    pub length_us: i64,
    pub started_at: i64,
    pub ended_at: i64,
    /// Total detik yang benar-benar diputar (bukan waktu dinding).
    pub played_seconds: i64,
    pub end_reason: MusicEndReason,
    /// True bila sesi ini adalah pemutaran ulang lagu yang sama
    /// setelah sesi sebelumnya selesai natural atau di-restart.
    pub is_replay: bool,
    pub day: String,
}

/// Identitas lagu untuk mencocokkan track antar-polling MPRIS.
/// trackid adalah yang paling stabil bila tersedia; fallback memakai judul + artis.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrackIdentity {
    pub player: String,
    pub track_id: String,
    pub title: String,
    pub artist: String,
}

impl TrackIdentity {
    pub fn new(player: &str, track_id: &str, title: &str, artist: &str) -> Self {
        Self {
            player: player.to_string(),
            track_id: track_id.to_string(),
            title: title.to_string(),
            artist: artist.to_string(),
        }
    }

    /// Dua snapshot dianggap lagu yang sama bila player sama dan
    /// (trackid sama-sama ada dan sama) atau (judul dan artis sama).
    pub fn same_track(&self, other: &TrackIdentity) -> bool {
        if self.player != other.player {
            return false;
        }
        if !self.track_id.is_empty() && !other.track_id.is_empty() {
            return self.track_id == other.track_id;
        }
        self.title == other.title && self.artist == other.artist
    }
}

/// Snapshot hasil polling satu player MPRIS pada satu momen waktu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerSnapshot {
    pub player: String,
    pub playback_status: String,
    pub track_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub length_us: i64,
    pub position_us: Option<i64>,
}

impl PlayerSnapshot {
    pub fn identity(&self) -> TrackIdentity {
        TrackIdentity::new(&self.player, &self.track_id, &self.title, &self.artist)
    }

    pub fn is_playing(&self) -> bool {
        self.playback_status == "Playing"
    }

    /// Posisi mendekati akhir lagu, dipakai membedakan selesai natural
    /// dengan pindah lagu di tengah jalan.
    pub fn near_end(&self) -> bool {
        match self.position_us {
            Some(pos) if self.length_us > 0 => {
                let remaining_us = self.length_us - pos;
                remaining_us <= 3_000_000 || remaining_us < 0
            }
            _ => false,
        }
    }
}

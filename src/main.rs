//! Entry point CLI Hariku: daemon, laporan, dan perintah kontrol.
//! Satu binary menjalankan semua peran supaya instalasi tetap ringkas.

use clap::{Parser, Subcommand};
use hariku::config::{self, format_ts, Config};
use hariku::daemon;
use hariku::db::{self, DaySummary, MonthSummary};
use hariku::protocol::{ControlCommand, ControlResponse};

#[derive(Parser)]
#[command(
    name = "hariku",
    version,
    about = "Pencatat aktivitas komputer lokal (Linux GNOME Wayland)"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Menjalankan daemon pencatat (dipakai systemd user service).
    Daemon,
    /// Ringkasan hari ini.
    Today {
        /// Keluaran JSON.
        #[arg(long)]
        json: bool,
    },
    /// Ringkasan satu bulan, format YYYY-MM. Default bulan berjalan.
    Month {
        /// Bulan dalam format YYYY-MM.
        month: Option<String>,
        /// Keluaran JSON.
        #[arg(long)]
        json: bool,
    },
    /// Status daemon, perekaman, dan musik yang sedang diputar.
    Status {
        /// Keluaran JSON.
        #[arg(long)]
        json: bool,
    },
    /// Menjeda perekaman sampai dilanjutkan.
    Pause,
    /// Melanjutkan perekaman yang dijeda.
    Resume,
    /// Mengelola daftar aplikasi privat (judul window tidak disimpan).
    Private {
        #[command(subcommand)]
        action: PrivateAction,
    },
    /// Menghapus data per hari atau per aplikasi.
    Delete {
        /// Hari dalam format YYYY-MM-DD.
        #[arg(long)]
        day: Option<String>,
        /// app_id aplikasi, sama persis seperti di laporan.
        #[arg(long)]
        app: Option<String>,
    },
    /// Menulis catatan jurnal untuk satu hari.
    Note {
        /// Isi catatan.
        body: String,
        /// Mood singkat, misalnya senang atau lelah.
        #[arg(long)]
        mood: Option<String>,
        /// Hari dalam format YYYY-MM-DD. Default hari ini.
        #[arg(long)]
        day: Option<String>,
    },
}

#[derive(Subcommand)]
enum PrivateAction {
    /// Menampilkan daftar aplikasi privat.
    List,
    /// Menambah aplikasi ke daftar privat.
    Add { app_id: String },
    /// Menghapus aplikasi dari daftar privat.
    Remove { app_id: String },
}

fn format_duration(seconds: i64) -> String {
    // Tampilan hanya jam dan menit, detik dibuang sesuai kebutuhan ringkas.
    let total_minutes = seconds.max(0) / 60;
    let h = total_minutes / 60;
    let m = total_minutes % 60;
    if h > 0 {
        format!("{h}j {m}m")
    } else {
        format!("{m}m")
    }
}

fn print_day(day: &DaySummary) {
    println!("Hariku - {}", day.day);
    println!(
        "Waktu aktif aplikasi : {}",
        format_duration(day.active_seconds)
    );
    println!(
        "Laptop menyala       : {}",
        format_duration(day.laptop_on_seconds)
    );
    println!(
        "Waktu idle           : {}",
        format_duration(day.idle_seconds)
    );
    if let (Some(first), Some(last)) = (day.first_active_at, day.last_active_at) {
        println!("Aktif pertama        : {}", format_ts(first));
        println!("Aktif terakhir       : {}", format_ts(last));
    }
    if !day.top_apps.is_empty() {
        println!("\nAplikasi teratas:");
        for app in &day.top_apps {
            let ctx = app.example_title.as_deref().unwrap_or("-");
            println!(
                "  {:<28} {:>12}  ({})",
                app.app_id,
                format_duration(app.seconds),
                ctx
            );
        }
    }
    if !day.opened_apps.is_empty() {
        println!("\nAplikasi yang dibuka hari ini:");
        for app in &day.opened_apps {
            println!(
                "  {:<28} {:>12}  terbuka {}x",
                app.app_id,
                format_duration(app.seconds),
                app.sessions
            );
        }
    }
    let long_projects: Vec<_> = day.projects.iter().filter(|p| p.seconds >= 600).collect();
    if !long_projects.is_empty() {
        println!("\nProyek minimal 10 menit:");
        for p in &long_projects {
            println!(
                "  {:<28} {:>12}  ({})",
                p.folder,
                format_duration(p.seconds),
                p.app_id
            );
        }
    }
    if !day.top_tracks.is_empty() {
        println!("\nMusik teratas hari ini:");
        for t in &day.top_tracks {
            println!(
                "  {:<34} {:>12}  plays={} skip={} replay={}",
                format!("{} - {}", t.title, t.artist),
                format_duration(t.played_seconds),
                t.plays,
                t.skips,
                t.replays
            );
        }
    }
    if !day.notes.is_empty() {
        println!("\nJurnal:");
        for n in &day.notes {
            match &n.mood {
                Some(mood) => println!("  [{}] {}", mood, n.body),
                None => println!("  {}", n.body),
            }
        }
    }
}

fn print_month(month: &MonthSummary) {
    println!("Hariku - {}", month.month);
    println!("Hari aktif           : {} hari", month.active_days);
    println!(
        "Waktu aktif aplikasi : {}",
        format_duration(month.focus_seconds)
    );
    println!(
        "Laptop menyala       : {}",
        format_duration(month.laptop_on_seconds)
    );
    println!(
        "Musik didengar       : {}",
        format_duration(month.music_seconds)
    );
    if !month.top_apps.is_empty() {
        println!("\nAplikasi teratas bulan ini:");
        for app in &month.top_apps {
            let ctx = app.example_title.as_deref().unwrap_or("-");
            println!(
                "  {:<28} {:>12}  ({})",
                app.app_id,
                format_duration(app.seconds),
                ctx
            );
        }
    }
    if !month.opened_apps.is_empty() {
        println!("\nAplikasi yang dibuka bulan ini:");
        for app in &month.opened_apps {
            println!(
                "  {:<28} {:>12}  terbuka {}x",
                app.app_id,
                format_duration(app.seconds),
                app.sessions
            );
        }
    }
    if !month.top_tracks.is_empty() {
        println!("\nLagu terlaris bulan ini:");
        for t in &month.top_tracks {
            println!(
                "  {:<34} {:>12}  plays={} skip={} replay={}",
                format!("{} - {}", t.title, t.artist),
                format_duration(t.played_seconds),
                t.plays,
                t.skips,
                t.replays
            );
        }
    }
    if !month.top_artists.is_empty() {
        println!("\nArtis terlaris:");
        for a in &month.top_artists {
            println!(
                "  {:<34} {:>12}  plays={}",
                a.artist,
                format_duration(a.played_seconds),
                a.plays
            );
        }
    }
    if !month.notes.is_empty() {
        println!("\nJurnal bulan ini ({} catatan):", month.notes.len());
        for n in &month.notes {
            match &n.mood {
                Some(mood) => println!("  {} [{}] {}", n.day, mood, n.body),
                None => println!("  {} {}", n.day, n.body),
            }
        }
    }
}

async fn control(cfg: &Config, command: ControlCommand) -> Result<ControlResponse, String> {
    daemon::send_control(cfg, &command)
        .await
        .map_err(|e| format!("tidak terhubung ke daemon ({e}). Daemon mungkin belum jalan."))
}

fn print_response(response: &ControlResponse) {
    if response.ok {
        println!("{}", response.message);
        if let Some(data) = &response.data {
            println!("{}", serde_json::to_string_pretty(data).unwrap_or_default());
        }
    } else {
        eprintln!("error: {}", response.message);
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let cfg = Config::load();
    let exit_code = run(cli, &cfg).await;
    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}

async fn run(cli: Cli, cfg: &Config) -> i32 {
    match cli.command {
        None | Some(Command::Daemon) => match daemon::run(cfg.clone()).await {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("daemon gagal jalan: {e}");
                1
            }
        },
        Some(Command::Today { json }) => {
            let (today, _, _) = config::today_parts();
            match db::Db::open(&cfg.db_path)
                .and_then(|d| d.day_summary(&today))
                .map_err(|e| e.to_string())
            {
                Ok(summary) => {
                    if json {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(&summary).unwrap_or_default()
                        );
                    } else {
                        print_day(&summary);
                    }
                    0
                }
                Err(e) => {
                    eprintln!("gagal membaca laporan: {e}");
                    1
                }
            }
        }
        Some(Command::Month { month, json }) => {
            let target = month.unwrap_or_else(|| chrono::Local::now().format("%Y-%m").to_string());
            match db::Db::open(&cfg.db_path)
                .and_then(|d| d.month_summary(&target))
                .map_err(|e| e.to_string())
            {
                Ok(summary) => {
                    if json {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(&summary).unwrap_or_default()
                        );
                    } else {
                        print_month(&summary);
                    }
                    0
                }
                Err(e) => {
                    eprintln!("gagal membaca laporan: {e}");
                    1
                }
            }
        }
        Some(Command::Status { json }) => match control(cfg, ControlCommand::Status).await {
            Ok(resp) if resp.ok => {
                if json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&resp.data).unwrap_or_default()
                    );
                } else {
                    print_response(&resp);
                }
                0
            }
            Ok(resp) => {
                print_response(&resp);
                1
            }
            Err(e) => {
                // Fallback baca database supaya status tetap berguna saat daemon mati.
                match db::Db::open(&cfg.db_path) {
                    Ok(d) => {
                        if json {
                            println!(
                                "{}",
                                serde_json::json!({
                                    "daemon": false,
                                    "paused": d.is_paused(),
                                    "private_apps": d.private_apps(),
                                    "last_focus": d.last_focus().ok().flatten(),
                                })
                            );
                        } else {
                            println!("daemon tidak terhubung ({e})");
                            println!("perekaman dijeda: {}", d.is_paused());
                            println!("aplikasi privat: {:?}", d.private_apps());
                        }
                        0
                    }
                    Err(err) => {
                        eprintln!("{e}; database juga gagal dibuka: {err}");
                        1
                    }
                }
            }
        },
        Some(Command::Pause) => match control(cfg, ControlCommand::Pause).await {
            Ok(resp) => {
                print_response(&resp);
                if resp.ok {
                    0
                } else {
                    1
                }
            }
            Err(e) => {
                eprintln!("{e}");
                1
            }
        },
        Some(Command::Resume) => match control(cfg, ControlCommand::Resume).await {
            Ok(resp) => {
                print_response(&resp);
                if resp.ok {
                    0
                } else {
                    1
                }
            }
            Err(e) => {
                eprintln!("{e}");
                1
            }
        },
        Some(Command::Private { action }) => {
            let command = match action {
                PrivateAction::List => ControlCommand::PrivateList,
                PrivateAction::Add { app_id } => ControlCommand::PrivateAdd { app_id },
                PrivateAction::Remove { app_id } => ControlCommand::PrivateRemove { app_id },
            };
            match control(cfg, command).await {
                Ok(resp) => {
                    print_response(&resp);
                    if resp.ok {
                        0
                    } else {
                        1
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    1
                }
            }
        }
        Some(Command::Delete { day, app }) => {
            if day.is_some() == app.is_some() {
                eprintln!("pilih tepat satu: --day YYYY-MM-DD atau --app APP_ID");
                return 2;
            }
            let command = if let Some(day) = day {
                ControlCommand::DeleteDay { day }
            } else {
                ControlCommand::DeleteApp {
                    app_id: app.unwrap(),
                }
            };
            match control(cfg, command).await {
                Ok(resp) => {
                    print_response(&resp);
                    if resp.ok {
                        0
                    } else {
                        1
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    1
                }
            }
        }
        Some(Command::Note { body, mood, day }) => {
            match control(
                cfg,
                ControlCommand::NoteAdd {
                    day: day.clone(),
                    mood: mood.clone(),
                    body: body.clone(),
                },
            )
            .await
            {
                Ok(resp) if resp.ok => {
                    print_response(&resp);
                    0
                }
                Ok(resp) => {
                    print_response(&resp);
                    1
                }
                Err(_) => {
                    // Daemon mati: tulis langsung agar jurnal tidak hilang.
                    let target_day = day.unwrap_or_else(|| config::today_parts().0);
                    match db::Db::open(&cfg.db_path)
                        .and_then(|d| {
                            d.add_note(&target_day, mood.as_deref(), &body, config::now_ts())
                        })
                        .map_err(|e| e.to_string())
                    {
                        Ok(_) => {
                            println!("jurnal tersimpan (daemon mati, tulis langsung ke database)");
                            0
                        }
                        Err(e) => {
                            eprintln!("gagal menyimpan jurnal: {e}");
                            1
                        }
                    }
                }
            }
        }
    }
}

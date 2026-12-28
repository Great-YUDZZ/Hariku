// Backend Tauri Hariku: laporan dari SQLite, kontrol lewat soket daemon.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use hariku::config::Config;
use hariku::db::{DaySummary, Db, MonthSummary, YearSummary};
use hariku::protocol::ControlResponse;
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

fn open_db() -> Result<Db, String> {
    let cfg = Config::load();
    Db::open(&cfg.db_path).map_err(|e| format!("database tidak bisa dibuka: {e}"))
}

#[tauri::command]
fn get_day_summary(day: String) -> Result<DaySummary, String> {
    open_db()?.day_summary(&day).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_month_summary(month: String) -> Result<MonthSummary, String> {
    open_db()?.month_summary(&month).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_year_summary(year: i64, reference_day: String) -> Result<YearSummary, String> {
    open_db()?
        .year_summary(year, &reference_day)
        .map_err(|e| e.to_string())
}

/// Mengirim satu perintah JSON Value ke soket kontrol daemon.
fn send_control_value(command: &Value) -> Result<ControlResponse, String> {
    let cfg = Config::load();
    let mut stream = UnixStream::connect(&cfg.control_socket)
        .map_err(|e| format!("tidak terhubung ke daemon ({e})"))?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
    stream.set_write_timeout(Some(Duration::from_secs(5))).ok();
    let request = serde_json::to_string(command).map_err(|e| e.to_string())?;
    stream
        .write_all(request.as_bytes())
        .map_err(|e| e.to_string())?;
    stream.write_all(b"\n").map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    if line.trim().is_empty() {
        return Err("daemon tidak menjawab".to_string());
    }
    serde_json::from_str::<ControlResponse>(&line).map_err(|e| e.to_string())
}

#[tauri::command]
async fn control(command: Value) -> Result<ControlResponse, String> {
    tauri::async_runtime::spawn_blocking(move || send_control_value(&command))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_status() -> Result<Value, String> {
    let command = serde_json::json!({"command": "status"});
    match tauri::async_runtime::spawn_blocking(move || send_control_value(&command)).await {
        Ok(Ok(resp)) if resp.ok => {
            return Ok(resp.data.unwrap_or(Value::Null));
        }
        _ => {}
    }
    // Fallback saat daemon mati: status dibaca langsung dari database.
    let db = open_db()?;
    let current_focus = db
        .last_focus()
        .ok()
        .flatten()
        .map(|seg| serde_json::json!([seg.app_id, seg.window_title]));
    Ok(serde_json::json!({
        "paused": db.is_paused(),
        "private_apps": db.private_apps(),
        "current_focus": current_focus,
        "now_playing": null,
        "known_players": [],
    }))
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_day_summary,
            get_month_summary,
            get_year_summary,
            get_status,
            control
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan aplikasi Hariku");
}

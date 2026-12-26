//! Polling MPRIS dan sinyal login1 lewat zbus.
//! Raw call dipakai supaya tidak tergantung macro proxy zbus.

use crate::models::PlayerSnapshot;
use std::collections::HashMap;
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
        let (mut title, mut artist, mut album, mut length_us, mut track_id) = (
            String::new(),
            String::new(),
            String::new(),
            0i64,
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
            length_us,
            position_us,
        });
    }
    snapshots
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

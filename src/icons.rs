//! Resolusi ikon aplikasi dan cover musik menjadi data URI.
//! Dipakai laporan database dan status daemon supaya frontend
//! tidak perlu membaca berkas sistem langsung.

use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

fn desktop_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/usr/share/applications")];
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            dirs.push(PathBuf::from(xdg).join("applications"));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share/applications"));
    }
    dirs
}

/// Memetakan app_id ke nama ikon dari entri desktop, dibangun sekali.
fn desktop_icon_names() -> &'static HashMap<String, String> {
    static MAP: OnceLock<HashMap<String, String>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut map: HashMap<String, String> = HashMap::new();
        for dir in desktop_dirs() {
            let Ok(read_dir) = std::fs::read_dir(&dir) else {
                continue;
            };
            let mut paths: Vec<PathBuf> = read_dir
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "desktop"))
                .collect();
            paths.sort();
            for path in paths {
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                let mut icon: Option<String> = None;
                let mut wm_class: Option<String> = None;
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
                    if let Some(v) = line.strip_prefix("Icon=") {
                        icon = Some(v.trim().to_string());
                    } else if let Some(v) = line.strip_prefix("StartupWMClass=") {
                        wm_class = Some(v.trim().to_string());
                    }
                }
                let Some(icon) = icon.filter(|s| !s.is_empty()) else {
                    continue;
                };
                let stem = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let app_id = wm_class
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| stem.clone());
                map.entry(app_id.clone()).or_insert_with(|| icon.clone());
                map.entry(stem).or_insert(icon);
            }
        }
        map
    })
}

fn icon_theme_name() -> String {
    if let Ok(home) = std::env::var("HOME") {
        let settings = PathBuf::from(home).join(".config/gtk-3.0/settings.ini");
        if let Ok(text) = std::fs::read_to_string(settings) {
            for line in text.lines() {
                let line = line.trim();
                if let Some(v) = line.strip_prefix("gtk-icon-theme-name=") {
                    let name = v.trim().to_string();
                    if !name.is_empty() {
                        return name;
                    }
                }
            }
        }
    }
    "Adwaita".to_string()
}

fn icon_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    let theme = icon_theme_name();
    if let Ok(home) = std::env::var("HOME") {
        roots.push(PathBuf::from(home).join(".local/share/icons").join(&theme));
    }
    roots.push(PathBuf::from("/usr/share/icons").join(&theme));
    if let Ok(home) = std::env::var("HOME") {
        roots.push(PathBuf::from(home).join(".local/share/icons/hicolor"));
    }
    roots.push(PathBuf::from("/usr/share/icons/hicolor"));
    roots
}

/// Mencari berkas ikon untuk satu nama ikon tema, mengutamakan PNG kecil.
fn find_icon_file(name: &str) -> Option<PathBuf> {
    if name.contains('/') {
        let direct = if let Some(rest) = name.strip_prefix("~/") {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(rest))?
        } else {
            PathBuf::from(name)
        };
        if direct.is_file() {
            return Some(direct);
        }
        return None;
    }
    for root in icon_roots() {
        for size in [48, 64, 128, 256, 512] {
            for ext in ["png", "svg"] {
                let candidate = root
                    .join(format!("{size}x{size}"))
                    .join("apps")
                    .join(format!("{name}.{ext}"));
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        let scalable = root.join("scalable/apps").join(format!("{name}.svg"));
        if scalable.is_file() {
            return Some(scalable);
        }
    }
    for candidate in [
        PathBuf::from(format!("/usr/share/pixmaps/{name}.png")),
        PathBuf::from(format!("/usr/share/pixmaps/{name}.svg")),
    ] {
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn mime_for_path(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "svg" => "image/svg+xml",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "image/png",
    }
}

fn encode_file_data_uri(path: &Path) -> Option<String> {
    let metadata = std::fs::metadata(path).ok()?;
    if metadata.len() == 0 || metadata.len() > 512 * 1024 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    Some(format!(
        "data:{};base64,{}",
        mime_for_path(path),
        STANDARD.encode(bytes)
    ))
}

/// Data URI ikon untuk satu app_id, di-cache per proses.
pub fn app_icon_data_uri(app_id: &str) -> Option<String> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(hit) = guard.get(app_id) {
            return hit.clone();
        }
    }
    let icon_name = desktop_icon_names().get(app_id).cloned();
    let icon_path = icon_name.as_deref().and_then(find_icon_file);
    let resolved = icon_path
        .as_ref()
        .and_then(|path| encode_file_data_uri(path));
    if std::env::var_os("HARIKU_DEBUG_ICONS").is_some() {
        eprintln!(
            "[hariku-debug] app={app_id} icon_name={icon_name:?} path={icon_path:?} resolved={}",
            resolved.is_some()
        );
    }
    if let Ok(mut guard) = cache.lock() {
        guard.insert(app_id.to_string(), resolved.clone());
    }
    resolved
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(value) = u8::from_str_radix(hex, 16) {
                out.push(value);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Mengubah artUrl MPRIS menjadi URL yang bisa dimuat webview.
/// URL http diteruskan apa adanya, berkas lokal dibaca sebagai data URI.
pub fn art_to_data_uri(art_url: &str) -> Option<String> {
    let url = art_url.trim();
    if url.is_empty() {
        return None;
    }
    if url.starts_with("http://") || url.starts_with("https://") {
        return Some(url.to_string());
    }
    if let Some(rest) = url.strip_prefix("file://") {
        let path = PathBuf::from(percent_decode(rest));
        let encoded = encode_file_data_uri(&path);
        if std::env::var_os("HARIKU_DEBUG_ICONS").is_some() {
            eprintln!(
                "[hariku-debug] art path={path:?} encoded={}",
                encoded.is_some()
            );
        }
        return encoded;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn art_http_diteruskan_dan_kosong_ditolak() {
        assert_eq!(
            art_to_data_uri("https://example.com/cover.jpg").as_deref(),
            Some("https://example.com/cover.jpg")
        );
        assert_eq!(art_to_data_uri(""), None);
        assert_eq!(art_to_data_uri("file:///tidak/ada/cover.png"), None);
    }

    #[test]
    fn art_file_lokal_menjadi_data_uri() {
        let path = std::env::temp_dir().join("hariku-cover-test.png");
        std::fs::write(&path, [0x89, 0x50, 0x4E, 0x47]).unwrap();
        let uri = art_to_data_uri(&format!("file://{}", path.display())).unwrap();
        assert!(uri.starts_with("data:image/png;base64,"));
        let _ = std::fs::remove_file(path);
    }
}

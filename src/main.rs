mod auth;
mod ui;

use auth::{check_user_permission, resolve_shared_dir, AuthResult, AuthStore, UserInfo};
use bytes::Bytes;
use chrono::{DateTime, Local, SecondsFormat, Utc};
use dashmap::DashMap;
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full};
use hyper::body::{Frame, Incoming};
use hyper::header::{
    ACCEPT_RANGES, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, COOKIE,
    LAST_MODIFIED, LOCATION, RANGE, SET_COOKIE,
};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use percent_encoding::{percent_decode_str, utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::convert::Infallible;
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::SocketAddr;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Instant, SystemTime};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use ui::{
    escape_html, generate_explorer_html, render_403_page, render_login_page, ExplorerItem,
};
use walkdir::WalkDir;

type RespBody = BoxBody<Bytes, std::io::Error>;

const CHUNK_SIZE: usize = 4 * 1024 * 1024; // 4MB streaming buffer

#[derive(Serialize)]
struct TrafficLogEntry<'a> {
    timestamp: String,
    username: &'a str,
    ip: &'a str,
    host: &'a str,
    action: &'a str,
    details: &'a str,
    status: &'a str,
}

struct JobState {
    id: String,
    job_type: String,
    filename: String,
    total_bytes: u64,
    processed_bytes: AtomicU64,
    start_time: Instant,
    last_time: std::sync::Mutex<Instant>,
    last_bytes: AtomicU64,
    speed_bps: AtomicU64,
    avg_speed_bps: AtomicU64,
    status: std::sync::Mutex<String>,
    error: std::sync::Mutex<Option<String>>,
    is_canceled: AtomicBool,
}

#[derive(Serialize)]
struct JobStatusJson {
    id: String,
    #[serde(rename = "type")]
    job_type: String,
    filename: String,
    #[serde(rename = "totalBytes")]
    total_bytes: u64,
    #[serde(rename = "processedBytes")]
    processed_bytes: u64,
    #[serde(rename = "speedBps")]
    speed_bps: u64,
    #[serde(rename = "avgSpeedBps")]
    avg_speed_bps: u64,
    status: String,
    error: Option<String>,
}

struct AppState {
    auth: AuthStore,
    shared_dir: PathBuf,
    log_file: PathBuf,
    jobs: DashMap<String, Arc<JobState>>,
}

impl AppState {
    fn log_activity(&self, username: &str, ip: &str, host: &str, action: &str, details: &str, status: &str) {
        let clean_ip = ip.rsplit(':').next().unwrap_or("127.0.0.1");
        let entry = TrafficLogEntry {
            timestamp: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
            username: if username.is_empty() { "Tamu (Guest)" } else { username },
            ip: clean_ip,
            host: if host.is_empty() { "localhost" } else { host },
            action,
            details: if details.is_empty() { "-" } else { details },
            status,
        };
        if let Ok(line) = serde_json::to_string(&entry) {
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.log_file)
            {
                let _ = writeln!(file, "{}", line);
            }
        }
    }
}

fn full_body(s: impl Into<Bytes>) -> RespBody {
    Full::new(s.into())
        .map_err(|never: Infallible| match never {})
        .boxed()
}

fn json_response(status: StatusCode, val: serde_json::Value) -> Response<RespBody> {
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, "application/json; charset=utf-8")
        .body(full_body(val.to_string()))
        .unwrap()
}

fn html_response(status: StatusCode, html: String) -> Response<RespBody> {
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, "text/html; charset=utf-8")
        .body(full_body(html))
        .unwrap()
}

fn format_size(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut idx = 0;
    while size >= 1024.0 && idx < units.len() - 1 {
        size /= 1024.0;
        idx += 1;
    }
    let formatted = format!("{:.2}", size);
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    format!("{} {}", trimmed, units[idx])
}

fn format_date(st: SystemTime) -> String {
    let dt: DateTime<Local> = st.into();
    dt.format("%d/%m/%Y %H:%M").to_string()
}

fn format_full_date(st: SystemTime) -> String {
    let dt: DateTime<Local> = st.into();
    dt.format("%A, %d %B %Y %H:%M:%S").to_string()
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Prefix(p) => out.push(p.as_os_str()),
            Component::RootDir => out.push(comp.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(c) => out.push(c),
        }
    }
    out
}

fn resolve_safe_subpath(shared_dir: &Path, sub: &str) -> Option<PathBuf> {
    let trimmed = sub.trim_start_matches('/');
    let joined = shared_dir.join(trimmed);
    let norm_base = normalize_lexical(shared_dir);
    let norm_target = normalize_lexical(&joined);
    if norm_target == norm_base || norm_target.starts_with(&norm_base) {
        Some(norm_target)
    } else {
        None
    }
}

fn sanitize_filename(name: &str) -> String {
    let base = Path::new(name.trim())
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    base.chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect()
}

fn mime_type_for_ext(ext: &str) -> Option<&'static str> {
    match ext {
        "html" => Some("text/html; charset=utf-8"),
        "css" => Some("text/css; charset=utf-8"),
        "js" => Some("application/javascript; charset=utf-8"),
        "json" => Some("application/json; charset=utf-8"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "svg" => Some("image/svg+xml"),
        "mp4" => Some("video/mp4"),
        "mkv" => Some("video/x-matroska"),
        "webm" => Some("video/webm"),
        "mp3" => Some("audio/mpeg"),
        "wav" => Some("audio/wav"),
        "ogg" => Some("audio/ogg"),
        "pdf" => Some("application/pdf"),
        "txt" | "md" | "rs" | "toml" | "sh" | "log" | "yaml" | "yml" => Some("text/plain; charset=utf-8"),
        "zip" => Some("application/zip"),
        "rar" => Some("application/x-rar-compressed"),
        "7z" => Some("application/x-7z-compressed"),
        "tar" => Some("application/x-tar"),
        "gz" => Some("application/gzip"),
        "iso" => Some("application/x-iso9660-image"),
        "img" | "qcow2" | "vmdk" => Some("application/octet-stream"),
        _ => None,
    }
}

fn parse_cookies(req: &Request<Incoming>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(val) = req.headers().get(COOKIE).and_then(|v| v.to_str().ok()) {
        for part in val.split(';') {
            let trimmed = part.trim();
            if let Some((k, v)) = trimmed.split_once('=') {
                let decoded = percent_decode_str(v.trim())
                    .decode_utf8_lossy()
                    .to_string();
                map.insert(k.trim().to_string(), decoded);
            }
        }
    }
    map
}

fn parse_query(query: Option<&str>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(q) = query {
        for pair in q.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            let dk = percent_decode_str(&k.replace('+', " "))
                .decode_utf8_lossy()
                .to_string();
            let dv = percent_decode_str(&v.replace('+', " "))
                .decode_utf8_lossy()
                .to_string();
            map.insert(dk, dv);
        }
    }
    map
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

async fn handle_upload_stream(
    mut body: Incoming,
    content_type: &str,
    target_dir: &Path,
    shared_dir: &Path,
) -> Result<usize, String> {
    let boundary = content_type
        .split(';')
        .find_map(|part| {
            let p = part.trim();
            if p.len() >= 9 && p[..9].eq_ignore_ascii_case("boundary=") {
                Some(p[9..].trim_matches('"').to_string())
            } else {
                None
            }
        })
        .ok_or_else(|| "Format upload bukan multipart/form-data valid".to_string())?;

    let boundary_bytes = format!("--{}", boundary).into_bytes();
    let mut buffer: Vec<u8> = Vec::with_capacity(CHUNK_SIZE);
    let mut state = 0u8; // 0: FIND_BOUNDARY, 1: READ_HEADERS, 2: WRITE_BODY, 3: SKIP_FIELD
    let mut cur_file: Option<tokio::io::BufWriter<tokio::fs::File>> = None;
    let mut files_saved = 0usize;

    while let Some(frame_res) = body.frame().await {
        let frame = frame_res.map_err(|e| e.to_string())?;
        if let Ok(data) = frame.into_data() {
            buffer.extend_from_slice(&data);
        }

        loop {
            match state {
                0 => {
                    if let Some(idx) = find_subslice(&buffer, &boundary_bytes) {
                        buffer.drain(..idx + boundary_bytes.len());
                        state = 1;
                    } else {
                        let keep = boundary_bytes.len() + 4;
                        if buffer.len() > keep {
                            let drop_len = buffer.len() - keep;
                            buffer.drain(..drop_len);
                        }
                        break;
                    }
                }
                1 => {
                    if let Some(header_end) = find_subslice(&buffer, b"\r\n\r\n") {
                        let header_str = String::from_utf8_lossy(&buffer[..header_end]).to_string();
                        buffer.drain(..header_end + 4);

                        let mut opened = false;
                        if let Some(pos) = header_str.to_lowercase().find("filename=\"") {
                            let rest = &header_str[pos + 10..];
                            if let Some(end_q) = rest.find('"') {
                                let raw_name = &rest[..end_q];
                                let filename = sanitize_filename(raw_name);
                                if !filename.is_empty() {
                                    let dest_path = target_dir.join(&filename);
                                    let norm_base = normalize_lexical(shared_dir);
                                    let norm_dest = normalize_lexical(&dest_path);
                                    if norm_dest.starts_with(&norm_base) {
                                        let file = tokio::fs::File::create(&dest_path)
                                            .await
                                            .map_err(|e| e.to_string())?;
                                        cur_file = Some(tokio::io::BufWriter::with_capacity(
                                            CHUNK_SIZE,
                                            file,
                                        ));
                                        opened = true;
                                    }
                                }
                            }
                        }
                        state = if opened { 2 } else { 3 };
                    } else {
                        break;
                    }
                }
                2 => {
                    if let Some(next_idx) = find_subslice(&buffer, &boundary_bytes) {
                        let mut end_slice = next_idx;
                        if end_slice >= 2
                            && buffer[end_slice - 2] == b'\r'
                            && buffer[end_slice - 1] == b'\n'
                        {
                            end_slice -= 2;
                        }
                        if let Some(mut writer) = cur_file.take() {
                            writer
                                .write_all(&buffer[..end_slice])
                                .await
                                .map_err(|e| e.to_string())?;
                            writer.flush().await.map_err(|e| e.to_string())?;
                            files_saved += 1;
                        }
                        buffer.drain(..next_idx + boundary_bytes.len());
                        state = 1;
                    } else {
                        let safe_keep = boundary_bytes.len() + 6;
                        if buffer.len() > safe_keep {
                            let write_len = buffer.len() - safe_keep;
                            if let Some(writer) = cur_file.as_mut() {
                                writer
                                    .write_all(&buffer[..write_len])
                                    .await
                                    .map_err(|e| e.to_string())?;
                            }
                            buffer.drain(..write_len);
                        }
                        break;
                    }
                }
                _ => {
                    if let Some(next_idx) = find_subslice(&buffer, &boundary_bytes) {
                        buffer.drain(..next_idx + boundary_bytes.len());
                        state = 1;
                    } else {
                        let safe_keep = boundary_bytes.len() + 6;
                        if buffer.len() > safe_keep {
                            let drop_len = buffer.len() - safe_keep;
                            buffer.drain(..drop_len);
                        }
                        break;
                    }
                }
            }
        }
    }

    if let Some(mut writer) = cur_file.take() {
        writer.flush().await.map_err(|e| e.to_string())?;
        files_saved += 1;
    }

    Ok(files_saved)
}

fn get_dir_or_file_size(path: &Path) -> u64 {
    let Ok(meta) = fs::metadata(path) else {
        return 0;
    };
    if !meta.is_dir() {
        return meta.len();
    }
    WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

fn update_job_progress(job: &JobState, bytes_chunk: u64) {
    let processed = job.processed_bytes.fetch_add(bytes_chunk, Ordering::Relaxed) + bytes_chunk;
    let now = Instant::now();
    let mut last_t = job.last_time.lock().unwrap();
    let diff = now.duration_since(*last_t).as_secs_f64();
    if diff >= 0.3 || processed >= job.total_bytes {
        let prev_bytes = job.last_bytes.swap(processed, Ordering::Relaxed);
        let bytes_diff = processed.saturating_sub(prev_bytes);
        let speed = if diff > 0.0 {
            (bytes_diff as f64 / diff) as u64
        } else {
            0
        };
        let total_time = now.duration_since(job.start_time).as_secs_f64();
        let avg_speed = if total_time > 0.0 {
            (processed as f64 / total_time) as u64
        } else {
            0
        };
        job.speed_bps.store(speed, Ordering::Relaxed);
        job.avg_speed_bps.store(avg_speed, Ordering::Relaxed);
        *last_t = now;
    }
}

fn copy_file_with_progress(src: &Path, dest: &Path, job: &JobState) -> Result<(), String> {
    let total_size = fs::metadata(src).map(|m| m.len()).unwrap_or(0);

    // Fast-path: Linux FICLONE reflink (btrfs/xfs)
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::io::AsRawFd;
        if let (Ok(s_file), Ok(d_file)) = (fs::File::open(src), fs::File::create(dest)) {
            const FICLONE: libc::c_ulong = 0x40049409;
            let ret = unsafe { libc::ioctl(d_file.as_raw_fd(), FICLONE, s_file.as_raw_fd()) };
            if ret == 0 {
                update_job_progress(job, total_size);
                return Ok(());
            }
        }
    }

    let mut reader = fs::File::open(src).map_err(|e| e.to_string())?;
    let mut writer = fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; CHUNK_SIZE];

    loop {
        if job.is_canceled.load(Ordering::Relaxed) {
            drop(writer);
            let _ = fs::remove_file(dest);
            return Err("Dibatalkan oleh pengguna".to_string());
        }
        let n = reader.read(&mut buf).map_err(|e| {
            let _ = fs::remove_file(dest);
            e.to_string()
        })?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n]).map_err(|e| {
            let _ = fs::remove_file(dest);
            e.to_string()
        })?;
        update_job_progress(job, n as u64);
    }
    writer.flush().map_err(|e| e.to_string())?;
    Ok(())
}

fn copy_recursive_with_progress(src: &Path, dest: &Path, job: &JobState) -> Result<(), String> {
    let meta = fs::metadata(src).map_err(|e| e.to_string())?;
    if meta.is_dir() {
        if !dest.exists() {
            fs::create_dir_all(dest).map_err(|e| e.to_string())?;
        }
        let entries = fs::read_dir(src).map_err(|e| e.to_string())?;
        for entry in entries {
            if job.is_canceled.load(Ordering::Relaxed) {
                return Err("Dibatalkan oleh pengguna".to_string());
            }
            let entry = entry.map_err(|e| e.to_string())?;
            let child_src = entry.path();
            let child_dest = dest.join(entry.file_name());
            copy_recursive_with_progress(&child_src, &child_dest, job)?;
        }
        Ok(())
    } else {
        copy_file_with_progress(src, dest, job)
    }
}

#[derive(Deserialize)]
struct PasteReq {
    #[serde(rename = "sourcePath")]
    source_path: Option<String>,
    #[serde(rename = "targetDir")]
    target_dir: Option<String>,
    operation: Option<String>,
}

#[derive(Deserialize)]
struct MkdirReq {
    name: Option<String>,
    path: Option<String>,
}

#[derive(Deserialize)]
struct DeleteReq {
    path: Option<String>,
}

fn get_local_ips() -> Vec<(String, String)> {
    let mut results = Vec::new();
    #[cfg(unix)]
    unsafe {
        let mut ifaddrs: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut ifaddrs) == 0 {
            let mut cur = ifaddrs;
            while !cur.is_null() {
                let addr = (*cur).ifa_addr;
                if !addr.is_null() && (*addr).sa_family as i32 == libc::AF_INET {
                    let flags = (*cur).ifa_flags as i32;
                    if (flags & libc::IFF_LOOPBACK) == 0 && (flags & libc::IFF_UP) != 0 {
                        let sin = addr as *const libc::sockaddr_in;
                        let ip_bytes = (*sin).sin_addr.s_addr.to_ne_bytes();
                        let ip_str = format!(
                            "{}.{}.{}.{}",
                            ip_bytes[0], ip_bytes[1], ip_bytes[2], ip_bytes[3]
                        );
                        let name = std::ffi::CStr::from_ptr((*cur).ifa_name)
                            .to_string_lossy()
                            .to_string();
                        results.push((name, ip_str));
                    }
                }
                cur = (*cur).ifa_next;
            }
            libc::freeifaddrs(ifaddrs);
        }
    }
    results
}

async fn handle_request(
    req: Request<Incoming>,
    remote_addr: SocketAddr,
    state: Arc<AppState>,
) -> Result<Response<RespBody>, Infallible> {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let raw_path = uri.path();
    let req_path = percent_decode_str(raw_path)
        .decode_utf8_lossy()
        .to_string();
    let query_params = parse_query(uri.query());

    let client_ip = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| remote_addr.ip().to_string());
    let client_host = req
        .headers()
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost")
        .to_string();

    let cookies = parse_cookies(&req);
    let session_token = cookies.get("session_token").cloned().unwrap_or_default();
    let session = state.auth.get_session(&session_token);

    // POST /login
    if method == Method::POST && req_path == "/login" {
        let body_bytes = match req.into_body().collect().await {
            Ok(b) => b.to_bytes(),
            Err(_) => Bytes::new(),
        };
        let body_str = String::from_utf8_lossy(&body_bytes);
        let form = parse_query(Some(&body_str));
        let attempt_user = form.get("username").cloned().unwrap_or_default();
        let attempt_pass = form.get("password").cloned().unwrap_or_default();

        match state.auth.authenticate_user(&attempt_user, &attempt_pass) {
            AuthResult::Invalid => {
                state.log_activity(
                    &attempt_user,
                    &client_ip,
                    &client_host,
                    "LOGIN",
                    "Gagal (Password/Username salah)",
                    "FAILED",
                );
                return Ok(html_response(
                    StatusCode::UNAUTHORIZED,
                    render_login_page(Some("Username atau password tidak valid."), None),
                ));
            }
            AuthResult::Blocked(msg) => {
                state.log_activity(
                    &attempt_user,
                    &client_ip,
                    &client_host,
                    "LOGIN",
                    &format!("Ditolak: {}", msg),
                    "BLOCKED",
                );
                return Ok(html_response(
                    StatusCode::FORBIDDEN,
                    render_login_page(None, Some(&msg)),
                ));
            }
            AuthResult::Success(user) => {
                let token = state.auth.create_session(&user.username);
                state.log_activity(
                    &user.username,
                    &client_ip,
                    &client_host,
                    "LOGIN",
                    "Berhasil masuk ke sistem",
                    "SUCCESS",
                );
                return Ok(Response::builder()
                    .status(StatusCode::FOUND)
                    .header(
                        SET_COOKIE,
                        format!("session_token={}; HttpOnly; Path=/; SameSite=Lax", token),
                    )
                    .header(LOCATION, "/")
                    .body(full_body(""))
                    .unwrap());
            }
        }
    }

    // GET /login
    if method == Method::GET && req_path == "/login" {
        if session.is_some() {
            return Ok(Response::builder()
                .status(StatusCode::FOUND)
                .header(LOCATION, "/")
                .body(full_body(""))
                .unwrap());
        }
        return Ok(html_response(StatusCode::OK, render_login_page(None, None)));
    }

    // /logout
    if req_path == "/logout" {
        if let Some(ref s) = session {
            state.log_activity(
                &s.username,
                &client_ip,
                &client_host,
                "LOGOUT",
                "Pengguna keluar dari sistem",
                "SUCCESS",
            );
        }
        state.auth.destroy_session(&session_token);
        return Ok(Response::builder()
            .status(StatusCode::FOUND)
            .header(SET_COOKIE, "session_token=; HttpOnly; Path=/; Max-Age=0")
            .header(LOCATION, "/login")
            .body(full_body(""))
            .unwrap());
    }

    // Wajib login
    let Some(sess) = session else {
        if method == Method::POST {
            return Ok(json_response(
                StatusCode::UNAUTHORIZED,
                serde_json::json!({ "success": false, "error": "Silakan login terlebih dahulu" }),
            ));
        }
        return Ok(Response::builder()
            .status(StatusCode::FOUND)
            .header(LOCATION, "/login")
            .body(full_body(""))
            .unwrap());
    };

    let Some(db_user) = state.auth.get_user_by_username(&sess.username) else {
        state.auth.destroy_session(&session_token);
        return Ok(Response::builder()
            .status(StatusCode::FOUND)
            .header(SET_COOKIE, "session_token=; HttpOnly; Path=/; Max-Age=0")
            .header(LOCATION, "/login")
            .body(full_body(""))
            .unwrap());
    };
    if db_user.role == "blocked" {
        state.auth.destroy_session(&session_token);
        return Ok(Response::builder()
            .status(StatusCode::FOUND)
            .header(SET_COOKIE, "session_token=; HttpOnly; Path=/; Max-Age=0")
            .header(LOCATION, "/login")
            .body(full_body(""))
            .unwrap());
    }

    let user_info = UserInfo {
        username: db_user.username,
        role: db_user.role,
        allowed_dirs: db_user.allowed_dirs,
    };

    let clean_sub_path = req_path.trim_start_matches('/').to_string();
    let Some(absolute_path) = resolve_safe_subpath(&state.shared_dir, &clean_sub_path) else {
        return Ok(Response::builder()
            .status(StatusCode::FORBIDDEN)
            .header(CONTENT_TYPE, "text/plain; charset=utf-8")
            .body(full_body("403 Forbidden"))
            .unwrap());
    };

    // GET /?action=log_info
    if method == Method::GET && query_params.get("action").map(|s| s.as_str()) == Some("log_info") {
        let item_path = query_params.get("item").map(|s| s.as_str()).unwrap_or("-");
        state.log_activity(
            &user_info.username,
            &client_ip,
            &client_host,
            "VIEW_INFO",
            &format!(
                "Melihat rincian properti (Alt+Enter): /{}",
                item_path.trim_start_matches('/')
            ),
            "SUCCESS",
        );
        return Ok(json_response(
            StatusCode::OK,
            serde_json::json!({ "success": true }),
        ));
    }

    // GET /?action=job_status
    if method == Method::GET && query_params.get("action").map(|s| s.as_str()) == Some("job_status") {
        let j_id = query_params.get("id").cloned().unwrap_or_default();
        let Some(j) = state.jobs.get(&j_id) else {
            return Ok(json_response(
                StatusCode::NOT_FOUND,
                serde_json::json!({ "error": "Job not found" }),
            ));
        };
        let payload = JobStatusJson {
            id: j.id.clone(),
            job_type: j.job_type.clone(),
            filename: j.filename.clone(),
            total_bytes: j.total_bytes,
            processed_bytes: j.processed_bytes.load(Ordering::Relaxed),
            speed_bps: j.speed_bps.load(Ordering::Relaxed),
            avg_speed_bps: j.avg_speed_bps.load(Ordering::Relaxed),
            status: j.status.lock().unwrap().clone(),
            error: j.error.lock().unwrap().clone(),
        };
        return Ok(json_response(
            StatusCode::OK,
            serde_json::to_value(payload).unwrap(),
        ));
    }

    // POST Actions
    if method == Method::POST {
        let action = query_params.get("action").cloned().unwrap_or_default();

        if action == "cancel_job" {
            let j_id = query_params.get("id").cloned().unwrap_or_default();
            if let Some(j) = state.jobs.get(&j_id) {
                j.is_canceled.store(true, Ordering::Relaxed);
                *j.status.lock().unwrap() = "canceled".to_string();
            }
            return Ok(json_response(
                StatusCode::OK,
                serde_json::json!({ "success": true }),
            ));
        }

        if action == "upload" {
            let folder_param = query_params.get("folder").cloned().unwrap_or_default();
            let folder_sub = folder_param.trim_start_matches('/');
            let Some(target_dir) = resolve_safe_subpath(&state.shared_dir, folder_sub) else {
                state.log_activity(
                    &user_info.username,
                    &client_ip,
                    &client_host,
                    "UPLOAD",
                    &format!("Ditolak (Path tidak aman): {}", folder_param),
                    "BLOCKED",
                );
                return Ok(json_response(
                    StatusCode::FORBIDDEN,
                    serde_json::json!({ "success": false, "error": "Path tidak aman" }),
                ));
            };
            let target_sub = target_dir
                .strip_prefix(normalize_lexical(&state.shared_dir))
                .unwrap_or(Path::new(""))
                .to_string_lossy()
                .replace('\\', "/");

            if !check_user_permission(&user_info, &target_sub, "write") {
                state.log_activity(
                    &user_info.username,
                    &client_ip,
                    &client_host,
                    "UPLOAD",
                    &format!("Ditolak (Izin tulis tidak ada): /{}", target_sub),
                    "BLOCKED",
                );
                return Ok(json_response(
                    StatusCode::FORBIDDEN,
                    serde_json::json!({ "success": false, "error": "Tidak ada izin upload di direktori ini" }),
                ));
            }

            let content_type = req
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();

            match handle_upload_stream(req.into_body(), &content_type, &target_dir, &state.shared_dir).await {
                Ok(count) => {
                    let disp = if target_sub.is_empty() { "root" } else { &target_sub };
                    state.log_activity(
                        &user_info.username,
                        &client_ip,
                        &client_host,
                        "UPLOAD",
                        &format!("Berhasil mengunggah {} file ke /{}", count, disp),
                        "SUCCESS",
                    );
                    return Ok(json_response(
                        StatusCode::OK,
                        serde_json::json!({ "success": true, "count": count }),
                    ));
                }
                Err(err) => {
                    state.log_activity(
                        &user_info.username,
                        &client_ip,
                        &client_host,
                        "UPLOAD",
                        &format!("Gagal mengunggah ke /{}: {}", target_sub, err),
                        "FAILED",
                    );
                    return Ok(json_response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        serde_json::json!({ "success": false, "error": err }),
                    ));
                }
            }
        }

        let body_bytes = match req.into_body().collect().await {
            Ok(b) => b.to_bytes(),
            Err(e) => {
                return Ok(json_response(
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({ "success": false, "error": e.to_string() }),
                ));
            }
        };

        if action == "paste" {
            let data: PasteReq = match serde_json::from_slice(&body_bytes) {
                Ok(d) => d,
                Err(e) => {
                    return Ok(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "success": false, "error": e.to_string() }),
                    ));
                }
            };
            let source_sub = data
                .source_path
                .unwrap_or_default()
                .trim_start_matches('/')
                .to_string();
            let target_folder_sub = data
                .target_dir
                .unwrap_or_default()
                .trim_start_matches('/')
                .to_string();
            let operation = if data.operation.as_deref() == Some("move") {
                "move"
            } else {
                "copy"
            };
            let op_name = if operation == "move" {
                "PINDAHKAN (Cut)"
            } else {
                "SALIN (Copy)"
            };

            let (Some(source_abs), Some(target_dir_abs)) = (
                resolve_safe_subpath(&state.shared_dir, &source_sub),
                resolve_safe_subpath(&state.shared_dir, &target_folder_sub),
            ) else {
                state.log_activity(
                    &user_info.username,
                    &client_ip,
                    &client_host,
                    op_name,
                    &format!("Ditolak (Path tidak aman): {} -> {}", source_sub, target_folder_sub),
                    "BLOCKED",
                );
                return Ok(json_response(
                    StatusCode::FORBIDDEN,
                    serde_json::json!({ "success": false, "error": "Path tidak aman" }),
                ));
            };

            if !check_user_permission(&user_info, &source_sub, "read") {
                state.log_activity(
                    &user_info.username,
                    &client_ip,
                    &client_host,
                    op_name,
                    &format!("Ditolak (Tidak ada izin baca sumber): /{}", source_sub),
                    "BLOCKED",
                );
                return Ok(json_response(
                    StatusCode::FORBIDDEN,
                    serde_json::json!({ "success": false, "error": "Tidak ada izin membaca item sumber" }),
                ));
            }
            if !check_user_permission(&user_info, &target_folder_sub, "write") {
                state.log_activity(
                    &user_info.username,
                    &client_ip,
                    &client_host,
                    op_name,
                    &format!("Ditolak (Tidak ada izin tulis tujuan): /{}", target_folder_sub),
                    "BLOCKED",
                );
                return Ok(json_response(
                    StatusCode::FORBIDDEN,
                    serde_json::json!({ "success": false, "error": "Tidak ada izin menulis di folder tujuan" }),
                ));
            }
            if operation == "move" {
                let norm_base = normalize_lexical(&state.shared_dir);
                let src_parent_sub = source_abs
                    .parent()
                    .and_then(|p| p.strip_prefix(&norm_base).ok())
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                if !check_user_permission(&user_info, &src_parent_sub, "write") {
                    state.log_activity(
                        &user_info.username,
                        &client_ip,
                        &client_host,
                        op_name,
                        &format!("Ditolak (Tidak ada izin hapus/pindah dari folder asal): /{}", src_parent_sub),
                        "BLOCKED",
                    );
                    return Ok(json_response(
                        StatusCode::FORBIDDEN,
                        serde_json::json!({ "success": false, "error": "Tidak ada izin memindahkan item dari folder asal" }),
                    ));
                }
            }

            if !source_abs.exists() {
                return Ok(json_response(
                    StatusCode::NOT_FOUND,
                    serde_json::json!({ "success": false, "error": "Item sumber tidak ditemukan" }),
                ));
            }

            let base_name = source_abs
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "item".to_string());
            let mut dest_abs = target_dir_abs.join(&base_name);

            if dest_abs == source_abs {
                if operation == "move" {
                    return Ok(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "success": false, "error": "Tujuan sama dengan sumber" }),
                    ));
                }
                let stem = Path::new(&base_name)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| base_name.clone());
                let ext = Path::new(&base_name)
                    .extension()
                    .map(|s| format!(".{}", s.to_string_lossy()))
                    .unwrap_or_default();
                dest_abs = target_dir_abs.join(format!("{} - Salinan{}", stem, ext));
            }

            let norm_base = normalize_lexical(&state.shared_dir);
            let dest_rel_disp = dest_abs
                .strip_prefix(&norm_base)
                .unwrap_or(&dest_abs)
                .to_string_lossy()
                .replace('\\', "/");

            // Fast-path atomic rename for move
            if operation == "move" && fs::rename(&source_abs, &dest_abs).is_ok() {
                state.log_activity(
                    &user_info.username,
                    &client_ip,
                    &client_host,
                    "PINDAHKAN (Move)",
                    &format!("Berhasil memindahkan /{} ke /{}", source_sub, dest_rel_disp),
                    "SUCCESS",
                );
                return Ok(json_response(
                    StatusCode::OK,
                    serde_json::json!({ "success": true }),
                ));
            }

            let total_size = get_dir_or_file_size(&source_abs).max(1);
            let job_id = format!(
                "job_{}_{:06x}",
                AuthStore::now_ms(),
                rand::random::<u32>() & 0xffffff
            );
            let job = Arc::new(JobState {
                id: job_id.clone(),
                job_type: operation.to_string(),
                filename: base_name.clone(),
                total_bytes: total_size,
                processed_bytes: AtomicU64::new(0),
                start_time: Instant::now(),
                last_time: std::sync::Mutex::new(Instant::now()),
                last_bytes: AtomicU64::new(0),
                speed_bps: AtomicU64::new(0),
                avg_speed_bps: AtomicU64::new(0),
                status: std::sync::Mutex::new("running".to_string()),
                error: std::sync::Mutex::new(None),
                is_canceled: AtomicBool::new(false),
            });
            state.jobs.insert(job_id.clone(), job.clone());

            state.log_activity(
                &user_info.username,
                &client_ip,
                &client_host,
                op_name,
                &format!(
                    "Memulai proses: /{} -> /{} ({})",
                    source_sub,
                    dest_rel_disp,
                    format_size(total_size)
                ),
                "SUCCESS",
            );

            let state_bg = state.clone();
            let uname_bg = user_info.username.clone();
            let ip_bg = client_ip.clone();
            let host_bg = client_host.clone();
            let op_bg = operation.to_string();

            tokio::task::spawn_blocking(move || {
                let res = copy_recursive_with_progress(&source_abs, &dest_abs, &job);
                match res {
                    Ok(()) => {
                        if op_bg == "move" && !job.is_canceled.load(Ordering::Relaxed) {
                            if source_abs.is_dir() {
                                let _ = fs::remove_dir_all(&source_abs);
                            } else {
                                let _ = fs::remove_file(&source_abs);
                            }
                        }
                        job.processed_bytes.store(job.total_bytes, Ordering::Relaxed);
                        *job.status.lock().unwrap() = "completed".to_string();
                        state_bg.log_activity(
                            &uname_bg,
                            &ip_bg,
                            &host_bg,
                            op_name,
                            &format!(
                                "Selesai: /{} -> /{} ({})",
                                source_sub,
                                dest_rel_disp,
                                format_size(total_size)
                            ),
                            "SUCCESS",
                        );
                    }
                    Err(e) => {
                        if job.is_canceled.load(Ordering::Relaxed) {
                            *job.status.lock().unwrap() = "canceled".to_string();
                            state_bg.log_activity(
                                &uname_bg,
                                &ip_bg,
                                &host_bg,
                                op_name,
                                &format!("Dibatalkan oleh user: {}", base_name),
                                "CANCELED",
                            );
                        } else {
                            *job.status.lock().unwrap() = "error".to_string();
                            *job.error.lock().unwrap() = Some(e.clone());
                            state_bg.log_activity(
                                &uname_bg,
                                &ip_bg,
                                &host_bg,
                                op_name,
                                &format!("Gagal proses {}: {}", base_name, e),
                                "FAILED",
                            );
                        }
                    }
                }
            });

            return Ok(json_response(
                StatusCode::OK,
                serde_json::json!({ "success": true, "jobId": job_id }),
            ));
        }

        if action == "mkdir" {
            let data: MkdirReq = match serde_json::from_slice(&body_bytes) {
                Ok(d) => d,
                Err(e) => {
                    return Ok(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "success": false, "error": e.to_string() }),
                    ));
                }
            };
            let folder_name = sanitize_filename(&data.name.unwrap_or_default());
            let parent_sub = data
                .path
                .unwrap_or_default()
                .trim_start_matches('/')
                .to_string();
            if folder_name.is_empty() {
                return Ok(json_response(
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({ "success": false, "error": "Nama folder kosong" }),
                ));
            }
            if !check_user_permission(&user_info, &parent_sub, "write") {
                state.log_activity(
                    &user_info.username,
                    &client_ip,
                    &client_host,
                    "BUAT_FOLDER",
                    &format!("Ditolak (Izin tulis tidak ada): /{}/{}", parent_sub, folder_name),
                    "BLOCKED",
                );
                return Ok(json_response(
                    StatusCode::FORBIDDEN,
                    serde_json::json!({ "success": false, "error": "Tidak ada izin membuat folder di sini" }),
                ));
            }
            let rel_target = if parent_sub.is_empty() {
                folder_name.clone()
            } else {
                format!("{}/{}", parent_sub, folder_name)
            };
            let Some(target_path) = resolve_safe_subpath(&state.shared_dir, &rel_target) else {
                return Ok(json_response(
                    StatusCode::FORBIDDEN,
                    serde_json::json!({ "success": false, "error": "Path tidak diizinkan" }),
                ));
            };
            if target_path.exists() {
                return Ok(json_response(
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({ "success": false, "error": "Folder sudah ada" }),
                ));
            }
            if let Err(e) = fs::create_dir_all(&target_path) {
                return Ok(json_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    serde_json::json!({ "success": false, "error": e.to_string() }),
                ));
            }
            state.log_activity(
                &user_info.username,
                &client_ip,
                &client_host,
                "BUAT_FOLDER",
                &format!("Membuat folder baru: /{}", rel_target),
                "SUCCESS",
            );
            return Ok(json_response(
                StatusCode::OK,
                serde_json::json!({ "success": true }),
            ));
        }

        if action == "delete" {
            let data: DeleteReq = match serde_json::from_slice(&body_bytes) {
                Ok(d) => d,
                Err(e) => {
                    return Ok(json_response(
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({ "success": false, "error": e.to_string() }),
                    ));
                }
            };
            let item_sub = data
                .path
                .unwrap_or_default()
                .trim_start_matches('/')
                .to_string();
            let norm_base = normalize_lexical(&state.shared_dir);
            let Some(target_path) = resolve_safe_subpath(&state.shared_dir, &item_sub) else {
                return Ok(json_response(
                    StatusCode::FORBIDDEN,
                    serde_json::json!({ "success": false, "error": "Operasi ditolak" }),
                ));
            };
            if target_path == norm_base {
                return Ok(json_response(
                    StatusCode::FORBIDDEN,
                    serde_json::json!({ "success": false, "error": "Operasi ditolak" }),
                ));
            }
            let parent_sub = target_path
                .parent()
                .and_then(|p| p.strip_prefix(&norm_base).ok())
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default();
            if !check_user_permission(&user_info, &parent_sub, "write") {
                state.log_activity(
                    &user_info.username,
                    &client_ip,
                    &client_host,
                    "HAPUS",
                    &format!("Ditolak (Tidak ada izin hapus di folder ini): /{}", item_sub),
                    "BLOCKED",
                );
                return Ok(json_response(
                    StatusCode::FORBIDDEN,
                    serde_json::json!({ "success": false, "error": "Tidak ada izin menghapus di direktori ini" }),
                ));
            }
            let Ok(meta) = fs::metadata(&target_path) else {
                return Ok(json_response(
                    StatusCode::NOT_FOUND,
                    serde_json::json!({ "success": false, "error": "Tidak ditemukan" }),
                ));
            };
            let is_dir = meta.is_dir();
            let del_res = if is_dir {
                fs::remove_dir_all(&target_path)
            } else {
                fs::remove_file(&target_path)
            };
            if let Err(e) = del_res {
                return Ok(json_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    serde_json::json!({ "success": false, "error": e.to_string() }),
                ));
            }
            state.log_activity(
                &user_info.username,
                &client_ip,
                &client_host,
                "HAPUS",
                &format!("Menghapus {}: /{}", if is_dir { "folder" } else { "file" }, item_sub),
                "SUCCESS",
            );
            return Ok(json_response(
                StatusCode::OK,
                serde_json::json!({ "success": true }),
            ));
        }

        return Ok(json_response(
            StatusCode::BAD_REQUEST,
            serde_json::json!({ "success": false, "error": "Aksi tidak dikenal" }),
        ));
    }

    // GET: File or Directory
    let Ok(meta) = fs::metadata(&absolute_path) else {
        return Ok(html_response(
            StatusCode::NOT_FOUND,
            r#"<div style="font-family:sans-serif;text-align:center;padding:60px"><h2>404 — Tidak Ditemukan</h2><a href="/" style="color:#2563EB;text-decoration:none">&larr; Kembali ke Beranda</a></div>"#.to_string(),
        ));
    };

    if meta.is_file() {
        if !check_user_permission(&user_info, &clean_sub_path, "read") {
            state.log_activity(
                &user_info.username,
                &client_ip,
                &client_host,
                "AKSES_FILE",
                &format!("Ditolak (Tidak ada izin): /{}", clean_sub_path),
                "BLOCKED",
            );
            return Ok(html_response(
                StatusCode::FORBIDDEN,
                render_403_page(&user_info.username, &req_path),
            ));
        }

        let ext = absolute_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        let known_mime = mime_type_for_ext(&ext);
        let content_type = known_mime.unwrap_or("application/octet-stream");
        let force_download = query_params.get("download").map(|s| s.as_str()) == Some("1");
        let filename = absolute_path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "download".to_string());
        let file_size = meta.len();

        if force_download || known_mime.is_none() {
            state.log_activity(
                &user_info.username,
                &client_ip,
                &client_host,
                "UNDUH",
                &format!("Mengunduh file: /{} ({})", clean_sub_path, format_size(file_size)),
                "SUCCESS",
            );
        } else {
            state.log_activity(
                &user_info.username,
                &client_ip,
                &client_host,
                "BUKA_FILE",
                &format!("Membuka file: /{} ({})", clean_sub_path, format_size(file_size)),
                "SUCCESS",
            );
        }

        let last_mod = meta
            .modified()
            .map(format_http_date)
            .unwrap_or_else(|_| "Thu, 01 Jan 1970 00:00:00 GMT".to_string());

        let range_hdr = req
            .headers()
            .get(RANGE)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        let (status, start, end) = if let Some(range_str) = range_hdr {
            let trimmed = range_str.trim_start_matches("bytes=");
            let (s_str, e_str) = trimmed.split_once('-').unwrap_or(("0", ""));
            let start: u64 = s_str.parse().unwrap_or(0);
            let end: u64 = if e_str.is_empty() {
                file_size.saturating_sub(1)
            } else {
                e_str.parse().unwrap_or(file_size.saturating_sub(1))
            };
            if file_size == 0 || start >= file_size || end >= file_size || start > end {
                return Ok(Response::builder()
                    .status(StatusCode::RANGE_NOT_SATISFIABLE)
                    .header(CONTENT_RANGE, format!("bytes */{}", file_size))
                    .body(full_body(""))
                    .unwrap());
            }
            (StatusCode::PARTIAL_CONTENT, start, end)
        } else {
            (StatusCode::OK, 0, file_size.saturating_sub(1))
        };

        let length = if file_size == 0 { 0 } else { end - start + 1 };

        let mut builder = Response::builder()
            .status(status)
            .header(CONTENT_TYPE, content_type)
            .header(CONTENT_LENGTH, length.to_string())
            .header(LAST_MODIFIED, last_mod)
            .header(ACCEPT_RANGES, "bytes");

        if status == StatusCode::PARTIAL_CONTENT {
            builder = builder.header(CONTENT_RANGE, format!("bytes {}-{}/{}", start, end, file_size));
        }
        if force_download || known_mime.is_none() {
            let encoded_fn = utf8_percent_encode(&filename, NON_ALPHANUMERIC).to_string();
            builder = builder.header(
                CONTENT_DISPOSITION,
                format!("attachment; filename=\"{}\"", encoded_fn),
            );
        }

        if length == 0 {
            return Ok(builder.body(full_body("")).unwrap());
        }

        let (tx, mut rx) = mpsc::channel::<Result<Frame<Bytes>, std::io::Error>>(4);
        let file_path = absolute_path.clone();
        tokio::spawn(async move {
            let Ok(mut file) = tokio::fs::File::open(&file_path).await else {
                return;
            };
            if start > 0 && file.seek(SeekFrom::Start(start)).await.is_err() {
                return;
            }
            let mut remaining = length;
            let mut buf = vec![0u8; CHUNK_SIZE.min(length as usize)];
            while remaining > 0 {
                let to_read = (remaining as usize).min(buf.len());
                match file.read(&mut buf[..to_read]).await {
                    Ok(0) => break,
                    Ok(n) => {
                        remaining -= n as u64;
                        let chunk = Bytes::copy_from_slice(&buf[..n]);
                        if tx.send(Ok(Frame::data(chunk))).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Err(e)).await;
                        break;
                    }
                }
            }
        });

        let stream = futures_util_stream(rx);
        return Ok(builder.body(stream.boxed()).unwrap());
    }

    if meta.is_dir() {
        if req_path != "/" && !req_path.ends_with('/') {
            return Ok(Response::builder()
                .status(StatusCode::MOVED_PERMANENTLY)
                .header(LOCATION, format!("{}/", raw_path))
                .body(full_body(""))
                .unwrap());
        }

        if !check_user_permission(&user_info, &clean_sub_path, "read") {
            let disp = if clean_sub_path.is_empty() { "root" } else { &clean_sub_path };
            state.log_activity(
                &user_info.username,
                &client_ip,
                &client_host,
                "BUKA_FOLDER",
                &format!("Ditolak (Tidak ada izin): /{}", disp),
                "BLOCKED",
            );
            return Ok(html_response(
                StatusCode::FORBIDDEN,
                render_403_page(&user_info.username, &req_path),
            ));
        }

        let disp = if clean_sub_path.is_empty() { "root" } else { &clean_sub_path };
        state.log_activity(
            &user_info.username,
            &client_ip,
            &client_host,
            "BUKA_FOLDER",
            &format!("Membuka direktori: /{}", disp),
            "SUCCESS",
        );

        let can_write = check_user_permission(&user_info, &clean_sub_path, "write");
        let Ok(read_dir) = fs::read_dir(&absolute_path) else {
            return Ok(Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .header(CONTENT_TYPE, "text/plain; charset=utf-8")
                .body(full_body("Gagal membaca direktori"))
                .unwrap());
        };

        let mut folders = Vec::new();
        let mut files = Vec::new();

        for entry in read_dir.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let item_sub = if clean_sub_path.is_empty() {
                name.clone()
            } else {
                format!("{}/{}", clean_sub_path, name)
            };
            if !check_user_permission(&user_info, &item_sub, "read") {
                continue;
            }
            let Ok(item_meta) = fs::metadata(entry.path()) else {
                continue;
            };
            let is_dir = item_meta.is_dir();
            let mtime_sys = item_meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            let encoded_name = utf8_percent_encode(&name, NON_ALPHANUMERIC).to_string();
            let item = ExplorerItem {
                name,
                encoded_name,
                size_formatted: if is_dir {
                    "--".to_string()
                } else {
                    format_size(item_meta.len())
                },
                raw_size_bytes: if is_dir { 0 } else { item_meta.len() },
                mtime: format_date(mtime_sys),
                full_mtime: format_full_date(mtime_sys),
                is_directory: is_dir,
            };
            if is_dir {
                folders.push(item);
            } else {
                files.push(item);
            }
        }

        folders.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

        let path_parts: Vec<&str> = clean_sub_path.split('/').filter(|s| !s.is_empty()).collect();
        let mut breadcrumb_html = String::from(r#"<a href="/" class="crumb cursor-pointer">root</a>"#);
        let mut acc = String::new();
        for part in &path_parts {
            let enc = utf8_percent_encode(part, NON_ALPHANUMERIC).to_string();
            acc.push('/');
            acc.push_str(&enc);
            breadcrumb_html.push_str(&format!(
                r#" <span class="crumb-sep">/</span> <a href="{}/" class="crumb cursor-pointer">{}</a>"#,
                acc,
                escape_html(part)
            ));
        }

        let parent_path = if !path_parts.is_empty() {
            let parent_parts: Vec<String> = path_parts[..path_parts.len() - 1]
                .iter()
                .map(|p| utf8_percent_encode(p, NON_ALPHANUMERIC).to_string())
                .collect();
            if parent_parts.is_empty() {
                Some("/".to_string())
            } else {
                Some(format!("/{}/", parent_parts.join("/")))
            }
        } else {
            None
        };

        let mut all_items = folders;
        all_items.extend(files);

        let os_info = format!(
            "{} ({} {})",
            std::env::consts::OS,
            std::env::consts::FAMILY,
            std::env::consts::ARCH
        );

        let html = generate_explorer_html(
            &req_path,
            &breadcrumb_html,
            parent_path.as_deref(),
            &all_items,
            &os_info,
            &user_info.username,
            &user_info.role,
            can_write,
        );
        return Ok(html_response(StatusCode::OK, html));
    }

    Ok(html_response(
        StatusCode::NOT_FOUND,
        "404 Not Found".to_string(),
    ))
}

fn format_http_date(st: SystemTime) -> String {
    let dt: DateTime<Utc> = st.into();
    dt.format("%a, %d %b %Y %H:%M:%S GMT").to_string()
}

struct ChannelStream {
    rx: mpsc::Receiver<Result<Frame<Bytes>, std::io::Error>>,
}

impl hyper::body::Body for ChannelStream {
    type Data = Bytes;
    type Error = std::io::Error;

    fn poll_frame(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        self.rx.poll_recv(cx)
    }
}

fn futures_util_stream(rx: mpsc::Receiver<Result<Frame<Bytes>, std::io::Error>>) -> ChannelStream {
    ChannelStream { rx }
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000);

    let app_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let shared_dir = resolve_shared_dir(&app_dir);
    if !shared_dir.exists() {
        let _ = fs::create_dir_all(&shared_dir);
    }

    let users_file = app_dir.join("users.json");
    let log_file = app_dir.join("traffic.log");

    let auth = AuthStore::new(users_file);
    auth.ensure_default_admin();

    let state = Arc::new(AppState {
        auth,
        shared_dir: shared_dir.clone(),
        log_file,
        jobs: DashMap::new(),
    });

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr)
        .await
        .unwrap_or_else(|e| panic!("Gagal bind port {}: {}", port, e));

    let users = state.auth.load_users();
    println!("════════════════════════════════════════════════════════");
    println!("  LAN Web File Explorer — Server Aktif (Rust Engine)");
    println!("════════════════════════════════════════════════════════");
    println!("  Folder    : {}", shared_dir.display());
    println!("  Akun      : {} akun terdaftar — login wajib", users.len());
    println!("  Kelola    : ./target/release/manage-account");
    println!("────────────────────────────────────────────────────────");
    println!("  Lokal     : http://localhost:{}", port);
    let ips = get_local_ips();
    if ips.is_empty() {
        println!("  Jaringan  : http://<IP-Server>:{}", port);
    } else {
        for (name, ip) in ips {
            println!("  Jaringan  : http://{}:{}  ({})", ip, port, name);
        }
    }
    println!("════════════════════════════════════════════════════════");

    loop {
        let Ok((stream, remote_addr)) = listener.accept().await else {
            continue;
        };
        let _ = stream.set_nodelay(true);
        let io = TokioIo::new(stream);
        let state_conn = state.clone();

        tokio::spawn(async move {
            let service = service_fn(move |req| handle_request(req, remote_addr, state_conn.clone()));
            let _ = http1::Builder::new()
                .keep_alive(true)
                .serve_connection(io, service)
                .await;
        });
    }
}

#[path = "../auth.rs"]
mod auth;

use auth::{resolve_shared_dir, AuthStore};
use chrono::{DateTime, Local};
use serde::Deserialize;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Deserialize)]
struct LogEntry {
    timestamp: Option<String>,
    username: Option<String>,
    ip: Option<String>,
    action: Option<String>,
    details: Option<String>,
    status: Option<String>,
}

fn role_label(role: &str) -> &'static str {
    match role {
        "admin" => "Admin Penuh",
        "read_only" => "Lihat Semua (Hanya Baca)",
        "dir_read_only" => "Lihat Direktori Tertentu",
        "dir_read_write" => "Edit Direktori Tertentu",
        "read_all_write_dir" => "Lihat Semua + Edit Direktori Tertentu",
        "blocked" => "Diblokir",
        _ => "Unknown",
    }
}

fn ask(prompt: &str) -> String {
    print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() {
        input.trim().to_string()
    } else {
        String::new()
    }
}

fn pause() {
    let _ = ask("\n\x1b[90mTekan Enter untuk melanjutkan...\x1b[0m");
}

fn render_header() {
    print!("\x1b[2J\x1b[H");
    println!("\x1b[1m\x1b[36m╔══════════════════════════════════════════════════════════════╗\x1b[0m");
    println!("\x1b[1m\x1b[36m║      LAN FILE EXPLORER (RUST) — MANAJEMEN AKUN TERMINAL      ║\x1b[0m");
    println!("\x1b[1m\x1b[36m╚══════════════════════════════════════════════════════════════╝\x1b[0m\n");
}

fn prompt_allowed_dirs(shared_dir: &PathBuf) -> Vec<String> {
    render_header();
    println!("\x1b[1m\x1b[33mATUR DIREKTORI YANG DIIZINKAN\x1b[0m");
    println!(
        "\x1b[90mMasukkan path relatif dari root ({}), contoh: dokumen atau foto/album\x1b[0m",
        shared_dir.display()
    );
    if let Ok(entries) = fs::read_dir(shared_dir) {
        let dirs: Vec<String> = entries
            .flatten()
            .filter(|e| e.metadata().map(|m| m.is_dir()).unwrap_or(false))
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        if !dirs.is_empty() {
            println!(
                "\x1b[90mFolder di root saat ini: \x1b[36m{}\x1b[0m",
                dirs.join(", ")
            );
        }
    }
    println!("\x1b[90mPisahkan beberapa direktori dengan koma. Biarkan kosong untuk root.\x1b[0m\n");
    let input = ask("Direktori yang diizinkan: ");
    if input.is_empty() {
        return Vec::new();
    }
    input
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn select_role(username: &str) -> Option<&'static str> {
    let roles = [
        ("admin", "Admin Penuh", "Bisa baca & tulis semua direktori"),
        (
            "read_only",
            "Lihat Semua (Hanya Baca)",
            "Bisa melihat & download semua direktori",
        ),
        (
            "dir_read_only",
            "Lihat Direktori Tertentu (Hanya Baca)",
            "Hanya bisa melihat & download di folder tertentu",
        ),
        (
            "dir_read_write",
            "Edit Direktori Tertentu (Baca & Tulis)",
            "Hanya bisa membaca & menulis di folder tertentu",
        ),
        (
            "read_all_write_dir",
            "Lihat Semua, Edit Direktori Tertentu",
            "Bisa melihat semua, hanya bisa upload/hapus di folder tertentu",
        ),
        (
            "blocked",
            "Blokir Akun",
            "Akun dinonaktifkan, tidak bisa login sama sekali",
        ),
    ];
    render_header();
    println!("\x1b[1m\x1b[33mPilih Hak Akses untuk \"{}\":\x1b[0m\n", username);
    for (i, (_, label, desc)) in roles.iter().enumerate() {
        println!("  {}. {}", i + 1, label);
        println!("\x1b[90m     {}\x1b[0m", desc);
    }
    let choice = ask("\nPilih nomor [1-6]: ");
    let idx: usize = choice.parse().ok()?;
    roles.get(idx.wrapping_sub(1)).map(|r| r.0)
}

fn handle_list_users(store: &AuthStore) {
    render_header();
    println!("\x1b[1m\x1b[34m─── DAFTAR AKUN TERDAFTAR ───\x1b[0m\n");
    let users = store.load_users();
    if users.is_empty() {
        println!("\x1b[33mBelum ada akun yang terdaftar.\x1b[0m");
    } else {
        let line = "─".repeat(72);
        println!("{}", line);
        println!(
            "{:<4} {:<20} {:<30} {}",
            "No", "Username", "Role Akses", "Dibuat"
        );
        println!("{}", line);
        for (i, u) in users.iter().enumerate() {
            let rname = role_label(&u.role);
            let created = u.created_at.as_deref().unwrap_or("-");
            let status_color = match u.role.as_str() {
                "blocked" => "\x1b[31m",
                "admin" => "\x1b[33m",
                _ => "\x1b[32m",
            };
            println!(
                "\x1b[1m{:<4}\x1b[0m{:<20}{}{:<30}\x1b[0m{}",
                i + 1,
                u.username,
                status_color,
                rname,
                created
            );
            if !u.allowed_dirs.is_empty() {
                println!(
                    "       \x1b[90m└─ Direktori: {}\x1b[0m",
                    u.allowed_dirs.join(", ")
                );
            }
        }
        println!("{}", line);
        println!("\nTotal: {} akun\n", users.len());
    }
    pause();
}

fn handle_add_user(store: &AuthStore, shared_dir: &PathBuf) {
    render_header();
    println!("\x1b[1m\x1b[32m─── TAMBAH AKUN BARU ───\x1b[0m\n");
    let username = ask("Username baru: ");
    if username.is_empty() {
        println!("\x1b[31m✖ Username tidak boleh kosong.\x1b[0m");
        pause();
        return;
    }
    let password = ask("Password (min. 4 karakter): ");
    if password.len() < 4 {
        println!("\x1b[31m✖ Password minimal 4 karakter.\x1b[0m");
        pause();
        return;
    }
    let confirm = ask("Ulangi password: ");
    if password != confirm {
        println!("\x1b[31m✖ Password konfirmasi tidak cocok.\x1b[0m");
        pause();
        return;
    }
    let Some(role) = select_role(&username) else {
        println!("\x1b[31m✖ Pilihan role tidak valid.\x1b[0m");
        pause();
        return;
    };
    let allowed_dirs =
        if matches!(role, "dir_read_only" | "dir_read_write" | "read_all_write_dir") {
            prompt_allowed_dirs(shared_dir)
        } else {
            Vec::new()
        };
    match store.add_user(&username, &password, role, allowed_dirs.clone()) {
        Ok(_) => {
            render_header();
            println!("\x1b[32m✔ Akun berhasil dibuat!\x1b[0m\n");
            println!("  Username : \x1b[1m{}\x1b[0m", username);
            println!("  Hak Akses: \x1b[33m{}\x1b[0m", role_label(role));
            if !allowed_dirs.is_empty() {
                println!("  Direktori: \x1b[36m{}\x1b[0m", allowed_dirs.join(", "));
            }
        }
        Err(e) => println!("\n\x1b[31m✖ Gagal: {}\x1b[0m", e),
    }
    pause();
}

fn handle_change_role(store: &AuthStore, shared_dir: &PathBuf) {
    let users = store.load_users();
    if users.is_empty() {
        render_header();
        println!("\x1b[33mBelum ada akun.\x1b[0m");
        pause();
        return;
    }
    render_header();
    println!("\x1b[1m\x1b[33mPilih akun untuk diubah hak aksesnya:\x1b[0m\n");
    for (i, u) in users.iter().enumerate() {
        println!("  {}. {} [{}]", i + 1, u.username, role_label(&u.role));
    }
    let choice = ask("\nPilih nomor (0 untuk kembali): ");
    let Ok(idx) = choice.parse::<usize>() else {
        return;
    };
    if idx == 0 || idx > users.len() {
        return;
    }
    let selected = users[idx - 1].username.clone();
    let Some(new_role) = select_role(&selected) else {
        return;
    };
    let allowed_dirs = if matches!(
        new_role,
        "dir_read_only" | "dir_read_write" | "read_all_write_dir"
    ) {
        prompt_allowed_dirs(shared_dir)
    } else {
        Vec::new()
    };
    match store.update_user_role(&selected, new_role, allowed_dirs) {
        Ok(()) => println!("\n\x1b[32m✔ Hak akses \"{}\" berhasil diperbarui!\x1b[0m", selected),
        Err(e) => println!("\n\x1b[31m✖ Gagal: {}\x1b[0m", e),
    }
    pause();
}

fn handle_change_password(store: &AuthStore) {
    let users = store.load_users();
    if users.is_empty() {
        render_header();
        println!("\x1b[33mBelum ada akun.\x1b[0m");
        pause();
        return;
    }
    render_header();
    println!("\x1b[1m\x1b[33mPilih akun untuk diganti passwordnya:\x1b[0m\n");
    for (i, u) in users.iter().enumerate() {
        println!("  {}. {}", i + 1, u.username);
    }
    let choice = ask("\nPilih nomor (0 untuk kembali): ");
    let Ok(idx) = choice.parse::<usize>() else {
        return;
    };
    if idx == 0 || idx > users.len() {
        return;
    }
    let selected = users[idx - 1].username.clone();
    let new_pass = ask("Password baru (min. 4 karakter): ");
    if new_pass.len() < 4 {
        println!("\x1b[31m✖ Password minimal 4 karakter.\x1b[0m");
        pause();
        return;
    }
    let confirm = ask("Ulangi password baru: ");
    if new_pass != confirm {
        println!("\x1b[31m✖ Password konfirmasi tidak cocok.\x1b[0m");
        pause();
        return;
    }
    match store.change_password(&selected, &new_pass) {
        Ok(()) => println!("\n\x1b[32m✔ Password untuk \"{}\" berhasil diperbarui!\x1b[0m", selected),
        Err(e) => println!("\n\x1b[31m✖ Gagal: {}\x1b[0m", e),
    }
    pause();
}

fn handle_change_username(store: &AuthStore) {
    let users = store.load_users();
    if users.is_empty() {
        render_header();
        println!("\x1b[33mBelum ada akun.\x1b[0m");
        pause();
        return;
    }
    render_header();
    println!("\x1b[1m\x1b[33mPilih akun untuk diubah usernamenya:\x1b[0m\n");
    for (i, u) in users.iter().enumerate() {
        println!("  {}. {}", i + 1, u.username);
    }
    let choice = ask("\nPilih nomor (0 untuk kembali): ");
    let Ok(idx) = choice.parse::<usize>() else {
        return;
    };
    if idx == 0 || idx > users.len() {
        return;
    }
    let selected = users[idx - 1].username.clone();
    let new_name = ask("Username baru: ");
    match store.change_username(&selected, &new_name) {
        Ok(()) => println!(
            "\n\x1b[32m✔ Username diubah dari \"{}\" menjadi \"{}\"!\x1b[0m",
            selected, new_name
        ),
        Err(e) => println!("\n\x1b[31m✖ Gagal: {}\x1b[0m", e),
    }
    pause();
}

fn handle_delete_user(store: &AuthStore) {
    let users = store.load_users();
    if users.is_empty() {
        render_header();
        println!("\x1b[33mBelum ada akun.\x1b[0m");
        pause();
        return;
    }
    render_header();
    println!("\x1b[1m\x1b[31mPilih akun yang akan DIHAPUS:\x1b[0m\n");
    for (i, u) in users.iter().enumerate() {
        println!("  {}. {} [{}]", i + 1, u.username, role_label(&u.role));
    }
    let choice = ask("\nPilih nomor (0 untuk kembali): ");
    let Ok(idx) = choice.parse::<usize>() else {
        return;
    };
    if idx == 0 || idx > users.len() {
        return;
    }
    let selected = users[idx - 1].username.clone();
    let confirm = ask(&format!(
        "Ketik username \"{}\" untuk konfirmasi penghapusan: ",
        selected
    ));
    if confirm == selected {
        match store.delete_user(&selected) {
            Ok(()) => println!("\n\x1b[32m✔ Akun \"{}\" berhasil dihapus!\x1b[0m", selected),
            Err(e) => println!("\n\x1b[31m✖ Gagal: {}\x1b[0m", e),
        }
    } else {
        println!("\n\x1b[33mKonfirmasi tidak cocok. Penghapusan dibatalkan.\x1b[0m");
    }
    pause();
}

fn format_traffic_time(iso: &str) -> String {
    if let Ok(dt) = DateTime::parse_from_rfc3339(iso) {
        let local: DateTime<Local> = dt.into();
        return local.format("%Y-%m-%d %H:%M:%S").to_string();
    }
    iso.to_string()
}

fn handle_view_traffic(log_file: &PathBuf) {
    loop {
        render_header();
        println!("\x1b[1m\x1b[33mLalu Lintas Pengguna (Traffic Log):\x1b[0m\n");
        println!("  1. 100 Aktivitas Terbaru");
        println!("  2. 500 Aktivitas Terbaru");
        println!("  3. Semua Aktivitas");
        println!("  4. Hapus Semua Log");
        println!("  5. ← Kembali ke Menu Utama\n");

        let choice = ask("Pilih nomor [1-5]: ");
        if choice == "5" || choice.is_empty() {
            return;
        }
        if choice == "4" {
            let conf = ask("Ketik \"HAPUS\" untuk konfirmasi hapus semua log: ");
            if conf == "HAPUS" {
                let _ = fs::write(log_file, "");
                println!("\n\x1b[32m✔ Semua log lalu lintas berhasil dihapus.\x1b[0m");
            }
            pause();
            continue;
        }
        let max = match choice.as_str() {
            "1" => 100usize,
            "2" => 500usize,
            "3" => usize::MAX,
            _ => continue,
        };
        let raw = fs::read_to_string(log_file).unwrap_or_default();
        let entries: Vec<LogEntry> = raw
            .lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| serde_json::from_str::<LogEntry>(l).ok())
            .collect();
        let start = entries.len().saturating_sub(max);
        let slice = &entries[start..];

        render_header();
        println!(
            "\x1b[1m\x1b[33m─── LALU LINTAS PENGGUNA ({} entri) ───\x1b[0m\n",
            slice.len()
        );
        println!(
            "  {:<19}  {:<14}  {:<15}  {:<20}  {}",
            "WAKTU", "USERNAME", "IP", "AKSI", "DETAIL"
        );
        println!("  {}", "─".repeat(100));
        for e in slice {
            let t = format_traffic_time(e.timestamp.as_deref().unwrap_or("-"));
            let u = e.username.as_deref().unwrap_or("-");
            let ip = e.ip.as_deref().unwrap_or("-");
            let act = e.action.as_deref().unwrap_or("-");
            let det = e.details.as_deref().unwrap_or("-");
            let st = e.status.as_deref().unwrap_or("SUCCESS");
            let st_tag = if st != "SUCCESS" {
                format!(" [{}]", st)
            } else {
                String::new()
            };
            println!(
                "  {:<19}  {:<14}  {:<15}  {:<20}  {}{}",
                t, u, ip, act, det, st_tag
            );
        }
        pause();
    }
}

fn handle_start_server() {
    render_header();
    println!("\x1b[1m\x1b[33m─── JALANKAN SERVER RUST ───\x1b[0m\n");
    let exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("lokal-server")))
        .unwrap_or_else(|| PathBuf::from("./target/release/lokal-server"));
    println!("▶  Menjalankan: {}\n", exe.display());
    let _ = Command::new(exe)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status();
    pause();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let app_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let shared_dir = resolve_shared_dir(&app_dir);
    let store = AuthStore::new(app_dir.join("users.json"));
    store.ensure_default_admin();
    let log_file = app_dir.join("traffic.log");

    // Non-interactive CLI subcommands for automation/scripting
    if args.len() > 1 {
        match args[1].as_str() {
            "list" => {
                for u in store.load_users() {
                    println!("{} | {} | {:?}", u.username, u.role, u.allowed_dirs);
                }
                return;
            }
            "add" if args.len() >= 4 => {
                let role = args.get(4).map(|s| s.as_str()).unwrap_or("admin");
                let dirs: Vec<String> = args
                    .get(5)
                    .map(|s| s.split(',').map(|x| x.trim().to_string()).collect())
                    .unwrap_or_default();
                match store.add_user(&args[2], &args[3], role, dirs) {
                    Ok(_) => println!("OK: user {} created", args[2]),
                    Err(e) => {
                        eprintln!("ERR: {}", e);
                        std::process::exit(1);
                    }
                }
                return;
            }
            "passwd" if args.len() >= 4 => {
                match store.change_password(&args[2], &args[3]) {
                    Ok(()) => println!("OK: password updated for {}", args[2]),
                    Err(e) => {
                        eprintln!("ERR: {}", e);
                        std::process::exit(1);
                    }
                }
                return;
            }
            "delete" if args.len() >= 3 => {
                match store.delete_user(&args[2]) {
                    Ok(()) => println!("OK: user {} deleted", args[2]),
                    Err(e) => {
                        eprintln!("ERR: {}", e);
                        std::process::exit(1);
                    }
                }
                return;
            }
            _ => {}
        }
    }

    loop {
        render_header();
        println!("\x1b[1m\x1b[33mMenu Utama:\x1b[0m\n");
        println!("  1. ▶  Jalankan Server (port 3000)");
        println!("  2. 👥 Lihat Daftar Akun");
        println!("  3. ➕ Tambah Akun Baru");
        println!("  4. 🔐 Ubah Hak Akses Akun");
        println!("  5. 🔑 Ganti Password Akun");
        println!("  6. ✏  Ubah Username Akun");
        println!("  7. 🗑  Hapus Akun");
        println!("  8. 📊 Lalu Lintas Pengguna (Traffic Log)");
        println!("  9. 🚪 Keluar\n");

        let choice = ask("Pilih nomor [1-9]: ");
        match choice.as_str() {
            "1" => handle_start_server(),
            "2" => handle_list_users(&store),
            "3" => handle_add_user(&store, &shared_dir),
            "4" => handle_change_role(&store, &shared_dir),
            "5" => handle_change_password(&store),
            "6" => handle_change_username(&store),
            "7" => handle_delete_user(&store),
            "8" => handle_view_traffic(&log_file),
            "9" | "" => {
                println!("\n\x1b[32mSesi manajemen akun selesai.\x1b[0m\n");
                break;
            }
            _ => {}
        }
    }
}

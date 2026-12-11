pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

pub const ICON_LOGO: &str = r#"<svg aria-hidden="true" width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2Z"/><path d="M2 10h20"/></svg>"#;
pub const ICON_SERVER: &str = r#"<svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="8" x="2" y="2" rx="2"/><rect width="20" height="8" x="2" y="14" rx="2"/><line x1="6" x2="6.01" y1="6" y2="6"/><line x1="6" x2="6.01" y1="18" y2="18"/></svg>"#;
pub const ICON_USER: &str = r#"<svg aria-hidden="true" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/></svg>"#;
pub const ICON_LOGOUT: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><polyline points="16 17 21 12 16 7"/><line x1="21" x2="9" y1="12" y2="12"/></svg>"#;
pub const ICON_LOCK_CLOSED: &str = r#"<svg aria-hidden="true" width="30" height="30" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>"#;
pub const ICON_FOLDER_PLUS: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2Z"/><line x1="12" x2="12" y1="10" y2="16"/><line x1="9" x2="15" y1="13" y2="13"/></svg>"#;
pub const ICON_UPLOAD: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" x2="12" y1="3" y2="15"/></svg>"#;
pub const ICON_UPLOAD_CLOUD: &str = r#"<svg aria-hidden="true" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"/><path d="M12 12v9"/><path d="m16 16-4-4-4 4"/></svg>"#;
pub const ICON_SEARCH: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><line x1="21" x2="16.65" y1="21" y2="16.65"/></svg>"#;
pub const ICON_DOWNLOAD: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/></svg>"#;
pub const ICON_TRASH: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/></svg>"#;
pub const ICON_ARROW_UP: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m5 12 7-7 7 7"/><path d="M12 19V5"/></svg>"#;
pub const ICON_FOLDER: &str = r##"<svg aria-hidden="true" width="21" height="21" viewBox="0 0 24 24" fill="#D97757" stroke="#C96442" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" style="fill-opacity:.22"><path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2Z"/></svg>"##;
pub const ICON_FILE_DEFAULT: &str = r##"<svg aria-hidden="true" width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="#8A877E" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/></svg>"##;
pub const ICON_FILE_IMAGE: &str = r##"<svg aria-hidden="true" width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="#2E9E6B" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/></svg>"##;
pub const ICON_FILE_VIDEO: &str = r##"<svg aria-hidden="true" width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="#9B6EF3" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="14" x="3" y="5" rx="2"/><polygon points="10 9 15 12 10 15 10 9" fill="#9B6EF3"/></svg>"##;
pub const ICON_FILE_AUDIO: &str = r##"<svg aria-hidden="true" width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="#E08A3C" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>"##;
pub const ICON_FILE_ARCHIVE: &str = r##"<svg aria-hidden="true" width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="#D96B43" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="5" x="2" y="3" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/><path d="M10 12h4"/></svg>"##;
pub const ICON_FILE_CODE: &str = r##"<svg aria-hidden="true" width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="#3B9AE1" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>"##;
pub const ICON_FILE_PDF: &str = r##"<svg aria-hidden="true" width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="#DF5A52" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6"/><path d="M10 12h4"/><path d="M10 16h4"/></svg>"##;
pub const ICON_COPY: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"#;
pub const ICON_CUT: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="6" r="3"/><circle cx="6" cy="18" r="3"/><line x1="20" x2="8.12" y1="4" y2="15.88"/><line x1="14.47" x2="20" y1="14.48" y2="20"/><line x1="8.12" x2="12" y1="8.12" y2="12"/></svg>"#;
pub const ICON_PASTE: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="5" y="8" rx="2" ry="2"/><path d="M9 4a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v2H9V4z"/></svg>"#;
pub const ICON_ACTIVITY: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="22 12 18 12 15 21 9 3 6 12 2 12"/></svg>"#;
pub const ICON_INFO: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/></svg>"#;
pub const ICON_X: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" x2="6" y1="6" y2="18"/><line x1="6" x2="18" y1="6" y2="18"/></svg>"#;
pub const ICON_SHIELD: &str = r#"<svg aria-hidden="true" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>"#;
pub const ICON_SUN: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>"#;
pub const ICON_MOON: &str = r#"<svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>"#;

pub fn get_file_icon(filename: &str) -> &'static str {
    let ext = filename
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "zip" | "rar" | "7z" | "tar" | "gz" | "iso" | "img" => ICON_FILE_ARCHIVE,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" => ICON_FILE_IMAGE,
        "mp4" | "mkv" | "webm" | "avi" => ICON_FILE_VIDEO,
        "mp3" | "wav" | "ogg" | "flac" => ICON_FILE_AUDIO,
        "pdf" => ICON_FILE_PDF,
        "js" | "ts" | "html" | "css" | "py" | "json" | "c" | "cpp" | "rs" | "toml" | "sh" | "bat" => ICON_FILE_CODE,
        _ => ICON_FILE_DEFAULT,
    }
}

pub const THEME_BOOT_JS: &str = r#"<script>
  (function(){
    try {
      var t = localStorage.getItem('lokal_theme');
      if (t === 'dark' || t === 'light') {
        document.documentElement.setAttribute('data-theme', t);
      }
    } catch(e){}
  })();
</script>"#;

pub const BASE_CSS: &str = r#"
    :root {
      --c-primary: #D97757;
      --c-primary-hover: #C66343;
      --c-primary-soft: rgba(217, 119, 87, 0.12);
      --c-primary-border: rgba(217, 119, 87, 0.30);
      --c-secondary: #E38B6D;
      --c-accent: #C96442;
      --c-accent-hover: #B35232;
      --c-bg: #FAF9F5;
      --c-fg: #141413;
      --c-card: #FFFFFF;
      --c-muted: #F0EEE6;
      --c-muted-hover: #E6E3D8;
      --c-muted-fg: #5E5D59;
      --c-border: #E5E2D9;
      --c-danger: #C83E37;
      --c-danger-hover: #A82E28;
      --c-danger-soft: rgba(200, 62, 55, 0.10);
      --c-success: #2E7D5B;
      --c-ring: rgba(217, 119, 87, 0.28);
      --c-toast-bg: #1F1E1C;
      --c-toast-fg: #FAF9F5;
      --r-sm: 8px;
      --r-md: 12px;
      --r-lg: 16px;
      --shadow-sm: 0 1px 2px rgba(20, 20, 19, 0.05);
      --shadow-md: 0 6px 20px rgba(20, 20, 19, 0.07);
      --shadow-lg: 0 14px 34px rgba(20, 20, 19, 0.14);
    }
    @media (prefers-color-scheme: dark) {
      :root:not([data-theme="light"]) {
        --c-primary: #E07D5B;
        --c-primary-hover: #EA9173;
        --c-primary-soft: rgba(224, 125, 91, 0.15);
        --c-primary-border: rgba(224, 125, 91, 0.32);
        --c-secondary: #EA9173;
        --c-accent: #D97757;
        --c-accent-hover: #E5896B;
        --c-bg: #191918;
        --c-fg: #ECEBE6;
        --c-card: #232321;
        --c-muted: #2D2C29;
        --c-muted-hover: #363531;
        --c-muted-fg: #9C9A92;
        --c-border: #383733;
        --c-danger: #EF6B63;
        --c-danger-hover: #DC524A;
        --c-danger-soft: rgba(239, 107, 99, 0.14);
        --c-success: #45A87E;
        --c-ring: rgba(224, 125, 91, 0.32);
        --c-toast-bg: #2D2C29;
        --c-toast-fg: #ECEBE6;
        --shadow-sm: 0 1px 3px rgba(0, 0, 0, 0.28);
        --shadow-md: 0 6px 20px rgba(0, 0, 0, 0.38);
        --shadow-lg: 0 14px 34px rgba(0, 0, 0, 0.52);
      }
    }
    :root[data-theme="dark"] {
      --c-primary: #E07D5B;
      --c-primary-hover: #EA9173;
      --c-primary-soft: rgba(224, 125, 91, 0.15);
      --c-primary-border: rgba(224, 125, 91, 0.32);
      --c-secondary: #EA9173;
      --c-accent: #D97757;
      --c-accent-hover: #E5896B;
      --c-bg: #191918;
      --c-fg: #ECEBE6;
      --c-card: #232321;
      --c-muted: #2D2C29;
      --c-muted-hover: #363531;
      --c-muted-fg: #9C9A92;
      --c-border: #383733;
      --c-danger: #EF6B63;
      --c-danger-hover: #DC524A;
      --c-danger-soft: rgba(239, 107, 99, 0.14);
      --c-success: #45A87E;
      --c-ring: rgba(224, 125, 91, 0.32);
      --c-toast-bg: #2D2C29;
      --c-toast-fg: #ECEBE6;
      --shadow-sm: 0 1px 3px rgba(0, 0, 0, 0.28);
      --shadow-md: 0 6px 20px rgba(0, 0, 0, 0.38);
      --shadow-lg: 0 14px 34px rgba(0, 0, 0, 0.52);
    }
    *,::before,::after{box-sizing:border-box;margin:0;padding:0}
    body{
      font-family:'Plus Jakarta Sans','Inter',-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;
      background:var(--c-bg); color:var(--c-fg); line-height:1.5;
      min-height:100vh; min-height:100dvh;
      -webkit-font-smoothing:antialiased;
    }
    .cursor-pointer{cursor:pointer}
    button,.btn{
      display:inline-flex; align-items:center; justify-content:center; gap:7px;
      background:var(--c-primary); color:#FFFFFF; border:1px solid transparent;
      padding:8px 15px; min-height:40px;
      border-radius:var(--r-sm); font-family:inherit;
      font-size:.84rem; font-weight:600; text-decoration:none;
      cursor:pointer; transition:background .16s ease, border-color .16s ease, color .16s ease;
    }
    button:hover,.btn:hover{background:var(--c-primary-hover)}
    button:focus-visible,.btn:focus-visible{outline:2px solid var(--c-primary);outline-offset:2px}
    .btn-secondary{background:var(--c-muted);color:var(--c-fg);border:1px solid var(--c-border)}
    .btn-secondary:hover{background:var(--c-muted-hover);border-color:var(--c-primary-border)}
    .btn-accent{background:var(--c-accent);color:#FFFFFF}
    .btn-accent:hover{background:var(--c-accent-hover)}
    input,select{
      width:100%;min-height:42px;padding:8px 13px;
      border-radius:var(--r-sm);border:1px solid var(--c-border);
      background:var(--c-bg);color:var(--c-fg);
      font-size:.9rem;font-family:inherit;outline:none;
      transition:border-color .16s,box-shadow .16s,background .16s;
    }
    input:focus,select:focus{border-color:var(--c-primary);box-shadow:0 0 0 3px var(--c-ring);background:var(--c-card)}
    label{display:block;font-size:.8rem;font-weight:600;color:var(--c-fg);margin-bottom:5px}
    @media (prefers-reduced-motion:reduce){*,::before,::after{animation-duration:.01ms!important;transition-duration:.01ms!important}}
"#;

pub fn render_login_page(error_message: Option<&str>, blocked_message: Option<&str>) -> String {
    let err_html = match error_message {
        Some(msg) if !msg.is_empty() => format!(
            r#"<div class="alert alert-error" role="alert">
        <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" style="flex-shrink:0;margin-top:1px"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>
        <span>{}</span>
      </div>"#,
            escape_html(msg)
        ),
        _ => String::new(),
    };

    let blk_html = match blocked_message {
        Some(msg) if !msg.is_empty() => format!(
            r#"<div class="alert alert-error" role="alert">
        <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" style="flex-shrink:0;margin-top:1px"><circle cx="12" cy="12" r="10"/><line x1="4.93" y1="4.93" x2="19.07" y2="19.07"/></svg>
        <span>{}</span>
      </div>"#,
            escape_html(msg)
        ),
        _ => String::new(),
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="id">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
  <title>Masuk — LAN File Server</title>
  {THEME_BOOT_JS}
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link href="https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@500;600;700&display=swap" rel="stylesheet">
  <style>
    {BASE_CSS}
    body{{
      display:flex; align-items:center; justify-content:center;
      padding:20px env(safe-area-inset-right,20px) env(safe-area-inset-bottom,20px) env(safe-area-inset-left,20px);
    }}
    .login-shell{{width:100%;max-width:400px;position:relative}}
    .theme-corner{{position:absolute;top:14px;right:14px}}
    .theme-btn{{
      width:36px;height:36px;min-height:36px;padding:0;
      background:var(--c-muted);color:var(--c-muted-fg);
      border:1px solid var(--c-border);border-radius:var(--r-sm);
    }}
    .theme-btn:hover{{background:var(--c-muted-hover);color:var(--c-primary);border-color:var(--c-primary-border)}}
    .card{{
      width:100%;
      background:var(--c-card); border:1px solid var(--c-border);
      border-radius:var(--r-lg); padding:34px 26px 26px;
      box-shadow:var(--shadow-md);
    }}
    .card-header{{text-align:center;margin-bottom:24px}}
    .icon-wrap{{
      width:56px; height:56px; border-radius:var(--r-md);
      background:var(--c-primary-soft); color:var(--c-primary);
      border:1px solid var(--c-primary-border);
      display:inline-flex; align-items:center; justify-content:center;
      margin-bottom:14px;
    }}
    .card-header h1{{
      font-size:1.25rem; font-weight:700; color:var(--c-fg);
      letter-spacing:-0.015em; margin-bottom:4px;
    }}
    .card-header p{{font-size:.825rem; color:var(--c-muted-fg)}}
    .form-group{{margin-bottom:15px}}
    .alert{{
      padding:11px 13px; border-radius:var(--r-sm);
      margin-bottom:16px; display:flex; align-items:flex-start; gap:9px;
      font-size:.83rem; line-height:1.4;
    }}
    .alert-error{{
      background:var(--c-danger-soft);
      border:1px solid rgba(200, 62, 55, 0.28);
      color:var(--c-danger);
    }}
    .btn-submit{{
      width:100%; min-height:44px; margin-top:4px;
      font-size:.92rem; letter-spacing:.01em;
    }}
    .footer-note{{
      margin-top:22px; padding-top:16px;
      border-top:1px solid var(--c-border);
      text-align:center; font-size:.74rem;
      color:var(--c-muted-fg); line-height:1.5;
      display:flex; align-items:center; justify-content:center; gap:6px;
    }}
  </style>
</head>
<body>
  <div class="login-shell">
    <div class="card">
      <div class="theme-corner">
        <button type="button" class="theme-btn cursor-pointer" onclick="cycleTheme()" title="Ganti Tema Terang/Gelap" aria-label="Ganti Tema">
          <span id="themeIcon">{ICON_MOON}</span>
        </button>
      </div>
      <div class="card-header">
        <div class="icon-wrap">{ICON_LOCK_CLOSED}</div>
        <h1>Masuk ke Server File</h1>
        <p>LAN File Explorer — High-Speed Engine</p>
      </div>
      {err_html}
      {blk_html}
      <form method="POST" action="/login" autocomplete="on" novalidate>
        <div class="form-group">
          <label for="username">Username</label>
          <input type="text" id="username" name="username" required autocomplete="username" autofocus spellcheck="false">
        </div>
        <div class="form-group">
          <label for="password">Password</label>
          <input type="password" id="password" name="password" required autocomplete="current-password">
        </div>
        <button type="submit" class="btn btn-submit cursor-pointer">Masuk</button>
      </form>
      <div class="footer-note">
        {ICON_SHIELD}
        <span>Otentikasi aman LAN • Hak akses per-direktori</span>
      </div>
    </div>
  </div>
  <script>
    function syncThemeIcon() {{
      var isDark = document.documentElement.getAttribute('data-theme') === 'dark' ||
        (!document.documentElement.getAttribute('data-theme') && window.matchMedia('(prefers-color-scheme: dark)').matches);
      var el = document.getElementById('themeIcon');
      if (el) el.innerHTML = isDark ? {sun_json} : {moon_json};
    }}
    function cycleTheme() {{
      var isDark = document.documentElement.getAttribute('data-theme') === 'dark' ||
        (!document.documentElement.getAttribute('data-theme') && window.matchMedia('(prefers-color-scheme: dark)').matches);
      var next = isDark ? 'light' : 'dark';
      document.documentElement.setAttribute('data-theme', next);
      try {{ localStorage.setItem('lokal_theme', next); }} catch(e){{}}
      syncThemeIcon();
    }}
    syncThemeIcon();
  </script>
</body>
</html>"#,
        sun_json = serde_json::to_string(ICON_SUN).unwrap_or_else(|_| "\"\"".to_string()),
        moon_json = serde_json::to_string(ICON_MOON).unwrap_or_else(|_| "\"\"".to_string()),
    )
}

pub fn render_403_page(username: &str, target_path: &str) -> String {
    let display_path = if target_path.is_empty() { "/" } else { target_path };
    format!(
        r#"<!DOCTYPE html>
<html lang="id">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width,initial-scale=1">
  <title>Akses Ditolak — LAN File Explorer</title>
  {THEME_BOOT_JS}
  <link href="https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@500;600;700&display=swap" rel="stylesheet">
  <style>
    {BASE_CSS}
    body{{display:flex;align-items:center;justify-content:center;padding:20px;min-height:100vh}}
    .box{{
      text-align:center;max-width:430px;width:100%;
      background:var(--c-card);border:1px solid var(--c-border);
      border-radius:var(--r-lg);padding:32px 24px;box-shadow:var(--shadow-md);
    }}
    .icon-wrap{{
      width:64px;height:64px;border-radius:var(--r-md);
      background:var(--c-danger-soft);color:var(--c-danger);
      display:inline-flex;align-items:center;justify-content:center;margin-bottom:18px;
    }}
    h1{{font-size:1.3rem;font-weight:700;margin-bottom:8px}}
    p{{color:var(--c-muted-fg);font-size:.88rem;margin-bottom:6px}}
    .path{{
      font-family:ui-monospace,SFMono-Regular,Menlo,monospace;
      background:var(--c-muted);color:var(--c-primary);
      border:1px solid var(--c-border);
      padding:4px 10px;border-radius:6px;font-size:.82rem;margin-top:4px;display:inline-block;
    }}
    .back{{margin-top:22px}}
  </style>
</head>
<body>
  <div class="box">
    <div class="icon-wrap">
      <svg width="30" height="30" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="10"/><line x1="4.93" y1="4.93" x2="19.07" y2="19.07"/></svg>
    </div>
    <h1>Akses Ditolak</h1>
    <p>Akun <strong>{}</strong> tidak memiliki izin untuk mengakses:</p>
    <p><span class="path">{}</span></p>
    <p style="margin-top:12px">Hubungi administrator sistem untuk mengubah hak akses Anda.</p>
    <div class="back">
      <a href="/" class="btn btn-secondary cursor-pointer">← Kembali ke Root</a>
    </div>
  </div>
</body>
</html>"#,
        escape_html(username),
        escape_html(display_path)
    )
}

pub struct ExplorerItem {
    pub name: String,
    pub encoded_name: String,
    pub size_formatted: String,
    pub raw_size_bytes: u64,
    pub mtime: String,
    pub full_mtime: String,
    pub is_directory: bool,
}

pub fn generate_explorer_html(
    current_path: &str,
    breadcrumb_html: &str,
    parent_path: Option<&str>,
    items: &[ExplorerItem],
    os_info: &str,
    current_user: &str,
    user_role: &str,
    can_write: bool,
) -> String {
    let role_label = match user_role {
        "admin" => "Administrator",
        "read_only" => "Hanya Baca",
        "dir_read_only" => "Baca Terbatas",
        "dir_read_write" => "Edit Terbatas",
        "read_all_write_dir" => "Baca Semua / Edit Terbatas",
        "blocked" => "Diblokir",
        other => other,
    };

    let folder_count = items.iter().filter(|i| i.is_directory).count();
    let file_count = items.len().saturating_sub(folder_count);

    let write_header_btns = if can_write {
        format!(
            r#"<div class="actions-wrap">
        <button type="button" class="btn btn-secondary btn-sm cursor-pointer" onclick="openFolderModal()">
          {ICON_FOLDER_PLUS}<span>Folder Baru</span>
        </button>
        <button type="button" class="btn btn-sm cursor-pointer" onclick="document.getElementById('fileInput').click()">
          {ICON_UPLOAD}<span>Unggah File</span>
        </button>
        <input type="file" id="fileInput" multiple style="display:none" onchange="uploadFiles(this.files)">
      </div>"#
        )
    } else {
        String::new()
    };

    let paste_btn = if can_write {
        format!(
            r#"<button type="button" class="btn btn-sm btn-accent cursor-pointer" onclick="executePaste()">
        {ICON_PASTE} <span>Paste di Sini</span>
      </button>"#
        )
    } else {
        String::new()
    };

    let dropzone_html = if can_write {
        format!(
            r#"<div class="dropzone cursor-pointer" id="dropZone" onclick="document.getElementById('fileInput').click()">
      <div class="dz-icon">{ICON_UPLOAD_CLOUD}</div>
      <div class="dz-text">
        <span class="dropzone-title">Tarik &amp; lepas file di sini atau ketuk untuk mengunggah</span>
        <span class="dropzone-sub">Streaming berkecepatan tinggi tanpa batas ukuran file</span>
      </div>
    </div>"#
        )
    } else {
        String::new()
    };

    let mobile_parent = match parent_path {
        Some(p) => format!(
            r#"<div class="m-card parent-dir">
        <div class="m-main">
          <a href="{}" class="m-card-link cursor-pointer" style="color:var(--c-muted-fg)">
            <span class="item-icon-box" style="flex-shrink:0">{ICON_ARROW_UP}</span>
            <div><span class="m-name">.. Kembali ke folder atas</span></div>
          </a>
        </div>
      </div>"#,
            escape_html(p)
        ),
        None => String::new(),
    };

    let mobile_empty = if items.is_empty() {
        r#"<div class="empty-state"><p>Folder ini kosong.</p></div>"#
    } else {
        ""
    };

    let base_url = if current_path.ends_with('/') {
        current_path.to_string()
    } else {
        format!("{}/", current_path)
    };
    let rel_base = current_path.trim_start_matches('/');

    let mut mobile_cards = String::new();
    for (idx, item) in items.iter().enumerate() {
        let iurl = format!(
            "{}{}{}",
            base_url,
            item.encoded_name,
            if item.is_directory { "/" } else { "" }
        );
        let durl = format!("{}?download=1", iurl.trim_end_matches('/'));
        let icon = if item.is_directory {
            ICON_FOLDER
        } else {
            get_file_icon(&item.name)
        };
        let rel_path = if rel_base.is_empty() {
            item.name.clone()
        } else {
            format!("{}/{}", rel_base, item.name)
        };
        let esc_rel = escape_html(&rel_path);
        let esc_name = escape_html(&item.name);
        let full_date = escape_html(&item.full_mtime);
        let panel_id = format!("mp{}", idx);
        let target_blank = if item.is_directory { "" } else { r#"target="_blank""# };
        let download_btn = if !item.is_directory {
            format!(
                r#"<a href="{durl}" class="btn-action btn-action-primary cursor-pointer" download title="Unduh File" aria-label="Unduh {esc_name}">{ICON_DOWNLOAD}<span>Unduh</span></a>"#
            )
        } else {
            String::new()
        };
        let write_item_btns = if can_write {
            format!(
                r#"<button type="button" class="btn-action cursor-pointer" onclick="setClipboard('{esc_rel}','{esc_name}','move')" title="Potong (Cut)">{ICON_CUT}<span>Potong</span></button>
            <button type="button" class="btn-action btn-action-danger cursor-pointer" onclick="delItem('{esc_rel}','{esc_name}')" title="Hapus">{ICON_TRASH}<span>Hapus</span></button>"#
            )
        } else {
            String::new()
        };

        mobile_cards.push_str(&format!(
            r#"<div class="m-card file-card" data-name="{lower_name}">
          <div class="m-main">
            <a href="{iurl}" class="m-card-link cursor-pointer" {target_blank}>
              <span class="item-icon-box" style="flex-shrink:0">{icon}</span>
              <div class="m-info" style="min-width:0">
                <span class="m-name">{esc_name}</span>
                <div class="m-meta"><span>{size_fmt}</span><span>•</span><span>{mtime}</span></div>
              </div>
            </a>
            <button type="button" class="m-toggle cursor-pointer" onclick="toggleMPanel('{panel_id}',this)" title="Aksi" aria-label="Aksi untuk {esc_name}">
              <svg width="17" height="17" viewBox="0 0 24 24" fill="currentColor"><circle cx="12" cy="5" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="12" cy="19" r="2"/></svg>
            </button>
          </div>
          <div class="m-panel" id="{panel_id}">
            <button type="button" class="btn-action btn-action-icon-only cursor-pointer" onclick="showProperties('{esc_name}','{esc_rel}','{size_fmt}',{raw_size},'{full_date}',{is_dir})" title="Info Detail" aria-label="Info {esc_name}">{ICON_INFO}</button>
            {download_btn}
            <button type="button" class="btn-action cursor-pointer" onclick="setClipboard('{esc_rel}','{esc_name}','copy')" title="Salin (Copy)">{ICON_COPY}<span>Salin</span></button>
            {write_item_btns}
          </div>
        </div>"#,
            lower_name = escape_html(&item.name.to_lowercase()),
            size_fmt = escape_html(&item.size_formatted),
            mtime = escape_html(&item.mtime),
            raw_size = item.raw_size_bytes,
            is_dir = item.is_directory,
        ));
    }

    let desktop_parent = match parent_path {
        Some(p) => format!(
            r#"<tr class="parent-row"><td colspan="4">
            <a href="{}" class="item-link cursor-pointer" style="color:var(--c-muted-fg)">
              <span class="item-icon-box">{ICON_ARROW_UP}</span><span>.. Kembali ke folder atas</span>
            </a>
          </td></tr>"#,
            escape_html(p)
        ),
        None => String::new(),
    };

    let desktop_empty = if items.is_empty() {
        r#"<tr><td colspan="4" class="empty-state">Folder ini kosong.</td></tr>"#
    } else {
        ""
    };

    let mut desktop_rows = String::new();
    for item in items {
        let iurl = format!(
            "{}{}{}",
            base_url,
            item.encoded_name,
            if item.is_directory { "/" } else { "" }
        );
        let durl = format!("{}?download=1", iurl.trim_end_matches('/'));
        let icon = if item.is_directory {
            ICON_FOLDER
        } else {
            get_file_icon(&item.name)
        };
        let rel_path = if rel_base.is_empty() {
            item.name.clone()
        } else {
            format!("{}/{}", rel_base, item.name)
        };
        let esc_rel = escape_html(&rel_path);
        let esc_name = escape_html(&item.name);
        let full_date = escape_html(&item.full_mtime);
        let target_blank = if item.is_directory { "" } else { r#"target="_blank""# };
        let download_btn = if !item.is_directory {
            format!(
                r#"<a href="{durl}" class="btn-action btn-action-primary cursor-pointer" download title="Unduh File" aria-label="Unduh {esc_name}">{ICON_DOWNLOAD}<span>Unduh</span></a>"#
            )
        } else {
            String::new()
        };
        let write_item_btns = if can_write {
            format!(
                r#"<button type="button" class="btn-action cursor-pointer" onclick="setClipboard('{esc_rel}','{esc_name}','move')" title="Potong (Cut / Pindahkan)" aria-label="Cut {esc_name}">{ICON_CUT}<span>Potong</span></button>
                  <button type="button" class="btn-action btn-action-danger cursor-pointer" onclick="delItem('{esc_rel}','{esc_name}')" title="Hapus" aria-label="Hapus {esc_name}">{ICON_TRASH}<span>Hapus</span></button>"#
            )
        } else {
            String::new()
        };

        desktop_rows.push_str(&format!(
            r#"<tr class="file-row" data-name="{lower_name}">
              <td><a href="{iurl}" class="item-link cursor-pointer" {target_blank}><span class="item-icon-box" style="flex-shrink:0">{icon}</span><span class="item-name-text">{esc_name}</span></a></td>
              <td class="muted-cell mono-num">{size_fmt}</td>
              <td class="muted-cell mono-num">{mtime}</td>
              <td>
                <div class="row-actions">
                  <button type="button" class="btn-action btn-action-icon-only cursor-pointer" onclick="showProperties('{esc_name}','{esc_rel}','{size_fmt}',{raw_size},'{full_date}',{is_dir})" title="Info Detail File (Alt+Enter)" aria-label="Info {esc_name}">{ICON_INFO}</button>
                  {download_btn}
                  <button type="button" class="btn-action cursor-pointer" onclick="setClipboard('{esc_rel}','{esc_name}','copy')" title="Salin (Copy)" aria-label="Copy {esc_name}">{ICON_COPY}<span>Salin</span></button>
                  {write_item_btns}
                </div>
              </td>
            </tr>"#,
            lower_name = escape_html(&item.name.to_lowercase()),
            size_fmt = escape_html(&item.size_formatted),
            mtime = escape_html(&item.mtime),
            raw_size = item.raw_size_bytes,
            is_dir = item.is_directory,
        ));
    }

    let current_path_json = serde_json::to_string(current_path).unwrap_or_else(|_| "\"/\"".to_string());
    let cut_icon_json = serde_json::to_string(ICON_CUT).unwrap_or_else(|_| "\"\"".to_string());
    let copy_icon_json = serde_json::to_string(ICON_COPY).unwrap_or_else(|_| "\"\"".to_string());
    let sun_icon_json = serde_json::to_string(ICON_SUN).unwrap_or_else(|_| "\"\"".to_string());
    let moon_icon_json = serde_json::to_string(ICON_MOON).unwrap_or_else(|_| "\"\"".to_string());

    let write_js = if can_write {
        r#"
  const dz = document.getElementById('dropZone');
  if (dz) {
    ['dragenter','dragover'].forEach(e => dz.addEventListener(e, ev => { ev.preventDefault(); ev.stopPropagation(); dz.classList.add('dragover'); }, false));
    ['dragleave','drop'].forEach(e => dz.addEventListener(e, ev => { ev.preventDefault(); ev.stopPropagation(); dz.classList.remove('dragover'); }, false));
    dz.addEventListener('drop', e => { if (e.dataTransfer.files.length) uploadFiles(e.dataTransfer.files); });
  }

  function uploadFiles(files) {
    if (!files || !files.length) return;
    const file = files[0];
    const fd = new FormData();
    for (let i = 0; i < files.length; i++) fd.append('file' + i, files[i]);

    document.getElementById('opsHeaderTitle').textContent = 'Mengunggah File';
    document.getElementById('opsFileName').textContent = file.name + (files.length > 1 ? ' (+ ' + (files.length - 1) + ' file lainnya)' : '');
    document.getElementById('opsStatusText').textContent = 'Mengunggah ke server…';
    document.getElementById('opsBarFill').style.width = '0%';
    document.getElementById('opsPercentText').textContent = '0%';
    document.getElementById('opsCancelBtn').style.display = 'none';
    showOpsWidget();

    let startTime = Date.now();
    let lastTime = Date.now();
    let lastLoaded = 0;

    const xhr = new XMLHttpRequest();
    xhr.open('POST', '/?action=upload&folder=' + encodeURIComponent(currentPath), true);

    xhr.upload.onprogress = e => {
      if (e.lengthComputable) {
        const pct = Math.round((e.loaded / e.total) * 100);
        document.getElementById('opsBarFill').style.width = pct + '%';
        document.getElementById('opsPercentText').textContent = pct + '%';
        document.getElementById('opsSizeText').textContent = formatBytes(e.loaded) + ' / ' + formatBytes(e.total);

        const now = Date.now();
        const diff = (now - lastTime) / 1000;
        if (diff >= 0.4) {
          const speed = (e.loaded - lastLoaded) / diff;
          const avgSpeed = e.loaded / ((now - startTime) / 1000);
          document.getElementById('opsSpeedText').textContent = formatBytes(speed) + '/s';
          document.getElementById('opsAvgSpeedText').textContent = formatBytes(avgSpeed) + '/s';
          const remaining = (e.total - e.loaded) / (avgSpeed || 1);
          document.getElementById('opsEtaText').textContent = formatTime(remaining);
          lastTime = now;
          lastLoaded = e.loaded;
        }
      }
    };

    xhr.onload = () => {
      if (xhr.status === 200) {
        document.getElementById('opsBarFill').style.width = '100%';
        document.getElementById('opsPercentText').textContent = '100%';
        document.getElementById('opsStatusText').textContent = 'Selesai diunggah!';
        toast('File berhasil diunggah!');
        setTimeout(() => { hideOpsWidget(); location.reload(); }, 1000);
      } else {
        toast('Gagal: ' + xhr.responseText);
      }
    };

    xhr.onerror = () => {
      toast('Koneksi terputus saat mengunggah');
    };

    xhr.send(fd);
  }

  function openFolderModal() {
    document.getElementById('newFolderName').value = '';
    document.getElementById('folderModal').classList.add('active');
    setTimeout(() => document.getElementById('newFolderName').focus(), 50);
  }
  function closeFolderModal() {
    document.getElementById('folderModal').classList.remove('active');
  }
  function submitFolder() {
    const name = document.getElementById('newFolderName').value.trim();
    if (!name) return;
    fetch('/?action=mkdir', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name, path: currentPath })
    })
    .then(r => r.json())
    .then(res => {
      if (res.success) {
        closeFolderModal();
        toast('Folder berhasil dibuat');
        location.reload();
      } else {
        alert('Gagal: ' + (res.error || '?'));
      }
    })
    .catch(err => alert('Error: ' + err.message));
  }

  function delItem(p, n) {
    if (!confirm('Hapus "' + n + '"? Tindakan ini tidak dapat dibatalkan.')) return;
    fetch('/?action=delete', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ path: p })
    })
    .then(r => r.json())
    .then(res => {
      if (res.success) {
        toast('Item berhasil dihapus');
        location.reload();
      } else {
        alert('Gagal: ' + (res.error || '?'));
      }
    })
    .catch(err => alert('Error: ' + err.message));
  }
"#
    } else {
        r#"
  function openFolderModal(){}function closeFolderModal(){}function submitFolder(){}function delItem(){}function uploadFiles(){}
"#
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="id">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
  <title>LAN File Explorer</title>
  {THEME_BOOT_JS}
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link href="https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@500;600;700&display=swap" rel="stylesheet">
  <style>
    {BASE_CSS}
    body{{padding:max(12px,env(safe-area-inset-top)) max(12px,env(safe-area-inset-right)) max(20px,env(safe-area-inset-bottom)) max(12px,env(safe-area-inset-left))}}
    .wrap{{max-width:1240px;margin:0 auto}}

    /* Top App-Shell Header */
    header{{
      background:var(--c-card); border:1px solid var(--c-border);
      border-radius:var(--r-lg); padding:12px 16px; margin-bottom:12px;
      display:flex; flex-direction:column; gap:10px;
      box-shadow:var(--shadow-sm);
    }}
    @media(min-width:768px){{
      header{{
        flex-direction:row; justify-content:space-between; align-items:center;
        padding:13px 20px; margin-bottom:14px;
      }}
    }}
    .header-top-row{{display:flex;align-items:center;justify-content:space-between;gap:10px}}
    .logo-area{{display:flex;align-items:center;gap:11px;min-width:0}}
    .logo-badge{{
      width:38px; height:38px; border-radius:10px;
      background:var(--c-primary-soft); color:var(--c-primary);
      border:1px solid var(--c-primary-border);
      display:inline-flex; align-items:center; justify-content:center; flex-shrink:0;
    }}
    .logo-titles{{min-width:0}}
    .logo-titles h1{{
      font-size:1.08rem; font-weight:700; line-height:1.2;
      letter-spacing:-0.015em; display:flex; align-items:center; gap:7px; flex-wrap:wrap;
    }}
    .engine-tag{{
      font-size:.66rem; font-weight:700; letter-spacing:.04em;
      padding:2px 7px; border-radius:9999px;
      background:var(--c-primary-soft); color:var(--c-primary);
      border:1px solid var(--c-primary-border);
    }}
    .logo-meta{{
      display:flex; align-items:center; gap:5px;
      font-size:.72rem; color:var(--c-muted-fg); margin-top:2px;
      white-space:nowrap; overflow:hidden; text-overflow:ellipsis;
    }}
    .header-right{{display:flex;align-items:center;gap:8px;flex-wrap:wrap}}
    @media(max-width:767px){{
      .header-right{{width:100%;justify-content:space-between}}
    }}
    .account-cluster{{display:flex;align-items:center;gap:6px;flex-wrap:wrap}}
    .user-pill{{
      display:inline-flex; align-items:center; gap:6px;
      padding:4px 10px; min-height:36px; border-radius:9999px;
      background:var(--c-muted); border:1px solid var(--c-border);
      font-size:.78rem; font-weight:600; flex-shrink:0;
    }}
    .role-badge{{
      font-size:.68rem; font-weight:600; padding:2px 7px; border-radius:9999px;
      background:var(--c-primary-soft); color:var(--c-primary);
    }}
    .btn-icon-sq{{
      width:36px; height:36px; min-width:36px; min-height:36px; padding:0;
      background:var(--c-muted); color:var(--c-fg); border:1px solid var(--c-border);
    }}
    .btn-icon-sq:hover{{background:var(--c-muted-hover);border-color:var(--c-primary-border);color:var(--c-primary)}}
    .actions-wrap{{display:flex;gap:8px;justify-content:flex-end;flex-wrap:wrap}}
    @media(max-width:767px){{
      .actions-wrap{{width:100%;display:grid;grid-template-columns:1fr 1fr;gap:8px}}
      .actions-wrap button{{width:100%;justify-content:center}}
    }}
    .btn-sm{{padding:6px 13px;min-height:36px;font-size:.8rem}}

    /* Clipboard Bar */
    .clipboard-bar{{
      display:none; align-items:center; justify-content:space-between; gap:10px;
      background:var(--c-primary-soft); border:1px solid var(--c-primary);
      border-radius:var(--r-md); padding:10px 14px; margin-bottom:12px; font-size:.85rem;
    }}
    .clipboard-bar.active{{display:flex;flex-wrap:wrap}}
    .clipboard-info{{display:flex;align-items:center;gap:9px;min-width:0;flex:1}}
    .clipboard-text{{font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
    .clipboard-actions{{display:flex;align-items:center;gap:7px;flex-shrink:0}}

    /* Main Workspace Card */
    .main-card{{
      background:var(--c-card); border:1px solid var(--c-border);
      border-radius:var(--r-lg); overflow:hidden; box-shadow:var(--shadow-sm);
    }}

    /* Top Control Strip: Breadcrumb + Item Count + Search */
    .toolbar-top{{
      padding:10px 14px; border-bottom:1px solid var(--c-border);
      display:flex; flex-direction:column; gap:10px;
      background:var(--c-card);
    }}
    @media(min-width:768px){{
      .toolbar-top{{
        flex-direction:row; align-items:center; justify-content:space-between;
        padding:11px 18px;
      }}
    }}
    .breadcrumb-row{{display:flex;align-items:center;gap:8px;min-width:0;flex:1}}
    .breadcrumb{{
      display:flex; align-items:center; gap:4px; font-size:.83rem;
      overflow-x:auto; white-space:nowrap; -webkit-overflow-scrolling:touch;
      scrollbar-width:none;
    }}
    .breadcrumb::-webkit-scrollbar{{display:none}}
    .crumb{{
      color:var(--c-primary); text-decoration:none; font-weight:600;
      padding:4px 8px; border-radius:6px; min-height:30px;
      display:inline-flex; align-items:center; transition:background .15s;
    }}
    .crumb:hover{{background:var(--c-primary-soft);text-decoration:none}}
    .crumb-sep{{color:var(--c-muted-fg);font-size:.8rem}}
    .stats-pill{{
      font-size:.73rem; font-weight:600; color:var(--c-muted-fg);
      background:var(--c-muted); border:1px solid var(--c-border);
      padding:3px 9px; border-radius:9999px; white-space:nowrap; flex-shrink:0;
    }}
    .search-wrap{{position:relative;width:100%}}
    @media(min-width:768px){{.search-wrap{{width:270px;flex-shrink:0}}}}
    .search-icon{{position:absolute;left:12px;top:50%;transform:translateY(-50%);color:var(--c-muted-fg);pointer-events:none;display:flex}}
    .search-input{{padding-left:35px!important;min-height:38px;font-size:.84rem;background:var(--c-muted)}}
    .search-input:focus{{background:var(--c-card)}}

    /* Compact Responsive Dropzone */
    .dropzone{{
      border:1.5px dashed var(--c-primary-border); border-radius:var(--r-md);
      padding:12px 16px; margin:12px 14px;
      background:var(--c-muted); cursor:pointer;
      transition:border-color .16s, background .16s;
      display:flex; align-items:center; justify-content:center; gap:12px; text-align:left;
    }}
    @media(min-width:768px){{.dropzone{{margin:12px 18px;padding:13px 20px}}}}
    .dropzone:hover,.dropzone.dragover{{border-color:var(--c-primary);background:var(--c-primary-soft)}}
    .dz-icon{{
      width:38px; height:38px; border-radius:10px;
      background:var(--c-card); color:var(--c-primary);
      border:1px solid var(--c-border);
      display:inline-flex; align-items:center; justify-content:center; flex-shrink:0;
    }}
    .dz-text{{display:flex;flex-direction:column;gap:1px;min-width:0}}
    .dropzone-title{{font-size:.84rem;font-weight:600;color:var(--c-fg)}}
    .dropzone-sub{{font-size:.74rem;color:var(--c-muted-fg)}}

    /* Mobile Card List (< 768px) */
    .mobile-list{{display:flex;flex-direction:column;padding:4px 12px 14px;gap:8px}}
    .m-card{{
      background:var(--c-card); border:1px solid var(--c-border);
      border-radius:var(--r-md); overflow:hidden;
      transition:border-color .15s;
    }}
    .m-card:hover{{border-color:var(--c-primary-border)}}
    .m-card.parent-dir .m-main{{background:var(--c-muted)}}
    .m-main{{display:flex;align-items:center;gap:10px;padding:10px 11px}}
    .m-card-link{{display:flex;align-items:center;gap:10px;flex:1;min-width:0;text-decoration:none;color:var(--c-fg);min-height:40px}}
    .item-icon-box{{
      width:34px; height:34px; border-radius:8px;
      background:var(--c-muted); border:1px solid var(--c-border);
      display:inline-flex; align-items:center; justify-content:center; flex-shrink:0;
    }}
    .m-name{{font-size:.88rem;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;display:block}}
    .m-meta{{font-size:.72rem;color:var(--c-muted-fg);margin-top:2px;display:flex;gap:6px;font-variant-numeric:tabular-nums}}
    .m-toggle{{
      background:var(--c-muted); border:1px solid var(--c-border);
      border-radius:var(--r-sm); width:38px; height:38px; min-width:38px;
      display:flex; align-items:center; justify-content:center;
      cursor:pointer; color:var(--c-muted-fg); flex-shrink:0; transition:all .15s;
    }}
    .m-toggle:hover,.m-toggle.open{{background:var(--c-primary-soft);border-color:var(--c-primary);color:var(--c-primary)}}
    .m-panel{{
      display:none; border-top:1px solid var(--c-border);
      background:var(--c-muted); padding:9px 10px; flex-wrap:wrap; gap:7px;
    }}
    .m-panel.open{{display:flex}}

    /* Desktop Data Table (>= 768px) */
    .desktop-table{{display:none;overflow-x:auto}}
    @media(min-width:768px){{.mobile-list{{display:none}}.desktop-table{{display:block}}}}
    table{{width:100%;border-collapse:collapse;font-size:.865rem;text-align:left}}
    th{{
      background:var(--c-muted); color:var(--c-muted-fg);
      font-weight:600; padding:10px 18px;
      border-top:1px solid var(--c-border); border-bottom:1px solid var(--c-border);
      font-size:.73rem; text-transform:uppercase; letter-spacing:.05em;
    }}
    td{{padding:10px 18px;border-bottom:1px solid var(--c-border);vertical-align:middle}}
    tr:last-child td{{border-bottom:none}}
    tr.parent-row td{{background:var(--c-muted);padding:9px 18px}}
    tr.file-row{{transition:background .12s ease}}
    tr.file-row:hover td{{background:var(--c-muted)}}
    .item-link{{
      display:inline-flex; align-items:center; gap:11px;
      color:var(--c-fg); text-decoration:none; font-weight:500;
      word-break:break-word; transition:color .14s;
    }}
    .item-link:hover{{color:var(--c-primary)}}
    .item-link:hover .item-icon-box{{border-color:var(--c-primary-border);background:var(--c-primary-soft)}}
    .muted-cell{{color:var(--c-muted-fg);white-space:nowrap;font-size:.8rem}}
    .mono-num{{font-variant-numeric:tabular-nums}}
    .row-actions{{display:flex;gap:6px;justify-content:flex-end;flex-wrap:nowrap}}

    /* Action Buttons */
    .btn-action{{
      display:inline-flex; align-items:center; gap:5px;
      padding:5px 11px; min-height:36px;
      border-radius:var(--r-sm); border:1px solid var(--c-border);
      background:var(--c-card); color:var(--c-fg);
      font-size:.78rem; font-weight:600; font-family:inherit;
      transition:all .15s ease; cursor:pointer; text-decoration:none;
      white-space:nowrap; flex-shrink:0;
    }}
    .btn-action:hover{{background:var(--c-muted);border-color:var(--c-primary);color:var(--c-primary)}}
    .btn-action.btn-action-primary{{
      color:var(--c-primary); border-color:var(--c-primary-border);
      background:var(--c-primary-soft);
    }}
    .btn-action.btn-action-primary:hover{{
      background:var(--c-primary); color:#FFFFFF; border-color:var(--c-primary);
    }}
    .btn-action.btn-action-danger{{color:var(--c-danger)}}
    .btn-action.btn-action-danger:hover{{
      background:var(--c-danger); color:#FFFFFF; border-color:var(--c-danger);
    }}
    .btn-action-icon-only{{padding:0;width:36px;height:36px;min-width:36px;min-height:36px;justify-content:center}}
    .empty-state{{padding:44px 16px;text-align:center;color:var(--c-muted-fg);font-size:.88rem}}

    /* Floating Transfer Progress Widget */
    .ops-widget{{
      position:fixed; bottom:18px; right:18px; width:390px; max-width:calc(100vw - 28px);
      background:var(--c-card); border:1px solid var(--c-border); border-radius:var(--r-md);
      box-shadow:var(--shadow-lg); z-index:9000; overflow:hidden;
      display:none; flex-direction:column;
    }}
    .ops-widget.active{{display:flex}}
    .ops-header{{
      background:var(--c-muted); padding:11px 15px; border-bottom:1px solid var(--c-border);
      display:flex; align-items:center; justify-content:space-between;
    }}
    .ops-title{{display:flex;align-items:center;gap:8px;font-size:.85rem;font-weight:700}}
    .ops-close{{background:none;border:none;min-height:28px;width:28px;padding:0;color:var(--c-muted-fg);cursor:pointer}}
    .ops-close:hover{{background:var(--c-muted-hover);color:var(--c-fg)}}
    .ops-body{{padding:14px 15px;display:flex;flex-direction:column;gap:10px}}
    .ops-filename{{font-size:.85rem;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
    .ops-meta{{display:flex;justify-content:space-between;font-size:.76rem;color:var(--c-muted-fg);font-variant-numeric:tabular-nums}}
    .ops-bar-bg{{width:100%;height:7px;background:var(--c-muted);border-radius:99px;overflow:hidden;border:1px solid var(--c-border)}}
    .ops-bar-fill{{height:100%;width:0%;background:linear-gradient(90deg, var(--c-primary), #E89B6C);transition:width .2s ease}}
    .ops-details{{
      display:grid; grid-template-columns:1fr 1fr; gap:7px; font-size:.76rem;
      background:var(--c-muted); padding:9px 11px; border-radius:var(--r-sm);
      font-variant-numeric:tabular-nums;
    }}
    .ops-details span{{display:block}}
    .ops-cancel-btn{{
      margin-top:2px; background:none; border:1px solid var(--c-border);
      color:var(--c-danger); padding:6px 13px; font-size:.76rem; min-height:32px;
      border-radius:var(--r-sm); align-self:flex-end;
    }}
    .ops-cancel-btn:hover{{background:var(--c-danger-soft);border-color:var(--c-danger)}}

    /* Toast */
    .toast{{
      position:fixed; bottom:calc(env(safe-area-inset-bottom,14px) + 14px); left:14px;
      max-width:350px; padding:11px 16px; border-radius:var(--r-md);
      background:var(--c-toast-bg); color:var(--c-toast-fg);
      border:1px solid var(--c-border);
      font-size:.84rem; font-weight:500; box-shadow:var(--shadow-lg); z-index:9999;
      transform:translateY(120%); opacity:0; transition:transform .22s ease,opacity .22s;
      display:flex; align-items:center; gap:9px;
    }}
    .toast.show{{transform:translateY(0);opacity:1}}

    /* Modals */
    .modal-bg{{
      display:none; position:fixed; inset:0;
      background:rgba(15, 14, 13, 0.62); backdrop-filter:blur(3px);
      z-index:9500; align-items:center; justify-content:center; padding:16px;
    }}
    .modal-bg.active{{display:flex}}
    .modal{{
      background:var(--c-card); border:1px solid var(--c-border);
      border-radius:var(--r-lg); width:100%; max-width:440px; padding:22px;
      box-shadow:var(--shadow-lg);
    }}
    .modal-title{{font-size:1.08rem;font-weight:700;margin-bottom:14px}}
    .modal-footer{{display:flex;justify-content:flex-end;gap:9px;margin-top:18px}}
    @media(max-width:479px){{.modal-footer button{{flex:1;justify-content:center}}}}
    .prop-list{{display:flex;flex-direction:column;gap:10px;margin-bottom:16px}}
    .prop-row{{display:flex;align-items:flex-start;justify-content:space-between;gap:12px;padding-bottom:9px;border-bottom:1px solid var(--c-border);font-size:.83rem}}
    .prop-row:last-child{{border-bottom:none;padding-bottom:0}}
    .prop-label{{color:var(--c-muted-fg);font-weight:500;flex-shrink:0;width:110px}}
    .prop-value{{font-weight:600;word-break:break-all;text-align:right;font-variant-numeric:tabular-nums}}
  </style>
</head>
<body>
<div class="wrap">
  <header>
    <div class="header-top-row">
      <div class="logo-area">
        <div class="logo-badge">{ICON_LOGO}</div>
        <div class="logo-titles">
          <h1>LAN File Explorer <span class="engine-tag">RUST</span></h1>
          <div class="logo-meta">{ICON_SERVER}<span>{os_info_esc}</span></div>
        </div>
      </div>
    </div>
    <div class="header-right">
      <div class="account-cluster">
        <div class="user-pill">
          {ICON_USER}
          <span>{user_esc}</span>
          <span class="role-badge">{role_esc}</span>
        </div>
        <button type="button" class="btn btn-icon-sq cursor-pointer" onclick="cycleTheme()" title="Ganti Tema Terang/Gelap" aria-label="Ganti Tema">
          <span id="themeIcon">{ICON_MOON}</span>
        </button>
        <form method="POST" action="/logout" style="margin:0">
          <button type="submit" class="btn btn-secondary btn-sm cursor-pointer" title="Keluar">
            {ICON_LOGOUT} <span>Keluar</span>
          </button>
        </form>
      </div>
      {write_header_btns}
    </div>
  </header>

  <div id="clipboardBar" class="clipboard-bar">
    <div class="clipboard-info">
      <span style="color:var(--c-primary);display:flex" id="clipIcon">{ICON_COPY}</span>
      <span class="clipboard-text" id="clipboardText">1 item di clipboard</span>
    </div>
    <div class="clipboard-actions">
      {paste_btn}
      <button type="button" class="btn btn-secondary btn-sm cursor-pointer" onclick="clearClipboard()">
        {ICON_X} <span>Batal</span>
      </button>
    </div>
  </div>

  <div class="main-card">
    <div class="toolbar-top">
      <div class="breadcrumb-row">
        <div class="breadcrumb">{breadcrumb_html}</div>
        <span class="stats-pill">{folder_count} folder · {file_count} file</span>
      </div>
      <div class="search-wrap">
        <div class="search-icon">{ICON_SEARCH}</div>
        <input type="text" class="search-input" id="searchInput" placeholder="Cari file atau folder…" oninput="filterList()">
      </div>
    </div>
    {dropzone_html}
    <div class="mobile-list" id="mobileList">
      {mobile_parent}
      {mobile_empty}
      {mobile_cards}
    </div>
    <div class="desktop-table">
      <table>
        <thead><tr>
          <th>Nama</th><th style="width:115px">Ukuran</th>
          <th style="width:155px">Diubah</th><th style="width:340px;text-align:right">Aksi File</th>
        </tr></thead>
        <tbody>
          {desktop_parent}
          {desktop_empty}
          {desktop_rows}
        </tbody>
      </table>
    </div>
  </div>
</div>

<div id="folderModal" class="modal-bg">
  <div class="modal">
    <h2 class="modal-title">Buat Folder Baru</h2>
    <div style="margin-bottom:14px">
      <label for="newFolderName">Nama Folder</label>
      <input type="text" id="newFolderName" placeholder="Contoh: Dokumen Kerja" onkeydown="if(event.key==='Enter')submitFolder()">
    </div>
    <div class="modal-footer">
      <button type="button" class="btn btn-secondary cursor-pointer" onclick="closeFolderModal()">Batal</button>
      <button type="button" class="btn cursor-pointer" onclick="submitFolder()">Buat</button>
    </div>
  </div>
</div>

<div id="propModal" class="modal-bg">
  <div class="modal">
    <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:14px">
      <h2 class="modal-title" style="margin-bottom:0">Informasi Properti</h2>
      <button type="button" class="ops-close cursor-pointer" onclick="closeProperties()">{ICON_X}</button>
    </div>
    <div class="prop-list">
      <div class="prop-row"><span class="prop-label">Nama</span><span class="prop-value" id="propName">-</span></div>
      <div class="prop-row"><span class="prop-label">Tipe</span><span class="prop-value" id="propType">-</span></div>
      <div class="prop-row"><span class="prop-label">Lokasi Path</span><span class="prop-value" id="propPath">-</span></div>
      <div class="prop-row"><span class="prop-label">Ukuran</span><span class="prop-value" id="propSize">-</span></div>
      <div class="prop-row"><span class="prop-label">Ukuran Byte</span><span class="prop-value" id="propBytes">-</span></div>
      <div class="prop-row"><span class="prop-label">Terakhir Diubah</span><span class="prop-value" id="propDate">-</span></div>
    </div>
    <div class="modal-footer">
      <button type="button" class="btn btn-secondary cursor-pointer" onclick="closeProperties()">Tutup</button>
    </div>
  </div>
</div>

<div id="opsWidget" class="ops-widget" role="dialog" aria-label="Status Operasi File">
  <div class="ops-header">
    <div class="ops-title">
      <span style="color:var(--c-primary);display:flex">{ICON_ACTIVITY}</span>
      <span id="opsHeaderTitle">Operasi File</span>
    </div>
    <button type="button" class="ops-close cursor-pointer" onclick="hideOpsWidget()" title="Tutup">{ICON_X}</button>
  </div>
  <div class="ops-body">
    <div class="ops-filename" id="opsFileName">Nama File</div>
    <div class="ops-meta">
      <span id="opsStatusText">Memproses…</span>
      <strong id="opsPercentText">0%</strong>
    </div>
    <div class="ops-bar-bg"><div id="opsBarFill" class="ops-bar-fill"></div></div>
    <div class="ops-details">
      <div><span style="color:var(--c-muted-fg)">Ukuran:</span> <strong id="opsSizeText">0 MB / 0 MB</strong></div>
      <div><span style="color:var(--c-muted-fg)">Kecepatan:</span> <strong id="opsSpeedText">0 MB/s</strong></div>
      <div><span style="color:var(--c-muted-fg)">Rata-rata:</span> <strong id="opsAvgSpeedText">0 MB/s</strong></div>
      <div><span style="color:var(--c-muted-fg)">Estimasi Sisa:</span> <strong id="opsEtaText">--:--</strong></div>
    </div>
    <button type="button" id="opsCancelBtn" class="ops-cancel-btn cursor-pointer" onclick="cancelCurrentJob()">Batalkan Operasi</button>
  </div>
</div>

<div id="toast" class="toast"></div>

<script>
  const currentPath = {current_path_json};
  let activeJobId = null;
  let jobPollInterval = null;

  function syncThemeIcon() {{
    const isDark = document.documentElement.getAttribute('data-theme') === 'dark' ||
      (!document.documentElement.getAttribute('data-theme') && window.matchMedia('(prefers-color-scheme: dark)').matches);
    const el = document.getElementById('themeIcon');
    if (el) el.innerHTML = isDark ? {sun_icon_json} : {moon_icon_json};
  }}

  function cycleTheme() {{
    const isDark = document.documentElement.getAttribute('data-theme') === 'dark' ||
      (!document.documentElement.getAttribute('data-theme') && window.matchMedia('(prefers-color-scheme: dark)').matches);
    const next = isDark ? 'light' : 'dark';
    document.documentElement.setAttribute('data-theme', next);
    try {{ localStorage.setItem('lokal_theme', next); }} catch (e) {{}}
    syncThemeIcon();
  }}

  function toast(msg) {{
    const t = document.getElementById('toast');
    t.textContent = msg;
    t.classList.add('show');
    setTimeout(() => t.classList.remove('show'), 3500);
  }}

  function filterList() {{
    const v = document.getElementById('searchInput').value.toLowerCase();
    document.querySelectorAll('.file-row').forEach(r => r.style.display = r.dataset.name.includes(v) ? '' : 'none');
    document.querySelectorAll('.file-card').forEach(c => c.style.display = c.dataset.name.includes(v) ? '' : 'none');
  }}

  function toggleMPanel(id, btn) {{
    const panel = document.getElementById(id);
    if (!panel) return;
    const isOpen = panel.classList.contains('open');
    document.querySelectorAll('.m-panel.open').forEach(p => {{
      if (p.id !== id) {{
        p.classList.remove('open');
        const prevBtn = p.closest('.m-card')?.querySelector('.m-toggle');
        if (prevBtn) prevBtn.classList.remove('open');
      }}
    }});
    panel.classList.toggle('open', !isOpen);
    btn.classList.toggle('open', !isOpen);
  }}

  function showProperties(name, relPath, sizeFormatted, rawBytes, mtime, isDir) {{
    document.getElementById('propName').textContent = name;
    document.getElementById('propType').textContent = isDir ? 'Folder Direktori' : (name.split('.').pop().toUpperCase() + ' File');
    document.getElementById('propPath').textContent = '/' + relPath;
    document.getElementById('propSize').textContent = sizeFormatted;
    document.getElementById('propBytes').textContent = isDir ? '--' : (Number(rawBytes).toLocaleString('id-ID') + ' bytes');
    document.getElementById('propDate').textContent = mtime;
    document.getElementById('propModal').classList.add('active');
    try {{
      fetch('/?action=log_info&item=' + encodeURIComponent(relPath || name), {{ method: 'GET' }}).catch(() => {{}});
    }} catch {{}}
  }}

  function closeProperties() {{
    document.getElementById('propModal').classList.remove('active');
  }}

  window.addEventListener('keydown', e => {{
    if (e.altKey && e.key === 'Enter') {{
      e.preventDefault();
      const firstBtn = document.querySelector('.file-row:not([style*="display: none"]) .btn-action-icon-only');
      if (firstBtn) firstBtn.click();
    }}
  }});

  function updateClipboardUI() {{
    const clip = JSON.parse(localStorage.getItem('lokal_clipboard') || 'null');
    const bar = document.getElementById('clipboardBar');
    if (!bar) return;
    if (clip && clip.path) {{
      bar.classList.add('active');
      document.getElementById('clipboardText').textContent =
        (clip.type === 'move' ? 'Pindahkan (Cut): ' : 'Salin (Copy): ') + clip.name;
      document.getElementById('clipIcon').innerHTML = clip.type === 'move' ? {cut_icon_json} : {copy_icon_json};
    }} else {{
      bar.classList.remove('active');
    }}
  }}

  function setClipboard(itemPath, itemName, type) {{
    localStorage.setItem('lokal_clipboard', JSON.stringify({{ path: itemPath, name: itemName, type }}));
    updateClipboardUI();
    toast(type === 'move' ? 'Item siap dipindahkan' : 'Item disalin ke clipboard');
  }}

  function clearClipboard() {{
    localStorage.removeItem('lokal_clipboard');
    updateClipboardUI();
    toast('Clipboard dikosongkan');
  }}

  function executePaste() {{
    const clip = JSON.parse(localStorage.getItem('lokal_clipboard') || 'null');
    if (!clip || !clip.path) return;

    fetch('/?action=paste', {{
      method: 'POST',
      headers: {{ 'Content-Type': 'application/json' }},
      body: JSON.stringify({{
        sourcePath: clip.path,
        targetDir: currentPath,
        operation: clip.type
      }})
    }})
    .then(r => r.json())
    .then(res => {{
      if (res.success) {{
        if (clip.type === 'move') clearClipboard();
        if (res.jobId) {{
          trackJob(res.jobId, clip.name, clip.type === 'move' ? 'Memindahkan File' : 'Menyalin File');
        }} else {{
          toast('Operasi selesai!');
          location.reload();
        }}
      }} else {{
        alert('Gagal: ' + (res.error || 'Terjadi kesalahan'));
      }}
    }})
    .catch(err => alert('Error: ' + err.message));
  }}

  function showOpsWidget() {{ document.getElementById('opsWidget').classList.add('active'); }}
  function hideOpsWidget() {{ document.getElementById('opsWidget').classList.remove('active'); }}

  function formatBytes(bytes) {{
    if (!bytes || bytes === 0 || isNaN(bytes)) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
  }}

  function formatTime(seconds) {{
    if (!isFinite(seconds) || seconds <= 0) return 'Selesai';
    const mins = Math.floor(seconds / 60);
    const secs = Math.floor(seconds % 60);
    return (mins < 10 ? '0' : '') + mins + ':' + (secs < 10 ? '0' : '') + secs;
  }}

  function trackJob(jobId, fileName, title) {{
    activeJobId = jobId;
    localStorage.setItem('lokal_active_job', JSON.stringify({{ jobId, fileName, title }}));
    document.getElementById('opsHeaderTitle').textContent = title || 'Operasi File';
    document.getElementById('opsFileName').textContent = fileName;
    showOpsWidget();
    if (jobPollInterval) clearInterval(jobPollInterval);
    jobPollInterval = setInterval(pollJobStatus, 400);
    pollJobStatus();
  }}

  function pollJobStatus() {{
    if (!activeJobId) return;
    fetch('/?action=job_status&id=' + encodeURIComponent(activeJobId))
      .then(r => r.json())
      .then(job => {{
        if (!job || !job.id) {{
          clearInterval(jobPollInterval);
          localStorage.removeItem('lokal_active_job');
          hideOpsWidget();
          return;
        }}
        const pct = Math.min(100, Math.round((job.processedBytes / (job.totalBytes || 1)) * 100));
        document.getElementById('opsBarFill').style.width = pct + '%';
        document.getElementById('opsPercentText').textContent = pct + '%';
        document.getElementById('opsSizeText').textContent = formatBytes(job.processedBytes) + ' / ' + formatBytes(job.totalBytes);
        document.getElementById('opsSpeedText').textContent = formatBytes(job.speedBps) + '/s';
        document.getElementById('opsAvgSpeedText').textContent = formatBytes(job.avgSpeedBps) + '/s';
        const remainingBytes = Math.max(0, job.totalBytes - job.processedBytes);
        const etaSec = job.avgSpeedBps > 0 ? (remainingBytes / job.avgSpeedBps) : 0;
        document.getElementById('opsEtaText').textContent = formatTime(etaSec);

        if (job.status === 'completed') {{
          clearInterval(jobPollInterval);
          localStorage.removeItem('lokal_active_job');
          document.getElementById('opsStatusText').textContent = 'Selesai!';
          document.getElementById('opsBarFill').style.width = '100%';
          document.getElementById('opsPercentText').textContent = '100%';
          toast('Operasi berhasil diselesaikan!');
          setTimeout(() => {{ hideOpsWidget(); location.reload(); }}, 1200);
        }} else if (job.status === 'error') {{
          clearInterval(jobPollInterval);
          localStorage.removeItem('lokal_active_job');
          document.getElementById('opsStatusText').textContent = 'Gagal: ' + (job.error || 'Error');
          toast('Operasi gagal: ' + (job.error || 'Terjadi kesalahan'));
        }} else if (job.status === 'canceled') {{
          clearInterval(jobPollInterval);
          localStorage.removeItem('lokal_active_job');
          document.getElementById('opsStatusText').textContent = 'Dibatalkan';
          toast('Operasi dibatalkan');
          setTimeout(hideOpsWidget, 1500);
        }} else {{
          document.getElementById('opsStatusText').textContent = 'Sedang berjalan…';
        }}
      }})
      .catch(() => {{}});
  }}

  function cancelCurrentJob() {{
    if (!activeJobId) return;
    fetch('/?action=cancel_job&id=' + encodeURIComponent(activeJobId), {{ method: 'POST' }})
      .then(r => r.json())
      .then(() => toast('Membatalkan proses…'));
  }}

  window.addEventListener('DOMContentLoaded', () => {{
    syncThemeIcon();
    updateClipboardUI();
    const savedJob = JSON.parse(localStorage.getItem('lokal_active_job') || 'null');
    if (savedJob && savedJob.jobId) {{
      trackJob(savedJob.jobId, savedJob.fileName, savedJob.title);
    }}
  }});
  {write_js}
</script>
</body>
</html>"#,
        os_info_esc = escape_html(os_info),
        user_esc = escape_html(current_user),
        role_esc = escape_html(role_label),
    )
}

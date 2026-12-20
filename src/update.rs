//! Система обновлений Axel Keys: проверка, загрузка, проверка SHA-256 и
//! установка новой версии (helper-процесс, который подменяет exe после выхода).
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const LATEST_JSON_URL: &str =
    "https://github.com/ARTEMKOPIK/axel-keys/releases/latest/download/latest.json";
pub const LATEST_API_URL: &str =
    "https://api.github.com/repos/ARTEMKOPIK/axel-keys/releases/latest";
const UA: &str = "AxelKeys-Updater";
const EXE_NAME: &str = "AxelKeys.exe";

#[derive(Clone, Debug, PartialEq)]
pub struct ReleaseInfo {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
    pub notes: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Downloading(f32),
    Ready { version: String, path: PathBuf },
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct State {
    pub status: Status,
    pub last_check: Option<i64>,
    pub auto_update: bool,
    pub available: Option<String>,
    pub notes: String,
}

impl Default for State {
    fn default() -> Self {
        Self { status: Status::Idle, last_check: None, auto_update: true, available: None, notes: String::new() }
    }
}

impl State {
    /// Версия, которая уже доступна (есть обновление, качается или готова к установке).
    pub fn update_version(&self) -> Option<String> {
        match &self.status {
            Status::Available(i) => Some(i.version.clone()),
            Status::Ready { version, .. } => Some(version.clone()),
            Status::Downloading(_) => self.available.clone(),
            _ => None,
        }
    }
    pub fn has_update(&self) -> bool {
        matches!(
            self.status,
            Status::Available(_) | Status::Downloading(_) | Status::Ready { .. }
        )
    }
}

// ---------------------------------------------------------------------------
// Пути
// ---------------------------------------------------------------------------

fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn data_dir() -> PathBuf {
    if let Some(v) = std::env::var_os("LOCALAPPDATA") {
        if !cfg!(target_os = "linux") {
            return PathBuf::from(v).join("AxelKeys");
        }
    }
    if let Some(v) = std::env::var_os("XDG_DATA_HOME") {
        if !v.is_empty() {
            return PathBuf::from(v).join("AxelKeys");
        }
    }
    home_dir().join(".local").join("share").join("AxelKeys")
}

pub fn config_dir() -> PathBuf {
    if let Some(v) = std::env::var_os("APPDATA") {
        if !cfg!(target_os = "linux") {
            return PathBuf::from(v).join("AxelKeys");
        }
    }
    if let Some(v) = std::env::var_os("XDG_CONFIG_HOME") {
        if !v.is_empty() {
            return PathBuf::from(v).join("AxelKeys");
        }
    }
    home_dir().join(".config").join("AxelKeys")
}

pub fn updates_dir() -> PathBuf {
    data_dir().join("updates")
}

pub fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

// ---------------------------------------------------------------------------
// Настройки
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Settings {
    pub auto_update: bool,
    pub last_check: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Self { auto_update: true, last_check: 0 }
    }
}

pub fn load_settings() -> Settings {
    let mut s = Settings::default();
    if let Ok(text) = fs::read_to_string(settings_path()) {
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            if let Some(b) = v["auto_update"].as_bool() {
                s.auto_update = b;
            }
            if let Some(n) = v["last_check"].as_i64() {
                s.last_check = n;
            }
        }
    }
    s
}

pub fn save_settings(s: &Settings) {
    let _ = fs::create_dir_all(config_dir());
    let v = serde_json::json!({
        "auto_update": s.auto_update,
        "last_check": s.last_check,
    });
    if let Ok(text) = serde_json::to_string_pretty(&v) {
        let _ = fs::write(settings_path(), text);
    }
}

// ---------------------------------------------------------------------------
// Версии и разбор метаданных
// ---------------------------------------------------------------------------

pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    if s.is_empty() {
        return None;
    }
    let mut out = [0u64; 3];
    let mut n = 0usize;
    for (i, part) in s.split('.').take(3).enumerate() {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            return None;
        }
        out[i] = digits.parse().ok()?;
        n += 1;
    }
    if n == 0 {
        return None;
    }
    Some((out[0], out[1], out[2]))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

pub fn parse_latest_json(body: &str) -> Result<ReleaseInfo, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("некорректный latest.json: {e}"))?;
    let version = v["version"]
        .as_str()
        .or_else(|| v["tag"].as_str())
        .ok_or_else(|| "в latest.json нет версии".to_string())?
        .trim_start_matches(['v', 'V'])
        .to_string();
    if parse_version(&version).is_none() {
        return Err(format!("непонятная версия в latest.json: {version}"));
    }
    let url = v["url"].as_str().unwrap_or("").to_string();
    let sha256 = v["sha256"].as_str().unwrap_or("").to_ascii_lowercase();
    let size = v["size"].as_u64().unwrap_or(0);
    let notes = v["notes"].as_str().unwrap_or("").to_string();
    Ok(ReleaseInfo { version, url, sha256, size, notes })
}

pub fn parse_api_release(body: &str) -> Result<ReleaseInfo, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("некорректный ответ GitHub API: {e}"))?;
    let version = v["tag_name"]
        .as_str()
        .ok_or_else(|| "в ответе GitHub API нет tag_name".to_string())?
        .trim_start_matches(['v', 'V'])
        .to_string();
    let assets = v["assets"].as_array().ok_or_else(|| "в релизе нет файлов".to_string())?;
    let asset = assets
        .iter()
        .find(|a| {
            a["name"]
                .as_str()
                .map(|n| n.eq_ignore_ascii_case(EXE_NAME))
                .unwrap_or(false)
        })
        .ok_or_else(|| format!("в релизе нет {EXE_NAME}"))?;
    let url = asset["browser_download_url"].as_str().unwrap_or("").to_string();
    let size = asset["size"].as_u64().unwrap_or(0);
    let sha256 = asset["digest"]
        .as_str()
        .map(|d| d.trim_start_matches("sha256:").to_ascii_lowercase())
        .unwrap_or_default();
    let notes = v["body"].as_str().unwrap_or("").to_string();
    Ok(ReleaseInfo { version, url, sha256, size, notes })
}

fn http_get(url: &str) -> Result<String, String> {
    let resp = ureq::get(url)
        .set("User-Agent", UA)
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| format!("{e}"))?;
    resp.into_string().map_err(|e| format!("{e}"))
}

/// Спрашивает у GitHub последнюю версию: сначала latest.json из релиза,
/// если его нет — GitHub API.
pub fn fetch_latest() -> Result<ReleaseInfo, String> {
    match http_get(LATEST_JSON_URL).and_then(|b| parse_latest_json(&b)) {
        Ok(info) => Ok(info),
        Err(e1) => http_get(LATEST_API_URL)
            .and_then(|b| parse_api_release(&b))
            .map_err(|e2| format!("{e1}; резервный запрос: {e2}")),
    }
}

// ---------------------------------------------------------------------------
// SHA-256 и загрузка
// ---------------------------------------------------------------------------

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    let out = h.finalize();
    let mut s = String::with_capacity(out.len() * 2);
    for b in out {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Скачивает exe обновления в каталог данных и сверяет SHA-256.
pub fn download(info: &ReleaseInfo, mut progress: impl FnMut(f32)) -> Result<PathBuf, String> {
    if info.url.is_empty() {
        return Err("в метаданных нет ссылки на exe".to_string());
    }
    let dir = updates_dir().join(&info.version);
    fs::create_dir_all(&dir).map_err(|e| format!("не удалось создать каталог: {e}"))?;
    let final_path = dir.join(EXE_NAME);
    let part_path = dir.join(format!("{EXE_NAME}.part"));
    let _ = fs::remove_file(&part_path);

    let resp = ureq::get(&info.url)
        .set("User-Agent", UA)
        .timeout(Duration::from_secs(120))
        .call()
        .map_err(|e| format!("не удалось скачать обновление: {e}"))?;
    let total = resp
        .header("Content-Length")
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(info.size);

    let mut reader = resp.into_reader();
    let mut file = fs::File::create(&part_path).map_err(|e| format!("не удалось записать файл: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut done: u64 = 0;
    let mut last = 0.0f32;
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("обрыв загрузки: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("ошибка записи: {e}"))?;
        hasher.update(&buf[..n]);
        done += n as u64;
        if total > 0 {
            let p = (done as f32 / total as f32).clamp(0.0, 1.0);
            if p - last >= 0.01 || p >= 1.0 {
                last = p;
                progress(p);
            }
        }
    }
    file.flush().ok();
    drop(file);

    let got: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if !info.sha256.is_empty() && !got.eq_ignore_ascii_case(&info.sha256) {
        let _ = fs::remove_file(&part_path);
        return Err("SHA-256 скачанного файла не совпадает".to_string());
    }
    fs::rename(&part_path, &final_path).map_err(|e| format!("не удалось переименовать файл: {e}"))?;
    Ok(final_path)
}

// ---------------------------------------------------------------------------
// Установка: helper-процесс
// ---------------------------------------------------------------------------

/// Запускает копию себя в режиме `--apply-update`, которая подменит exe после
/// выхода основного процесса. После вызова приложение должно закрыться.
pub fn spawn_apply_helper(new_exe: &Path) -> Result<(), String> {
    let cur = std::env::current_exe().map_err(|e| format!("не найден путь к exe: {e}"))?;
    std::process::Command::new(&cur)
        .arg("--apply-update")
        .arg(std::process::id().to_string())
        .arg(new_exe)
        .spawn()
        .map_err(|e| format!("не удалось запустить установщик: {e}"))?;
    Ok(())
}

fn process_alive(pid: u32) -> bool {
    #[cfg(target_os = "linux")]
    {
        Path::new(&format!("/proc/{pid}")).exists()
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        let _ = pid;
        true
    }
    #[cfg(windows)]
    {
        // На Windows надёжный признак выхода — возможность переименовать
        // запущенный exe, поэтому здесь всегда «жив».
        let _ = pid;
        true
    }
}

fn old_path(cur: &Path) -> PathBuf {
    let name = cur
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "AxelKeys.exe".to_string());
    cur.with_file_name(format!("{name}.old"))
}

/// Режим `--apply-update <pid> <new_exe>`: ждёт выхода процесса `pid`,
/// подменяет текущий exe скачанным и запускает обновлённую версию.
pub fn run_apply_helper(pid: u32, new_exe: &Path) -> i32 {
    let cur = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("apply-update: current_exe: {e}");
            return 1;
        }
    };
    if !new_exe.exists() {
        eprintln!("apply-update: файл обновления не найден: {}", new_exe.display());
        return 1;
    }
    let old = old_path(&cur);

    let mut renamed = false;
    for _ in 0..240 {
        let _ = fs::remove_file(&old);
        if fs::rename(&cur, &old).is_ok() {
            renamed = true;
            break;
        }
        if !process_alive(pid) {
            // процесс уже вышел, даём ОС ещё пару попыток освободить файл
            std::thread::sleep(Duration::from_millis(300));
        } else {
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    if !renamed {
        eprintln!("apply-update: не удалось заменить exe (файл занят)");
        return 1;
    }

    let placed = fs::rename(new_exe, &cur).or_else(|_| {
        fs::copy(new_exe, &cur)
            .map(|_| ())
            .and_then(|_| fs::remove_file(new_exe))
    });
    if let Err(e) = placed {
        eprintln!("apply-update: не удалось положить новый exe: {e}");
        let _ = fs::rename(&old, &cur);
        return 1;
    }

    if let Err(e) = std::process::Command::new(&cur).spawn() {
        eprintln!("apply-update: не удалось запустить обновлённую версию: {e}");
    }
    let _ = fs::remove_file(&old);
    0
}

/// Удаляет оставшийся после обновления `<exe>.old`.
pub fn cleanup_old_exe() {
    if let Ok(cur) = std::env::current_exe() {
        let _ = fs::remove_file(old_path(&cur));
    }
}

// ---------------------------------------------------------------------------
// Фоновый цикл и обновление состояния
// ---------------------------------------------------------------------------

pub struct Updater {
    state: Arc<Mutex<State>>,
    started: bool,
}

impl Updater {
    pub fn new() -> Self {
        let s = load_settings();
        let state = State {
            status: Status::Idle,
            last_check: if s.last_check > 0 { Some(s.last_check) } else { None },
            auto_update: s.auto_update,
            available: None,
            notes: String::new(),
        };
        Self { state: Arc::new(Mutex::new(state)), started: false }
    }

    pub fn snapshot(&self) -> State {
        self.state.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn check_now(&self, ctx: &eframe::egui::Context) {
        let st = self.state.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || check_and_download(&st, &ctx));
    }

    pub fn set_auto_update(&self, on: bool) {
        if let Ok(mut g) = self.state.lock() {
            g.auto_update = on;
            save_settings(&Settings { auto_update: on, last_check: g.last_check.unwrap_or(0) });
        }
    }

    /// Запускает фоновый цикл: первая проверка через 5 секунд, затем раз в 6 часов.
    pub fn start(&mut self, ctx: &eframe::egui::Context) {
        if self.started {
            return;
        }
        self.started = true;
        let st = self.state.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(5));
            loop {
                let auto = st.lock().map(|g| g.auto_update).unwrap_or(false);
                if auto {
                    check_and_download(&st, &ctx);
                }
                for _ in 0..(6u64 * 3600) {
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
        });
    }
}

pub fn now_ts() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn set_status(state: &Arc<Mutex<State>>, ctx: &eframe::egui::Context, status: Status) {
    if let Ok(mut g) = state.lock() {
        g.status = status;
    }
    ctx.request_repaint();
}

fn check_and_download(state: &Arc<Mutex<State>>, ctx: &eframe::egui::Context) {
    set_status(state, ctx, Status::Checking);
    match fetch_latest() {
        Err(e) => {
            if let Ok(mut g) = state.lock() {
                g.last_check = Some(now_ts());
            }
            set_status(state, ctx, Status::Failed(e));
        }
        Ok(info) => {
            {
                if let Ok(mut g) = state.lock() {
                    g.last_check = Some(now_ts());
                    let auto = g.auto_update;
                    let _ = auto;
                }
            }
            if let Ok(g) = state.lock() {
                save_settings(&Settings {
                    auto_update: g.auto_update,
                    last_check: g.last_check.unwrap_or(0),
                });
            }
            if !is_newer(&info.version, CURRENT_VERSION) {
                set_status(state, ctx, Status::UpToDate);
                return;
            }
            if let Ok(mut g) = state.lock() {
                g.available = Some(info.version.clone());
                g.notes = info.notes.clone();
            }
            set_status(state, ctx, Status::Available(info.clone()));
            let st_dl = state.clone();
            let ctx_dl = ctx.clone();
            let res = download(&info, |p| {
                set_status(&st_dl, &ctx_dl, Status::Downloading(p));
            });
            match res {
                Ok(path) => set_status(
                    state,
                    ctx,
                    Status::Ready { version: info.version.clone(), path },
                ),
                Err(e) => set_status(state, ctx, Status::Failed(e)),
            }
        }
    }
}

/// Вывод для `--check-update`.
pub fn cli_check() {
    println!("Текущая версия: {CURRENT_VERSION}");
    match fetch_latest() {
        Ok(info) => {
            if is_newer(&info.version, CURRENT_VERSION) {
                println!("Доступна версия: {} (обновление есть)", info.version);
            } else {
                println!("Последняя версия: {} (обновлений нет)", info.version);
            }
        }
        Err(e) => println!("Не удалось проверить обновления: {e}"),
    }
}

// ---------------------------------------------------------------------------
// Тесты
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(is_newer("1.2.10", "1.2.9"));
        assert!(is_newer("v1.3.0", "1.2.3"));
        assert!(!is_newer("1.2.3", "1.2.3"));
        assert!(!is_newer("1.2.2", "1.2.3"));
        assert!(!is_newer("мусор", "1.2.3"));
        assert_eq!(parse_version("v1.10.0"), Some((1, 10, 0)));
        assert_eq!(parse_version("2"), Some((2, 0, 0)));
        assert_eq!(parse_version("1.2.3-beta"), Some((1, 2, 3)));
    }

    #[test]
    fn parse_latest() {
        let body = r#"{"version":"1.2.4","tag":"v1.2.4","url":"https://example.com/AxelKeys.exe","size":123,"sha256":"ABCDEF","notes":"Что нового","published_at":"2026-12-20T06:00:00Z"}"#;
        let i = parse_latest_json(body).unwrap();
        assert_eq!(i.version, "1.2.4");
        assert_eq!(i.size, 123);
        assert_eq!(i.sha256, "abcdef");
        assert_eq!(i.notes, "Что нового");
        assert!(parse_latest_json("не json").is_err());
        assert!(parse_latest_json("{}").is_err());
    }

    #[test]
    fn parse_api() {
        let body = r#"{"tag_name":"v1.5.0","body":"Список изменений","assets":[
            {"name":"latest.json","browser_download_url":"https://x/latest.json","size":10},
            {"name":"AxelKeys.exe","browser_download_url":"https://x/AxelKeys.exe","size":777,"digest":"sha256:deadbeef"}]}"#;
        let i = parse_api_release(body).unwrap();
        assert_eq!(i.version, "1.5.0");
        assert_eq!(i.url, "https://x/AxelKeys.exe");
        assert_eq!(i.size, 777);
        assert_eq!(i.sha256, "deadbeef");
        assert_eq!(i.notes, "Список изменений");
        assert!(parse_api_release(r#"{"tag_name":"v1.0.0","assets":[]}"#).is_err());
    }

    #[test]
    fn sha256_known() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn dirs_not_empty() {
        assert!(data_dir().to_string_lossy().contains("AxelKeys"));
        assert!(config_dir().to_string_lossy().contains("AxelKeys"));
        assert!(updates_dir().ends_with("updates"));
        assert!(settings_path().ends_with("settings.json"));
    }

    #[test]
    fn old_path_keeps_name() {
        let p = old_path(Path::new("/x/AxelKeys.exe"));
        assert_eq!(p, PathBuf::from("/x/AxelKeys.exe.old"));
    }
}

pub mod i18n;
use std::{
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::SyncSender,
    },
    time::{Duration, SystemTime},
};
pub const REPARSE: u32 = 0x400;
const CLOUD: u32 = 0x1000 | 0x400000 | 0x40000;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FileIdentity {
    volume: u64,
    index: [u8; 16],
}
fn file_identity(path: &Path) -> Result<FileIdentity, String> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows::Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::{
            FileIdInfo, GetFileInformationByHandle, GetFileInformationByHandleEx,
            BY_HANDLE_FILE_INFORMATION, FILE_ID_INFO,
        },
    };
    let f = fs::OpenOptions::new()
        .read(true)
        .share_mode(7)
        .custom_flags(0x00200000)
        .open(path)
        .map_err(|e| e.to_string())?;
    let handle = HANDLE(f.as_raw_handle());
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(handle, &mut info) }.map_err(|e| e.to_string())?;
    if info.nNumberOfLinks != 1 || info.dwFileAttributes & (REPARSE | CLOUD | 0x4 | 0x1 | 0x10) != 0
    {
        return Err("Файл имеет несколько жёстких ссылок или защищённые атрибуты".into());
    }
    let mut id = FILE_ID_INFO::default();
    unsafe {
        GetFileInformationByHandleEx(
            handle,
            FileIdInfo,
            (&mut id as *mut FILE_ID_INFO).cast(),
            std::mem::size_of::<FILE_ID_INFO>() as u32,
        )
    }
    .map_err(|e| e.to_string())?;
    if id.FileId.Identifier == [0; 16] {
        return Err("Не удалось определить идентификатор файла".into());
    }
    Ok(FileIdentity {
        volume: id.VolumeSerialNumber,
        index: id.FileId.Identifier,
    })
}
fn normal_local_name(path: &Path) -> bool {
    use std::path::{Component, Prefix};
    let mut parts = path.components();
    if !matches!(parts.next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_))) {
        return false;
    }
    if !matches!(parts.next(), Some(Component::RootDir)) {
        return false;
    }
    parts.all(|part| {
        matches!(part, Component::Normal(s) if {
            let v = s.to_string_lossy();
            !v.contains(':') && !v.ends_with('.') && !v.ends_with(' ')
        })
    })
}
#[derive(Clone, Debug)]
pub struct Candidate {
    pub identity: Option<FileIdentity>,
    pub path: PathBuf,
    pub bytes: u64,
    pub kind: &'static str,
    pub reason: &'static str,
    pub modified: Option<SystemTime>,
    pub accessed: Option<SystemTime>,
    pub created: Option<SystemTime>,
    pub blocked: Option<String>,
    pub checked: bool,
    pub exception: bool,
}
pub enum Event {
    File(Candidate),
    Progress(u64, u64, PathBuf),
    Discover(u64),
    Total(u64),
    Skipped(String),
    Error(String),
    Done(bool),
}
fn components(p: &Path) -> Vec<String> {
    p.components()
        .map(|x| x.as_os_str().to_string_lossy().to_lowercase())
        .collect()
}
pub fn category(p: &Path) -> &'static str {
    match p
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" | "png" | "webp" | "bmp" | "gif" | "heic" | "tiff" => "Фото",
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" => "Видео",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" => "Аудио",
        "pdf" | "docx" | "doc" | "txt" | "rtf" | "xlsx" | "xls" | "pptx" | "odt" | "csv" => {
            "Документы"
        }
        "zip" | "7z" | "rar" | "tar" | "gz" => "Архивы",
        "tmp" | "temp" | "cache" | "log" => "Временные",
        "exe" | "dll" | "sys" | "msi" | "bat" | "cmd" | "ps1" | "lnk" | "ini" | "cfg" | "dat"
        | "db" | "reg" | "scr" | "com" | "cpl" | "vbs" | "vbe" | "js" | "jse" | "wsf" | "wsh"
        | "hta" | "msc" | "ocx" | "drv" | "msp" | "appx" | "msix" | "jar" | "url" | "inf"
        | "cat" | "mui" | "psm1" | "efi" | "pyd" | "so" | "manifest" | "config" => "Компоненты",
        _ => "Прочее",
    }
}
fn under_base(p: &Path, base: &Path) -> bool {
    if !base.is_absolute() {
        return false;
    }
    let b = components(base);
    !b.is_empty() && components(p).starts_with(&b)
}
fn under(p: &Path, var: &str) -> bool {
    std::env::var_os(var).is_some_and(|base| under_base(p, Path::new(&base)))
}
fn fixed_drive(p: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows::{core::PCWSTR, Win32::Storage::FileSystem::GetDriveTypeW};
    let Some(root) = p.ancestors().last() else {
        return false;
    };
    let w: Vec<u16> = root.as_os_str().encode_wide().chain(Some(0)).collect();
    unsafe { GetDriveTypeW(PCWSTR(w.as_ptr())) == 3 }
}
const SOFT_UNKNOWN: &str = "Неизвестный тип файла";
const SOFT_HIDDEN: &str = "Скрытый пользовательский файл";
pub fn is_soft(reason: &str) -> bool {
    reason == SOFT_UNKNOWN || reason == SOFT_HIDDEN
}
pub fn selectable(c: &Candidate) -> bool {
    c.blocked.is_none() || (c.exception && c.blocked.as_deref().is_some_and(is_soft))
}
fn hard_reason(p: &Path, m: &fs::Metadata, kind: &str) -> Option<String> {
    let a = m.file_attributes();
    if a & (REPARSE | CLOUD | 0x4 | 0x1) != 0 {
        return Some("Системный, только для чтения, ссылочный или облачный файл".into());
    }
    if !m.is_file()
        || !normal_local_name(p)
        || p.parent().is_none_or(|parent| parent.parent().is_none())
    {
        return Some("Необычный файл или корень диска".into());
    }
    let parts = components(p);
    for c in &parts {
        if matches!(
            c.as_str(),
            "windows"
                | "windows.old"
                | "program files"
                | "program files (x86)"
                | "programdata"
                | "system volume information"
                | "$recycle.bin"
                | "appdata"
                | "steamapps"
                | "windowsapps"
                | "recovery"
                | "efi"
                | "boot"
                | ".git"
                | ".cargo"
                | ".rustup"
                | "dropbox"
                | "icloud drive"
                | "google drive"
        ) || c.starts_with("onedrive")
        {
            return Some(format!("Защищённая папка: {c}"));
        }
    }
    for v in [
        "WINDIR",
        "SystemRoot",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
        "ProgramData",
        "OneDrive",
        "OneDriveConsumer",
        "OneDriveCommercial",
        "LOCALAPPDATA",
        "APPDATA",
    ] {
        if under(p, v) {
            return Some(format!("Защищённая папка ({v})"));
        }
    }
    // Never allow executable, configuration or system component types.
    if kind == "Компоненты" {
        return Some("Программный или системный тип файла".into());
    }
    if !fixed_drive(p) {
        return Some("Сетевой или съёмный диск: только анализ".into());
    }
    None
}
fn blocked(p: &Path, m: &fs::Metadata, kind: &str) -> Option<String> {
    hard_reason(p, m, kind).or_else(|| {
        if m.file_attributes() & 0x2 != 0 {
            Some(SOFT_HIDDEN.into())
        } else if kind == "Прочее" {
            Some(SOFT_UNKNOWN.into())
        } else {
            None
        }
    })
}
pub fn explain_protection(reason: &str) -> &'static str {
    if is_soft(reason) {
        "Это обычный скрытый файл или неизвестный формат. В расширенных настройках можно разрешить только конкретный файл после предупреждения."
    } else {
        "Удаление запрещено: этот путь, тип или атрибуты могут означать системные, программные, синхронизируемые или небезопасные данные. Исключения для такой защиты недоступны."
    }
}
fn old(time: Option<SystemTime>, days: u64) -> bool {
    time.and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|d| d >= Duration::from_secs(days.saturating_mul(86400)))
}
pub fn classify(p: PathBuf, m: fs::Metadata, days: u64) -> Option<Candidate> {
    if !m.is_file() {
        return None;
    }
    let kind = category(&p);
    let modified = m.modified().ok();
    let accessed = m.accessed().ok();
    let parts = components(&p);
    let cache = parts.iter().any(|c| {
        matches!(
            c.as_str(),
            "cache" | "caches" | "temp" | "tmp" | "code cache" | "gpucache" | "shadercache"
        )
    });
    let reason = if cache || kind == "Временные" {
        "Кэш / временный тип"
    } else if old(modified, days) && accessed.map_or(true, |_| old(accessed, days)) {
        "Старые даты — проверить необходимость"
    } else {
        return None;
    };
    let mut protection = blocked(&p, &m, kind);
    let identity = if protection.as_deref().is_none_or(is_soft) {
        match file_identity(&p) {
            Ok(id) => Some(id),
            Err(_) => {
                protection =
                    Some("Невозможно безопасно проверить файл или есть жёсткие ссылки".into());
                None
            }
        }
    } else {
        None
    };
    Some(Candidate {
        identity,
        blocked: protection,
        path: p,
        bytes: m.len(),
        kind,
        reason,
        modified,
        accessed,
        created: m.created().ok(),
        checked: false,
        exception: false,
    })
}
fn walk_files(
    roots: &[PathBuf],
    cancel: &AtomicBool,
    mut file: impl FnMut(PathBuf, fs::Metadata) -> bool,
    mut issue: impl FnMut(bool, String),
) {
    let mut stack = roots.to_vec();
    let mut seen = std::collections::HashSet::new();
    while let Some(p) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        if !seen.insert(p.to_string_lossy().to_lowercase()) {
            continue;
        }
        let m = match fs::symlink_metadata(&p) {
            Ok(m) => m,
            Err(e) => {
                issue(false, format!("{}: {e}", p.display()));
                continue;
            }
        };
        if m.file_attributes() & (REPARSE | CLOUD) != 0 {
            issue(true, format!("{}: ссылка или облачная точка", p.display()));
            continue;
        }
        if m.is_dir() {
            if p.file_name().and_then(|x| x.to_str()).is_some_and(|s| {
                s.eq_ignore_ascii_case("$Recycle.Bin")
                    || s.eq_ignore_ascii_case("System Volume Information")
            }) {
                issue(true, format!("{}: защищённая папка", p.display()));
                continue;
            }
            match fs::read_dir(&p) {
                Ok(rd) => {
                    for e in rd {
                        if cancel.load(Ordering::Relaxed) {
                            return;
                        }
                        match e {
                            Ok(e) => stack.push(e.path()),
                            Err(e) => issue(false, format!("{}: {e}", p.display())),
                        }
                    }
                }
                Err(e) => issue(false, format!("{}: {e}", p.display())),
            }
        } else if m.is_file() && !file(p, m) {
            return;
        }
    }
}
pub fn scan(roots: Vec<PathBuf>, days: u64, cancel: &AtomicBool, tx: &SyncSender<Event>) {
    // Count first, without keeping all filenames in memory. A live filesystem can change.
    let mut total = 0u64;
    let mut tick = std::time::Instant::now();
    walk_files(
        &roots,
        cancel,
        |_, _| {
            total += 1;
            if tick.elapsed() >= Duration::from_millis(300) {
                tick = std::time::Instant::now();
                return tx.send(Event::Discover(total)).is_ok();
            }
            true
        },
        |_, _| {},
    );
    if cancel.load(Ordering::Relaxed) {
        let _ = tx.send(Event::Done(true));
        return;
    }
    if tx.send(Event::Total(total)).is_err() {
        return;
    }
    let mut scanned = 0u64;
    let mut found = 0u64;
    let mut tick = std::time::Instant::now();
    walk_files(
        &roots,
        cancel,
        |p, m| {
            scanned += 1;
            if let Some(c) = classify(p.clone(), m, days) {
                found += 1;
                if tx.send(Event::File(c)).is_err() {
                    return false;
                }
            }
            if scanned % 250 == 0 || tick.elapsed() >= Duration::from_millis(250) {
                tick = std::time::Instant::now();
                if tx.send(Event::Progress(scanned, found, p)).is_err() {
                    return false;
                }
            }
            true
        },
        |skip, e| {
            let _ = tx.send(if skip {
                Event::Skipped(e)
            } else {
                Event::Error(e)
            });
        },
    );
    let _ = tx.send(Event::Progress(scanned, found, PathBuf::new()));
    let _ = tx.send(Event::Done(cancel.load(Ordering::Relaxed)));
}
fn timestamp(t: SystemTime) -> Option<u64> {
    let delta = t.duration_since(SystemTime::UNIX_EPOCH);
    let secs = match delta {
        Ok(d) => i128::from(d.as_secs()),
        Err(e) => -i128::from(e.duration().as_secs()),
    };
    u64::try_from((secs + 11_644_473_600).checked_mul(10_000_000)?).ok()
}
pub fn date(t: Option<SystemTime>) -> String {
    use windows::Win32::{
        Foundation::{FILETIME, SYSTEMTIME},
        System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTimeEx},
    };
    let Some(ticks) = t.and_then(timestamp) else {
        return "-".into();
    };
    let ft = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut utc = SYSTEMTIME::default();
    let mut local = SYSTEMTIME::default();
    unsafe {
        if FileTimeToSystemTime(&ft, &mut utc).is_err() {
            return "-".into();
        }
        if SystemTimeToTzSpecificLocalTimeEx(None, &utc, &mut local).is_err() {
            return "-".into();
        }
    }
    format!(
        "{:02}.{:02}.{:04} {:02}:{:02}:{:02}",
        local.wDay, local.wMonth, local.wYear, local.wHour, local.wMinute, local.wSecond
    )
}
pub fn size(n: u64) -> String {
    let mut v = n as f64;
    let mut i = 0;
    let units = ["Б", "КБ", "МБ", "ГБ", "ТБ"];
    while v >= 1024.0 && i < 4 {
        v /= 1024.0;
        i += 1
    }
    format!("{v:.1} {}", units[i])
}
pub fn save_summary(
    event: &str,
    scanned: u64,
    candidates: u64,
    bytes: u64,
    errors: u64,
) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("Не найдена папка приложения")?;
    save_summary_at(dir, event, scanned, candidates, bytes, errors)
}
fn save_summary_at(
    dir: &Path,
    event: &str,
    scanned: u64,
    candidates: u64,
    bytes: u64,
    errors: u64,
) -> Result<(), String> {
    let settings = dir.join("diskward-settings.txt");
    let Ok(m) = fs::symlink_metadata(&settings) else {
        return Ok(());
    };
    if !m.is_file() || m.file_attributes() & REPARSE != 0 || m.len() > 1024 {
        return Err("Некорректный файл настроек".into());
    }
    let config = fs::read_to_string(settings).map_err(|e| e.to_string())?;
    if config.trim() != "summary-days=7" {
        return Ok(());
    }
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let log = dir.join("diskward-summary.tsv");
    let mut lines = Vec::new();
    if let Ok(m) = fs::symlink_metadata(&log) {
        if !m.is_file() || m.file_attributes() & REPARSE != 0 || m.len() > 1024 * 1024 {
            return Err("Некорректный файл сводки".into());
        }
        let old = fs::read_to_string(&log).map_err(|e| e.to_string())?;
        lines.extend(
            old.lines()
                .filter(|l| {
                    l.split('\t')
                        .next()
                        .and_then(|s| s.parse::<u64>().ok())
                        .is_some_and(|t| t <= now && now - t <= 7 * 86400)
                })
                .map(str::to_owned),
        );
    }
    if event != "startup" {
        lines.push(format!(
            "{now}\t{event}\t{scanned}\t{candidates}\t{bytes}\t{errors}"
        ));
    }
    fs::write(log, lines.join("\n") + "\n").map_err(|e| e.to_string())
}
pub fn previewable(c: &Candidate) -> bool {
    if c.blocked.is_some() || c.bytes > 20 * 1024 * 1024 {
        return false;
    }
    let Ok(m) = fs::symlink_metadata(&c.path) else {
        return false;
    };
    if m.len() != c.bytes
        || m.modified().ok() != c.modified
        || blocked(&c.path, &m, c.kind).is_some()
    {
        return false;
    }
    c.path.ancestors().all(|p| {
        fs::symlink_metadata(p).is_ok_and(|m| m.file_attributes() & (REPARSE | CLOUD) == 0)
    })
}
pub fn recycle(c: &Candidate) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::{
        core::PCWSTR,
        Win32::{
            Storage::FileSystem::GetDriveTypeW,
            System::Com::{
                CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
                COINIT_APARTMENTTHREADED,
            },
            UI::Shell::{
                FileOperation, IFileOperation, IShellItem, SHCreateItemFromParsingName,
                FOFX_EARLYFAILURE, FOFX_RECYCLEONDELETE, FOF_ALLOWUNDO, FOF_NOERRORUI, FOF_SILENT,
            },
        },
    };
    if !selectable(c) || !c.checked {
        return Err("Файл не разрешён к очистке".into());
    }
    let expected = c
        .identity
        .ok_or("Не удалось проверить идентичность файла")?;
    if !normal_local_name(&c.path) || file_identity(&c.path)? != expected {
        return Err("Файл или его путь изменился после анализа".into());
    }
    let m = fs::symlink_metadata(&c.path).map_err(|e| e.to_string())?;
    if !m.is_file()
        || m.len() != c.bytes
        || m.modified().ok() != c.modified
        || m.created().ok() != c.created
    {
        return Err("Файл изменился после анализа".into());
    }
    for ancestor in c.path.ancestors() {
        let mm = fs::symlink_metadata(ancestor).map_err(|e| e.to_string())?;
        if mm.file_attributes() & (REPARSE | CLOUD) != 0 {
            return Err("Исходный путь содержит ссылку или облачную точку".into());
        }
    }
    let real = fs::canonicalize(&c.path).map_err(|e| e.to_string())?;
    let raw = real.to_string_lossy();
    let plain = raw
        .strip_prefix(r"\\?\")
        .ok_or("Не удалось проверить локальный путь")?;
    if plain.starts_with("UNC\\") || plain.as_bytes().get(1) != Some(&b':') {
        return Err("Сетевой или специальный путь".into());
    }
    let canonical = PathBuf::from(plain);
    let original =
        fs::canonicalize(c.path.parent().ok_or("Нет родителя")?).map_err(|e| e.to_string())?;
    if !real.starts_with(original) {
        return Err("Изменился путь".into());
    }
    // Independent gate: never trust the UI eligibility flag or stale classification.
    for path in [&c.path, &canonical] {
        if let Some(r) = hard_reason(path, &m, category(path)) {
            return Err(r);
        }
        if let Some(r) = blocked(path, &m, category(path)) {
            if !c.exception || !is_soft(&r) {
                return Err(r);
            }
        }
    }
    // Re-check the current metadata at the resolved path.
    let current = fs::symlink_metadata(&canonical).map_err(|e| e.to_string())?;
    if current.len() != c.bytes
        || current.modified().ok() != c.modified
        || current.created().ok() != c.created
    {
        return Err("Файл изменился после анализа".into());
    }
    if let Some(r) = hard_reason(&canonical, &current, category(&canonical)) {
        return Err(r);
    }
    for ancestor in canonical.ancestors() {
        let mm = fs::symlink_metadata(ancestor).map_err(|e| e.to_string())?;
        if mm.file_attributes() & (REPARSE | CLOUD) != 0 {
            return Err("Путь содержит ссылку или облачную точку".into());
        }
    }
    let root: Vec<u16> = plain[..3].encode_utf16().chain(Some(0)).collect();
    if unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) } != 3 {
        return Err("Корзина разрешена только на локальном фиксированном диске".into());
    }
    if file_identity(&canonical)? != expected || file_identity(&c.path)? != expected {
        return Err("Файл изменился или содержит жёсткую ссылку".into());
    }
    let wide: Vec<u16> = canonical.as_os_str().encode_wide().chain(Some(0)).collect();
    // Windows 8+ recycle-only flag, no permanent-delete fallback, no elevation.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|e| e.to_string())?;
        let result = (|| -> windows::core::Result<()> {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_INPROC_SERVER)?;
            op.SetOperationFlags(
                FOF_ALLOWUNDO
                    | FOF_NOERRORUI
                    | FOF_SILENT
                    | FOFX_EARLYFAILURE
                    | FOFX_RECYCLEONDELETE,
            )?;
            let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None)?;
            op.DeleteItem(&item, None)?;
            op.PerformOperations()?;
            if op.GetAnyOperationsAborted()?.as_bool() {
                return Err(windows::core::Error::from_hresult(windows::core::HRESULT(
                    0x80004004u32 as i32,
                )));
            }
            Ok(())
        })();
        CoUninitialize();
        result.map_err(|e| e.to_string())?;
    }
    match fs::symlink_metadata(&c.path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        _ => Err("Windows не подтвердила перемещение файла".into()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protected_base_does_not_match_empty_or_relative() {
        let p = Path::new(r"C:\Users\test\Documents\sample.tmp");
        assert!(!under_base(p, Path::new("")));
        assert!(!under_base(p, Path::new("Documents")));
        assert!(!under_base(p, Path::new(r"C:\Users\test\Documents2")));
        assert!(under_base(p, Path::new(r"C:\Users\test\Documents")));
    }
    #[test]
    fn hard_guard_rejects_exception() {
        let p = std::env::current_dir().unwrap().join("Cargo.toml");
        let m = fs::metadata(&p).unwrap();
        assert!(hard_reason(Path::new(r"C:\Windows\a.tmp"), &m, "Временные").is_some());
        assert!(hard_reason(Path::new(r"C:\Users\test\OneDrive\a.tmp"), &m, "Временные").is_some());
        let c = Candidate {
            identity: None,
            path: p,
            bytes: m.len(),
            kind: "Прочее",
            reason: "test",
            modified: m.modified().ok(),
            accessed: m.accessed().ok(),
            created: m.created().ok(),
            blocked: Some("Защищённая папка".into()),
            checked: true,
            exception: true,
        };
        assert!(!selectable(&c));
        assert!(recycle(&c).is_err());
    }
    #[test]
    fn actual_nested_fixture_and_independent_guard() {
        let root = std::env::current_dir()
            .unwrap()
            .join(format!("DiskWardSynthetic-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let nested = root.join("nested");
        fs::create_dir(&nested).unwrap();
        let fresh = root.join("fresh.txt");
        let tmp = nested.join("sample.tmp");
        fs::write(&fresh, b"synthetic fresh").unwrap();
        fs::write(&tmp, b"synthetic candidate").unwrap();
        let (tx, rx) = std::sync::mpsc::sync_channel(50);
        scan(vec![root.clone()], 180, &AtomicBool::new(false), &tx);
        let mut total = 0;
        let mut found = 0;
        let mut scanned = 0;
        for ev in rx.try_iter() {
            match ev {
                Event::Total(n) => total = n,
                Event::Progress(n, _, _) => scanned = n,
                Event::File(c) => {
                    found += 1;
                    assert_eq!(c.path, tmp);
                    assert!(c.blocked.is_none(), "{:?}", c.blocked);
                }
                _ => {}
            }
        }
        assert_eq!((total, scanned, found), (2, 2, 1));
        assert_eq!(fs::read(&tmp).unwrap(), b"synthetic candidate");
        let protected = root.join("Windows");
        fs::create_dir(&protected).unwrap();
        let sys = protected.join("sample.tmp");
        fs::write(&sys, b"synthetic blocked").unwrap();
        let mut c = classify(sys.clone(), fs::metadata(&sys).unwrap(), 180).unwrap();
        assert!(c.blocked.is_some());
        // Simulate a bad UI with an erroneously allowed file. Backend still refuses.
        c.blocked = None;
        c.exception = true;
        c.checked = true;
        assert!(recycle(&c).is_err());
        assert!(sys.exists());
        fs::remove_file(sys).unwrap();
        fs::remove_dir(protected).unwrap();
        fs::remove_file(tmp).unwrap();
        fs::remove_dir(nested).unwrap();
        fs::remove_file(fresh).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn native_date_format() {
        let s = date(Some(SystemTime::now()));
        assert!(s.contains('.'));
        assert!(s.contains(':'));
    }
    #[test]
    fn categories() {
        assert_eq!(category(Path::new("x.MP4")), "Видео");
        assert_eq!(category(Path::new("x.dll")), "Компоненты");
        assert_eq!(category(Path::new("x.unknown")), "Прочее");
    }
    #[test]
    fn sizes() {
        assert_eq!(size(1024), "1.0 КБ")
    }
    #[test]
    fn protected_paths() {
        let p = std::env::current_dir().unwrap().join("Cargo.toml");
        let m = fs::metadata(&p).unwrap();
        assert!(blocked(&p, &m, "Прочее").is_some());
        assert!(blocked(Path::new(r"C:\Windows\test.txt"), &m, "Документы").is_some());
        assert!(blocked(Path::new(r"D:\SteamApps\test.png"), &m, "Фото").is_some());
    }
    #[test]
    fn age() {
        assert!(!old(Some(SystemTime::now()), 180));
        assert!(old(
            Some(SystemTime::now() - Duration::from_secs(200 * 86400)),
            180
        ));
        assert!(!old(None, 180));
    }
    #[test]
    fn cancellation() {
        let (tx, rx) = std::sync::mpsc::sync_channel(10);
        scan(
            vec![std::env::current_dir().unwrap()],
            180,
            &AtomicBool::new(true),
            &tx,
        );
        assert!(rx.try_iter().any(|e| matches!(e, Event::Done(true))));
    }
    #[test]
    fn changed_file_rejected() {
        let p = std::env::temp_dir().join(format!("diskward-change-{}.tmp", std::process::id()));
        fs::write(&p, b"test").unwrap();
        let m = fs::metadata(&p).unwrap();
        let mut c = classify(p.clone(), m, 180).unwrap();
        c.blocked = None;
        c.checked = true;
        fs::write(&p, b"changed").unwrap();
        assert!(recycle(&c).is_err());
        assert!(p.exists());
        fs::remove_file(p).unwrap();
    }
    #[test]
    #[ignore = "Creates and recycles only a fresh synthetic fixture"]
    fn recycle_fixture() {
        use std::io::Write;
        use std::os::windows::ffi::OsStrExt;
        use windows::{
            core::PCWSTR,
            Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO},
        };
        fn count(p: &Path) -> i64 {
            let root = p.ancestors().last().unwrap();
            let wide: Vec<u16> = root.as_os_str().encode_wide().chain(Some(0)).collect();
            let mut x = SHQUERYRBINFO {
                cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
                i64Size: 0,
                i64NumItems: 0,
            };
            unsafe { SHQueryRecycleBinW(PCWSTR(wide.as_ptr()), &mut x).unwrap() };
            x.i64NumItems
        }
        let f = std::env::current_dir().unwrap().join(format!(
            "diskward-test-only-{}-{}.tmp",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let before = count(&f);
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&f)
            .unwrap();
        file.write_all(b"DiskWard synthetic fixture. No personal data.")
            .unwrap();
        drop(file);
        let mut c = classify(f.clone(), fs::metadata(&f).unwrap(), 180).unwrap();
        assert!(c.blocked.is_none());
        c.checked = true;
        recycle(&c).unwrap();
        assert!(!f.exists());
        assert!(count(&f) > before, "Recycle Bin count did not increase");
    }
    #[test]
    fn summary_retention_and_opt_in() {
        let p = std::env::temp_dir().join(format!("diskward-test-summary-{}", std::process::id()));
        fs::create_dir(&p).unwrap();
        let settings = p.join("diskward-settings.txt");
        let summary = p.join("diskward-summary.tsv");
        save_summary_at(&p, "scan", 10, 2, 100, 0).unwrap();
        assert!(!summary.exists());
        fs::write(&settings, "summary-days=7\n").unwrap();
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        fs::write(
            &summary,
            format!(
                "{}\told\t1\t1\t1\t1\n{}\trecent\t0\t0\t0\t0\n",
                now - 8 * 86400,
                now - 30
            ),
        )
        .unwrap();
        save_summary_at(&p, "scan", 10, 2, 100, 0).unwrap();
        let s = fs::read_to_string(&summary).unwrap();
        assert!(!s.contains("old"));
        assert!(s.contains("recent"));
        assert!(s.contains("\tscan\t10\t2\t100\t0"));
        fs::remove_file(settings).unwrap();
        fs::remove_file(summary).unwrap();
        fs::remove_dir(p).unwrap();
    }
    #[test]
    fn locked_fixture_rejected() {
        use std::os::windows::fs::OpenOptionsExt;
        let f = std::env::current_dir().unwrap().join(format!(
            "diskward-test-locked-{}-{}.tmp",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&f)
            .unwrap();
        let mut c = classify(f.clone(), fs::metadata(&f).unwrap(), 180).unwrap();
        c.checked = true;
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&f)
            .unwrap();
        let result = recycle(&c);
        drop(locked);
        assert!(result.is_err());
        assert!(f.exists());
        fs::remove_file(f).unwrap();
    }
    #[test]
    fn hardlink_added_after_scan_is_rejected_by_backend() {
        let root = std::env::current_dir()
            .unwrap()
            .join(format!("DiskWardAuditHardlink-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let a = root.join("first.tmp");
        let b = root.join("second.tmp");
        fs::write(&a, b"synthetic only").unwrap();
        let mut c = classify(a.clone(), fs::metadata(&a).unwrap(), 180).unwrap();
        assert!(c.identity.is_some());
        assert!(c.blocked.is_none());
        c.checked = true;
        fs::hard_link(&a, &b).unwrap();
        assert!(file_identity(&a).is_err());
        assert!(recycle(&c).is_err());
        assert_eq!(fs::read(&a).unwrap(), b"synthetic only");
        assert_eq!(fs::read(&b).unwrap(), b"synthetic only");
        fs::remove_file(b).unwrap();
        fs::remove_file(a).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn replaced_file_with_same_bytes_is_rejected() {
        let root = std::env::current_dir()
            .unwrap()
            .join(format!("DiskWardAuditIdentity-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let a = root.join("first.tmp");
        let b = root.join("other.tmp");
        fs::write(&a, b"synthetic only").unwrap();
        let mut c = classify(a.clone(), fs::metadata(&a).unwrap(), 180).unwrap();
        assert!(c.identity.is_some());
        c.checked = true;
        fs::write(&b, b"synthetic only").unwrap();
        let t = fs::metadata(&b).unwrap();
        c.modified = t.modified().ok();
        c.created = t.created().ok(); // simulate identical metadata, still different identity
        assert_ne!(c.identity, file_identity(&b).ok());
        let saved = root.join("saved.tmp");
        fs::rename(&a, &saved).unwrap();
        fs::rename(&b, &a).unwrap();
        assert!(recycle(&c).is_err());
        assert_eq!(fs::read(&a).unwrap(), b"synthetic only");
        fs::remove_file(a).unwrap();
        fs::remove_file(saved).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn special_names_are_rejected() {
        assert!(normal_local_name(Path::new(r"C:\Users\test\file.tmp")));
        assert!(!normal_local_name(Path::new(
            r"C:\Users\test\file.tmp:stream"
        )));
        assert!(!normal_local_name(Path::new(r"\\?\C:\Users\test\file.tmp")));
        assert!(!normal_local_name(Path::new(r"C:\Users\test\file.tmp.")));
        assert!(!normal_local_name(Path::new(r"\\server\share\file.tmp")));
    }

    #[test]
    fn protected_locations_are_not_overridden_by_forged_ui() {
        let root = std::env::current_dir()
            .unwrap()
            .join(format!("DiskWardAuditProtected-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for folder in [
            "Windows",
            "Program Files",
            "ProgramData",
            "AppData",
            "Recovery",
            "Boot",
            "OneDrive",
            "System Volume Information",
            "$Recycle.Bin",
        ] {
            let dir = root.join(folder);
            fs::create_dir(&dir).unwrap();
            let file = dir.join("synthetic.tmp");
            fs::write(&file, b"synthetic only").unwrap();
            let mut c = classify(file.clone(), fs::metadata(&file).unwrap(), 180).unwrap();
            assert!(c.blocked.is_some(), "{folder}");
            c.identity = file_identity(&file).ok(); // even a forged valid identity cannot override hard policy
            c.blocked = None;
            c.checked = true;
            c.exception = true;
            assert!(recycle(&c).is_err(), "{folder}");
            assert_eq!(fs::read(&file).unwrap(), b"synthetic only");
            fs::remove_file(file).unwrap();
            fs::remove_dir(dir).unwrap();
        }
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn scan_read_only() {
        let root = std::env::temp_dir().join(format!("diskward-test-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let f = root.join("sample.tmp");
        fs::write(&f, b"test").unwrap();
        let (tx, rx) = std::sync::mpsc::sync_channel(100);
        scan(vec![root.clone()], 180, &AtomicBool::new(false), &tx);
        assert!(rx.try_iter().any(|e| matches!(e, Event::File(_))));
        assert_eq!(fs::read(&f).unwrap(), b"test");
        fs::remove_file(f).unwrap();
        fs::remove_dir(root).unwrap();
    }
}

use diskward::{
    i18n::{self, Language},
    REPARSE,
};
use std::{
    fs,
    io::Write,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    pub language: Language,
    pub dark: bool,
    pub text_size: u32,
    pub log_days: u32,
    pub exceptions: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::En,
            dark: false,
            text_size: 17,
            log_days: 7,
            exceptions: false,
        }
    }
}
fn check_directory(p: &Path) -> Result<(), String> {
    for a in p.ancestors() {
        let m = fs::symlink_metadata(a).map_err(|e| e.to_string())?;
        if !m.is_dir() || m.file_attributes() & REPARSE != 0 {
            return Err("Небезопасный каталог настроек".into());
        }
    }
    Ok(())
}
fn data_dir() -> Result<PathBuf, String> {
    let base =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Недоступен локальный профиль")?);
    if !base.is_absolute() {
        return Err("Некорректный локальный профиль".into());
    }
    check_directory(&base)?;
    let dir = base.join("DiskWard 0.4 Data");
    match fs::symlink_metadata(&dir) {
        Ok(m) if m.is_dir() && m.file_attributes() & REPARSE == 0 => {}
        Ok(_) => return Err("Некорректный каталог настроек".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&dir).map_err(|e| e.to_string())?
        }
        Err(e) => return Err(e.to_string()),
    }
    check_directory(&dir)?;
    Ok(dir)
}
fn read_checked(path: &Path, max: u64) -> Result<String, String> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() && m.file_attributes() & REPARSE == 0 && m.len() <= max => {
            fs::read_to_string(path).map_err(|e| e.to_string())
        }
        Ok(_) => Err("Небезопасный или слишком большой файл данных".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e.to_string()),
    }
}
fn atomic_write(path: &Path, content: &str) -> Result<(), String> {
    let dir = path.parent().ok_or("Недоступен каталог")?;
    check_directory(dir)?;
    let _ = read_checked(path, 1024 * 1024)?;
    let name = format!(
        ".diskward-{}-{}.tmp",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos()
    );
    let tmp = dir.join(name);
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    let result = f.write_all(content.as_bytes()).and_then(|_| f.sync_all());
    drop(f);
    if let Err(e) = result {
        let _ = fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(())
}
fn parse_settings(raw: &str) -> Settings {
    let mut s = Settings::default();
    for x in raw.lines() {
        if let Some((k, v)) = x.split_once('=') {
            match k {
                "language" => s.language = Language::from_code(v),
                "dark" => s.dark = v == "true",
                "text" => {
                    if let Ok(n) = v.parse::<u32>() {
                        s.text_size = n.clamp(14, 22)
                    }
                }
                "log-days" => {
                    if let Ok(n @ (0 | 7 | 30 | 90)) = v.parse::<u32>() {
                        s.log_days = n
                    }
                }
                "exceptions" => s.exceptions = v == "true",
                _ => {}
            }
        }
    }
    s
}
pub fn load() -> Result<Settings, String> {
    Ok(parse_settings(&read_checked(
        &data_dir()?.join("settings.txt"),
        4096,
    )?))
}
pub fn save(s: Settings) -> Result<(), String> {
    atomic_write(
        &data_dir()?.join("settings.txt"),
        &format!(
            "language={}\ndark={}\ntext={}\nlog-days={}\nexceptions={}\n",
            s.language.code(),
            s.dark,
            s.text_size,
            s.log_days,
            s.exceptions
        ),
    )
}
fn retained(raw: &str, now: u64, days: u32) -> Vec<String> {
    if days == 0 {
        return Vec::new();
    }
    let mut lines: Vec<String> = raw
        .lines()
        .filter(|l| {
            l.split('\t')
                .next()
                .and_then(|n| n.parse::<u64>().ok())
                .is_some_and(|t| t <= now && now - t <= u64::from(days) * 86400)
        })
        .map(str::to_owned)
        .collect();
    if lines.len() > 3000 {
        lines.drain(0..lines.len() - 3000);
    }
    lines
}
pub fn log(
    settings: Settings,
    event: &str,
    scanned: u64,
    candidates: u64,
    bytes: u64,
    errors: u64,
    skipped: u64,
    protected: u64,
    seconds: u64,
) -> Result<(), String> {
    if settings.log_days == 0 {
        return Ok(());
    }
    let path = data_dir()?.join("activity.tsv");
    let raw = read_checked(&path, 1024 * 1024)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let mut lines = retained(&raw, now, settings.log_days);
    if event != "startup" {
        if !matches!(event, "scan" | "scan_cancelled" | "recycle" | "exception") {
            return Err("Неизвестное событие журнала".into());
        }
        lines.push(format!("{now}\t{event}\t{scanned}\t{candidates}\t{bytes}\t{errors}\t{skipped}\t{protected}\t{seconds}"));
    }
    atomic_write(&path, &lines.join("\n"))
}
pub fn view() -> Result<String, String> {
    let raw = read_checked(&data_dir()?.join("activity.tsv"), 1024 * 1024)?;
    let mut result = String::new();
    for l in raw.lines().rev() {
        let fields: Vec<_> = l.split('\t').collect();
        if fields.len() != 9 {
            continue;
        }
        let at = diskward::date(
            fields[0]
                .parse::<u64>()
                .ok()
                .and_then(|n| UNIX_EPOCH.checked_add(std::time::Duration::from_secs(n))),
        );
        let event = match fields[1] {
            "scan" => "Анализ",
            "scan_cancelled" => "Анализ отменён",
            "recycle" => "Перемещение в корзину",
            "exception" => "Разрешено исключение",
            _ => continue,
        };
        if fields[2..].iter().any(|f| f.parse::<u64>().is_err()) {
            continue;
        }
        result.push_str(&i18n::logical(format!("{at} | {event}: проверено {}, кандидаты/операции {}, байт {}, ошибки {}, пропуски {}, защищено {}, секунд {}\n",fields[2],fields[3],fields[4],fields[5],fields[6],fields[7],fields[8])));
    }
    Ok(result)
}
pub fn clear() -> Result<(), String> {
    atomic_write(&data_dir()?.join("activity.tsv"), "")
}
pub fn export(path: &Path) -> Result<(), String> {
    let content = view()?;
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(content.as_bytes()).map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atomic_replacement() {
        let dir = std::env::temp_dir().join(format!("DiskWardPrefsTest-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.txt");
        atomic_write(&path, "first").unwrap();
        atomic_write(&path, "second").unwrap();
        assert_eq!(read_checked(&path, 4096).unwrap(), "second");
        fs::remove_file(&path).unwrap();
        fs::remove_dir(&dir).unwrap();
    }
    #[test]
    fn defaults_and_limits() {
        assert_eq!(Settings::default().language, Language::En);
        for lang in Language::ALL {
            assert_eq!(
                parse_settings(&format!("language={}", lang.code())).language,
                lang
            );
        }
        assert_eq!(Settings::default().log_days, 7);
        assert_eq!(parse_settings("text=99\nlog-days=51").text_size, 22);
        assert_eq!(parse_settings("log-days=51").log_days, 7);
        assert_eq!(parse_settings("dark=true\nlog-days=30").log_days, 30);
    }
    #[test]
    fn retention() {
        let now = 10 * 86400;
        let raw = format!("{}\told\n{}\tnew\n", now - 8 * 86400, now - 6 * 86400);
        assert_eq!(retained(&raw, now, 7).len(), 1);
        assert_eq!(retained(&raw, now, 30).len(), 2);
        assert!(retained(&raw, now, 0).is_empty());
    }
}

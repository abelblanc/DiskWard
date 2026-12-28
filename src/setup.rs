#![cfg_attr(not(test), windows_subsystem = "windows")]
use diskward::i18n::{self, Language};
use std::{
    fs,
    os::windows::{ffi::OsStrExt, fs::MetadataExt},
    path::{Path, PathBuf},
};
use windows::{
    core::{Interface, PCWSTR},
    Win32::{
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
        },
        UI::{
            Shell::{
                FOLDERID_Desktop, IShellLinkW, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT,
            },
            WindowsAndMessaging::{
                MessageBoxW, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK,
                MB_RIGHT, MB_RTLREADING, MB_YESNO, MESSAGEBOX_RESULT, MESSAGEBOX_STYLE,
            },
        },
    },
};
const PAYLOAD: &[u8] = include_bytes!(env!("DISKWARD_PAYLOAD"));
const ICON: &[u8] = include_bytes!("../assets/DiskWard.ico");
const LICENSE: &[u8] = include_bytes!("../LICENSE");
const NOTICES: &[u8] = include_bytes!("../THIRD_PARTY_NOTICES.txt");
fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}
fn message(msg: &str, flags: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let body = wide(i18n::logical(msg));
    let title = wide(i18n::logical("Установка DiskWard"));
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(body.as_ptr()),
            PCWSTR(title.as_ptr()),
            if i18n::rtl() {
                flags | MB_RTLREADING | MB_RIGHT
            } else {
                flags
            },
        )
    }
}
fn write_install(dir: &Path) -> std::io::Result<PathBuf> {
    if let Ok(m) = fs::symlink_metadata(dir) {
        if !m.is_dir() || m.file_attributes() & 0x400 != 0 {
            return Err(std::io::Error::other("Небезопасный путь установки"));
        }
    }
    fs::create_dir_all(dir)?;
    let exe = dir.join("DiskWard.exe");
    let icon = dir.join("DiskWard.ico");
    let license = dir.join("LICENSE");
    let notices = dir.join("THIRD_PARTY_NOTICES.txt");
    for path in [&exe, &icon, &license, &notices] {
        if let Ok(m) = fs::symlink_metadata(path) {
            if !m.is_file() || m.file_attributes() & 0x400 != 0 {
                return Err(std::io::Error::other("Небезопасный файл установки"));
            }
        }
    }
    fs::write(&exe, PAYLOAD)?;
    fs::write(&icon, ICON)?;
    fs::write(&license, LICENSE)?;
    fs::write(&notices, NOTICES)?;
    Ok(exe)
}
fn create_shortcut(exe: &Path, dir: &Path) -> Result<(), String> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|e| e.to_string())?;
        let result = (|| -> Result<(), String> {
            let p = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None)
                .map_err(|e| e.to_string())?;
            let desktop = p.to_string().map_err(|e| e.to_string());
            CoTaskMemFree(Some(p.0.cast()));
            let desktop = PathBuf::from(desktop?);
            let path = desktop.join("DiskWard 0.4.lnk");
            if path.exists()
                && message(
                    "Ярлык DiskWard уже есть. Заменить его новым ярлыком?",
                    MB_YESNO | MB_ICONQUESTION,
                ) != IDYES
            {
                return Ok(());
            }
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| e.to_string())?;
            let e = wide(exe.as_os_str());
            let d = wide(dir.as_os_str());
            let desc = wide(i18n::logical("DiskWard — безопасный анализ файлов"));
            link.SetPath(PCWSTR(e.as_ptr()))
                .map_err(|e| e.to_string())?;
            link.SetWorkingDirectory(PCWSTR(d.as_ptr()))
                .map_err(|e| e.to_string())?;
            link.SetDescription(PCWSTR(desc.as_ptr()))
                .map_err(|e| e.to_string())?;
            let icon = wide(dir.join("DiskWard.ico"));
            link.SetIconLocation(PCWSTR(icon.as_ptr()), 0)
                .map_err(|e| e.to_string())?;
            let file: IPersistFile = link.cast().map_err(|e| e.to_string())?;
            let l = wide(path.as_os_str());
            file.Save(PCWSTR(l.as_ptr()), true)
                .map_err(|e| e.to_string())
        })();
        CoUninitialize();
        result
    }
}
fn run() -> Result<(), String> {
    let dir =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Не найдена папка профиля Windows")?)
            .join("DiskWard 0.4");
    if message(&format!("Установить DiskWard 0.4 в {}?\nУстановка не запускает очистку и не требует прав администратора.",dir.display()),MB_YESNO|MB_ICONQUESTION)!=IDYES{return Ok(())}
    if dir.exists() && !dir.join("DiskWard.exe").is_file() {
        return Err(
            "Папка установки уже занята другим содержимым. Выберите другое расположение вручную."
                .into(),
        );
    }
    if dir.join("DiskWard.exe").exists()
        && message(
            "DiskWard уже установлен. Заменить приложение новой версией?",
            MB_YESNO | MB_ICONQUESTION,
        ) != IDYES
    {
        return Ok(());
    }
    let exe = write_install(&dir).map_err(|e| e.to_string())?;
    if message(
        "Создать ярлык на рабочем столе?",
        MB_YESNO | MB_ICONQUESTION,
    ) == IDYES
    {
        create_shortcut(&exe, &dir)?
    }
    message(
        &format!("DiskWard установлен.\n{}", exe.display()),
        MB_OK | MB_ICONINFORMATION,
    );
    Ok(())
}
fn main() {
    // The installer defaults to English; an optional language code can be passed explicitly.
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--lang" {
            if let Some(code) = args.next() {
                i18n::set(Language::from_code(&code));
            }
        }
    }
    if let Err(e) = run() {
        message(
            &format!("Не удалось установить DiskWard: {e}"),
            MB_OK | MB_ICONERROR,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installs_synthetic_copy() {
        let dir = std::env::temp_dir().join(format!("DiskWardSetupTest-{}", std::process::id()));
        assert!(!dir.exists());
        let exe = write_install(&dir).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), PAYLOAD);
        assert_eq!(fs::read(dir.join("DiskWard.ico")).unwrap(), ICON);
        assert_eq!(fs::read(dir.join("LICENSE")).unwrap(), LICENSE);
        assert_eq!(
            fs::read(dir.join("THIRD_PARTY_NOTICES.txt")).unwrap(),
            NOTICES
        );
        fs::remove_file(dir.join("LICENSE")).unwrap();
        fs::remove_file(dir.join("THIRD_PARTY_NOTICES.txt")).unwrap();
        fs::remove_file(dir.join("DiskWard.ico")).unwrap();
        fs::remove_file(exe).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}

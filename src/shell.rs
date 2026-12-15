use rustsizesniffer::i18n::tr;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[cfg(windows)]
#[allow(unsafe_code)]
pub fn running_as_admin() -> bool {
    // SAFETY: this parameterless call checks the current access token only.
    unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
}

#[derive(PartialEq, Eq)]
pub struct Target {
    pub path: PathBuf,
    pub directory: bool,
    size: u64,
    created: Option<SystemTime>,
    modified: Option<SystemTime>,
}

impl Target {
    pub fn inspect(path: PathBuf, directory: bool) -> io::Result<Self> {
        if !path.is_absolute() || path.parent().is_none() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, tr().invalid));
        }
        use std::path::Component;
        if path.components().any(|part| match part {
            Component::ParentDir => true,
            Component::Normal(name) => {
                let name = name.to_string_lossy();
                name.ends_with(['.', ' ']) || name.contains([':', '*', '?', '"', '\0'])
            }
            _ => false,
        }) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, tr().invalid));
        }
        let ancestors: Vec<_> = path.ancestors().collect();
        for ancestor in ancestors.into_iter().rev() {
            let meta = fs::symlink_metadata(ancestor)?;
            if is_redirect(&meta) || (ancestor != path && !meta.is_dir()) {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, tr().linked));
            }
        }
        let meta = fs::symlink_metadata(&path)?;
        if is_redirect(&meta)
            || if directory {
                !meta.is_dir()
            } else {
                !meta.is_file()
            }
        {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, tr().changed));
        }
        Ok(Self {
            path,
            directory,
            size: meta.len(),
            created: meta.created().ok(),
            modified: meta.modified().ok(),
        })
    }

    #[allow(unsafe_code)]
    pub fn recycle(&self, owner: Option<isize>) -> Result<(), String> {
        let latest = Self::inspect(self.path.clone(), self.directory).map_err(|e| e.to_string())?;
        if latest != *self {
            return Err(tr().changed.into());
        }
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            use windows::{
                core::PCWSTR, Win32::Storage::FileSystem::GetDriveTypeW, Win32::System::Com::*,
                Win32::UI::Shell::*,
            };
            struct ComGuard;
            impl Drop for ComGuard {
                fn drop(&mut self) {
                    // Balances initialization on this worker thread.
                    unsafe { CoUninitialize() };
                }
            }
            let drive = self.path.ancestors().last().ok_or(tr().invalid)?;
            let drive_wide: Vec<_> = drive.as_os_str().encode_wide().chain(Some(0)).collect();
            const DRIVE_FIXED: u32 = 3;
            // The terminated drive name is owned for the duration of the Win32 call.
            if unsafe { GetDriveTypeW(PCWSTR(drive_wide.as_ptr())) } != DRIVE_FIXED {
                return Err(tr().fixed.into());
            }
            let wide: Vec<_> = self.path.as_os_str().encode_wide().chain(Some(0)).collect();
            // The worker owns COM and the terminated path for the duration of this call.
            unsafe {
                CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                    .ok()
                    .map_err(|e| e.to_string())?;
                let _guard = ComGuard;
                let operation: IFileOperation =
                    CoCreateInstance(&FileOperation, None, CLSCTX_INPROC_SERVER)
                        .map_err(|e| e.to_string())?;
                if let Some(owner) = owner {
                    use windows::Win32::Foundation::HWND;
                    operation
                        .SetOwnerWindow(HWND(owner as *mut core::ffi::c_void))
                        .map_err(|e| e.to_string())?;
                }
                operation
                    .SetOperationFlags(FOFX_RECYCLEONDELETE | FOF_ALLOWUNDO | FOF_WANTNUKEWARNING)
                    .map_err(|e| e.to_string())?;
                let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None)
                    .map_err(|e| e.to_string())?;
                operation
                    .DeleteItem(&item, None)
                    .map_err(|e| e.to_string())?;
                operation.PerformOperations().map_err(|e| e.to_string())?;
                if operation
                    .GetAnyOperationsAborted()
                    .map_err(|e| e.to_string())?
                    .as_bool()
                {
                    return Err(tr().aborted.into());
                }
            }

            if fs::symlink_metadata(&self.path).is_ok() {
                return Err(tr().recycle_error.into());
            }
            Ok(())
        }
        #[cfg(not(windows))]
        {
            let _ = owner;
            Err("Windows required".into())
        }
    }
}

#[cfg(windows)]
fn is_redirect(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_type().is_symlink() || meta.file_attributes() & 0x400 != 0
}
#[cfg(not(windows))]
fn is_redirect(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

pub fn reveal(path: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        let windows =
            std::env::var_os("SystemRoot").ok_or_else(|| io::Error::other(tr().invalid))?;
        use std::os::windows::ffi::OsStrExt;
        if path
            .as_os_str()
            .encode_wide()
            .any(|unit| matches!(unit, 0 | 34))
        {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, tr().invalid));
        }
        let mut argument = OsString::from("/select,\"");
        argument.push(path);
        argument.push("\"");
        std::process::Command::new(PathBuf::from(windows).join("explorer.exe"))
            .raw_arg(argument)
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Windows required",
        ))
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
pub fn choose_folder(owner: Option<isize>) -> Result<Option<PathBuf>, String> {
    use std::os::windows::ffi::OsStringExt;
    use windows::{
        core::{HRESULT, HSTRING},
        Win32::{Foundation::HWND, System::Com::*, UI::Shell::*},
    };

    struct ComGuard;
    impl Drop for ComGuard {
        fn drop(&mut self) {
            // Balance the successful initialization on this thread.
            unsafe { CoUninitialize() };
        }
    }

    // The dialog remains on the UI thread. Windows owns its modal message loop.
    let result = unsafe {
        (|| -> windows::core::Result<Option<PathBuf>> {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let _com = ComGuard;
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetOptions(
                dialog.GetOptions()?
                    | FOS_PICKFOLDERS
                    | FOS_FORCEFILESYSTEM
                    | FOS_NOCHANGEDIR
                    | FOS_DONTADDTORECENT,
            )?;
            let lang = tr();
            let (title, ok) = if lang.code == "ar" {
                ("اختيار موقع الفحص", "فحص")
            } else {
                (lang.choose.trim_end_matches('…'), lang.scan)
            };
            dialog.SetTitle(&HSTRING::from(title))?;
            dialog.SetOkButtonLabel(&HSTRING::from(ok))?;
            if let Ok(computer) = SHGetKnownFolderItem::<_, IShellItem>(
                &FOLDERID_ComputerFolder,
                KF_FLAG_DEFAULT,
                None,
            ) {
                let _ = dialog.SetDefaultFolder(&computer);
            }
            let hwnd = HWND(owner.unwrap_or_default() as *mut core::ffi::c_void);
            match dialog.Show(hwnd) {
                Ok(()) => {}
                Err(error) if error.code() == HRESULT(0x800704C7u32 as i32) => return Ok(None),
                Err(error) => return Err(error),
            }
            let path = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let selected = OsString::from_wide(path.as_wide());
            CoTaskMemFree(Some(path.0.cast()));
            Ok(Some(PathBuf::from(selected)))
        })()
    };
    result.map_err(|error| error.to_string())
}

#[cfg(not(windows))]
pub fn choose_folder(_owner: Option<isize>) -> Result<Option<PathBuf>, String> {
    Err("Windows required".into())
}

pub fn system_language() -> &'static str {
    #[cfg(windows)]
    {
        // User UI LANGID, independent of the regional number and date settings.
        // SAFETY: this call has no arguments, pointers or initialization requirements.
        #[allow(unsafe_code)]
        let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
        match id & 0x3ff {
            0x04 if matches!(id, 0x0804 | 0x1004) => "zh-CN",
            0x04 => "zh-TW",
            0x01 => "ar",
            0x07 => "de",
            0x0a => "es",
            0x0c => "fr",
            0x10 => "it",
            0x11 => "ja",
            0x12 => "ko",
            0x16 => "pt-BR",
            0x19 => "ru",
            0x1f => "tr",
            0x21 => "id",
            0x2a => "vi",
            _ => "en",
        }
    }
    #[cfg(not(windows))]
    {
        "en"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_drive_root_and_replacement() {
        let directory =
            std::env::temp_dir().join(format!("rustsizesniffer-identity-{}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let sample = directory.join("synthetic.txt");
        std::fs::write(&sample, b"first").unwrap();
        let root = directory.ancestors().last().unwrap();
        assert!(Target::inspect(root.to_owned(), true).is_err());
        let target = Target::inspect(sample.clone(), false).unwrap();
        std::fs::write(&sample, b"a different payload").unwrap();
        assert!(target.recycle(None).is_err());
        assert!(sample.exists());
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "Moves a synthetic temporary file to the Windows Recycle Bin"]
    fn sends_synthetic_file_to_recycle_bin() {
        let directory =
            std::env::temp_dir().join(format!("rustsizesniffer-recycle-{}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let sample = directory.join("rustsizesniffer-synthetic-probe.txt");
        std::fs::write(&sample, b"Generated test data").unwrap();
        Target::inspect(sample.clone(), false)
            .unwrap()
            .recycle(None)
            .unwrap();
        assert!(!sample.exists());
    }
}

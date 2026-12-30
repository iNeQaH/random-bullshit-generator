#[cfg(target_os = "windows")]
mod imp {
    use std::ptr;
    use windows_sys::Win32::Foundation::{GlobalFree, HWND};
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};

    const CF_UNICODETEXT: u32 = 13;

    /// Copies UTF-8 text into the Windows clipboard as UTF-16 (`CF_UNICODETEXT`).
    pub fn copy_text(owner: HWND, text: &str) -> bool {
        let mut wide: Vec<u16> = text.encode_utf16().collect();
        wide.push(0);
        let byte_len = wide.len() * std::mem::size_of::<u16>();

        unsafe {
            let mut opened = false;
            for _ in 0..3 {
                if OpenClipboard(owner) != 0 {
                    opened = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            if !opened {
                return false;
            }

            if EmptyClipboard() == 0 {
                CloseClipboard();
                return false;
            }

            let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
            if hmem.is_null() {
                CloseClipboard();
                return false;
            }

            let dst = GlobalLock(hmem) as *mut u16;
            if dst.is_null() {
                GlobalFree(hmem);
                CloseClipboard();
                return false;
            }

            ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
            GlobalUnlock(hmem);

            if SetClipboardData(CF_UNICODETEXT, hmem).is_null() {
                GlobalFree(hmem);
                CloseClipboard();
                return false;
            }

            CloseClipboard();
            true
        }
    }
}

#[cfg(target_os = "windows")]
pub use imp::copy_text;

#[cfg(not(target_os = "windows"))]
fn pipe_to_cmd(program: &str, args: &[&str], text: &str) -> bool {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let Ok(mut child) = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take()
        && stdin.write_all(text.as_bytes()).is_err()
    {
        return false;
    }
    child.wait().is_ok_and(|s| s.success())
}

#[cfg(target_os = "macos")]
pub fn copy_text(text: &str) -> bool {
    pipe_to_cmd("pbcopy", &[], text)
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
pub fn copy_text(text: &str) -> bool {
    pipe_to_cmd("wl-copy", &[], text)
        || pipe_to_cmd("xclip", &["-selection", "clipboard"], text)
        || pipe_to_cmd("xsel", &["--clipboard", "--input"], text)
}

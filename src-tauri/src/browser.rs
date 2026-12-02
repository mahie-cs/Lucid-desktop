//! Opening a link in the user's real browser (the UI's `open_external`).

/// Open a URL in the user's default browser. No opener plugin in the app; three lines cover the
/// three platforms.
pub(crate) fn open_browser(url: &str) -> Result<(), String> {
    let url = web_url(url)?;
    let url = url.as_str();
    #[cfg(target_os = "linux")]
    let cmd = {
        let mut cmd = std::process::Command::new("xdg-open");
        cmd.arg(url);
        unappimage(&mut cmd);
        cmd.spawn().map(|_| ())
    };
    #[cfg(target_os = "macos")]
    let cmd = std::process::Command::new("open").arg(url).spawn().map(|_| ());
    // ShellExecute, not `cmd /C start`: cmd.exe re-parses its command line, so a `"` in the URL
    // ended the quoting and the rest ran as a command, and `%VAR%` expanded. ShellExecute hands the
    // URL to the browser as one string, `&` included .
    #[cfg(target_os = "windows")]
    let cmd = {
        use windows::core::{w, HSTRING, PCWSTR};
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let file = HSTRING::from(url);
        let h = unsafe {
            ShellExecuteW(None, w!("open"), &file, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL)
        };
        // Anything above 32 is success.
        if h.0 as isize > 32 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    };
    cmd.map_err(|e| format!("Couldn't open the browser: {e}"))
}

/// Only http(s), and re-serialised: the parser percent-encodes quotes, spaces and angle brackets,
/// so what reaches the OS is a plain URL whatever the caller passed in.
fn web_url(url: &str) -> Result<tauri::Url, String> {
    tauri::Url::parse(url)
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https"))
        .ok_or_else(|| "only http(s) links".to_string())
}

/// Undo the AppImage's environment for a child process.
///
/// Inside an AppImage the AppDir is first on `LD_LIBRARY_PATH` (plus `GTK_PATH`, `GIO_MODULE_DIR`,
/// `XDG_DATA_DIRS`, …) and every child inherits it. `xdg-open` immediately hands off to a *host*
/// binary (`kde-open`, `gio`), which then links the host's libcurl against our bundled libssl,
/// built on Ubuntu 24.04 (OpenSSL 3.0) and missing every symbol version added since:
///
/// ```text
/// kde-open: /tmp/.mount_limusiXXXXXX/usr/lib/libssl.so.3: version `OPENSSL_3.5.0' not found
///           (required by /lib64/libcurl.so.4)
/// ```
///
/// The opener dies before the browser ever starts, and since `spawn` itself succeeded, the caller's
/// connect flow just sat there polling forever (issue #50, Fedora 44 / KDE).
///
/// Same bug class as the bundled-libwayland breakage: our libs shadowing the host's for code we
/// don't control. Fixed the same way, by scope: strip AppDir paths from the child, keep the user's.
#[cfg(target_os = "linux")]
fn unappimage(cmd: &mut std::process::Command) {
    let Some(appdir) = std::env::var("APPDIR").ok().filter(|d| !d.is_empty()) else { return };
    for (key, value) in std::env::vars_os() {
        let (Some(key), Some(value)) = (key.to_str(), value.to_str()) else { continue };
        if !value.contains(&appdir) {
            continue;
        }
        match strip_appdir(value, &appdir) {
            Some(kept) => cmd.env(key, kept),
            None => cmd.env_remove(key),
        };
    }
}

/// Drop AppDir-rooted entries from a colon-separated env value. `None` means nothing survived, so
/// the variable should be unset rather than set to an empty string (an empty `LD_LIBRARY_PATH`
/// entry means "current directory").
#[cfg(target_os = "linux")]
fn strip_appdir(value: &str, appdir: &str) -> Option<String> {
    let kept: Vec<&str> =
        value.split(':').filter(|p| !p.starts_with(appdir) && !p.is_empty()).collect();
    (!kept.is_empty()).then(|| kept.join(":"))
}

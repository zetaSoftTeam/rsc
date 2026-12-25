//! The way to the screen under WSL. Its Wayland server (Weston) can stop on the title bar and the
//! borders a window draws itself: they are kept in a memory that grows once sent, and the server
//! goes on reading where it was (microsoft/wslg#1386). RSC then closes as it starts. Through X11,
//! Windows draws the frame, and nothing of that is sent.

use std::path::Path;

/// There under WSL only, with its graphical part.
const WSLG: &str = "/mnt/wslg";

/// What the window loads to go through X11: one missing, and it could not open at all.
const X11_LIBRARIES: [&str; 5] = ["libX11.so.6", "libX11-xcb.so.1", "libXcursor.so.1", "libXi.so.6", "libxkbcommon-x11.so.0"];

/// Whether the window goes through X11 rather than Wayland: under WSL, with an X11 display and all it takes.
pub fn through_x11() -> bool {
    chosen(std::env::var("DISPLAY").is_ok_and(|display| !display.is_empty()), Path::exists)
}

fn chosen(x11_display: bool, exists: impl Fn(&Path) -> bool) -> bool {
    // Debian and Ubuntu; Fedora and openSUSE; Arch.
    let folders = [format!("/usr/lib/{}-linux-gnu", std::env::consts::ARCH), "/usr/lib64".to_owned(), "/usr/lib".to_owned()];
    x11_display && exists(Path::new(WSLG)) && X11_LIBRARIES.iter().all(|library| folders.iter().any(|folder| exists(&Path::new(folder).join(library))))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A system with these libraries in `/usr/lib64`, under WSL or not.
    fn system(wsl: bool, libraries: &[&str]) -> impl Fn(&Path) -> bool {
        let there: Vec<_> = libraries.iter().map(|library| Path::new("/usr/lib64").join(library)).collect();
        move |path| (wsl && path == Path::new(WSLG)) || there.iter().any(|library| library == path)
    }

    #[test]
    fn under_wsl_the_window_goes_through_x11() {
        assert!(chosen(true, system(true, &X11_LIBRARIES)));
    }

    #[test]
    fn elsewhere_wayland_stays() {
        assert!(!chosen(true, system(false, &X11_LIBRARIES)));
    }

    #[test]
    fn under_wsl_wayland_stays_when_x11_could_not_open() {
        assert!(!chosen(false, system(true, &X11_LIBRARIES)), "no X11 display");
        for missing in X11_LIBRARIES {
            let others: Vec<_> = X11_LIBRARIES.into_iter().filter(|library| *library != missing).collect();
            assert!(!chosen(true, system(true, &others)), "without {missing}");
        }
    }
}

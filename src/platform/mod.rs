//! Platform-specific functionality

pub mod clipboard;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
mod unix;

#[cfg(target_os = "macos")]
mod macos;

pub use clipboard::{get_clipboard, ClipboardError, ClipboardManager};

/// Identificador da janela: `app_id` no Wayland e `WM_CLASS` no X11. É o
/// mesmo nome do `.desktop` (`StartupWMClass`), para as regras de janela e os
/// atalhos por classe do compositor funcionarem (`hyprctl clients` mostra
/// `class: code-terminal`). Toda janela do terminal usa este nome, aberta
/// pelo modo servidor ou não.
pub const APP_ID: &str = "code-terminal";

#[cfg(test)]
mod tests {
    use super::APP_ID;

    #[test]
    fn test_app_id_matches_desktop_entry() {
        let desktop = include_str!("../../packaging/linux/code-terminal.desktop");
        assert_eq!(APP_ID, "code-terminal");
        assert!(desktop
            .lines()
            .any(|line| line == format!("StartupWMClass={APP_ID}")));
        assert!(desktop.lines().any(|line| line == "Exec=code-terminal"));
    }
}

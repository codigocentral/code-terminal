//! Argumentos de abertura no padrão dos terminais do Linux (`xdg-terminal-exec`,
//! GNOME, Omarchy): `--dir <pasta>` (ou `--working-directory`) e
//! `-e <comando...>`.
//!
//! O `.desktop` anuncia esses nomes em `X-TerminalArgDir=--dir` e
//! `X-TerminalArgExec=-e`, então `xdg-terminal-exec --dir=/tmp htop` vira
//! `code-terminal --dir /tmp -e htop`.
//!
//! Tudo o que vem depois de `-e` é o comando (com os argumentos dele), como no
//! `xterm`, `foot` e `alacritty`. Argumentos desconhecidos antes de `-e` são
//! deixados para os outros leitores (`--server`, `--snapshot`).

use std::path::{Path, PathBuf};

/// O que o usuário pediu para a primeira tab da janela.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaunchArgs {
    /// Diretório onde a primeira tab começa (`--dir`).
    pub dir: Option<PathBuf>,
    /// Programa e argumentos a rodar no lugar do shell (`-e`).
    pub command: Option<Vec<String>>,
}

/// Erro de uso: a opção veio sem o valor.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LaunchArgsError {
    #[error("{0} needs a directory")]
    MissingDir(String),
    #[error("-e needs a command")]
    MissingCommand,
}

impl LaunchArgs {
    /// Alguma opção de abertura foi dada (a janela não restaura o workspace
    /// salvo: ela abre só o que foi pedido).
    pub fn is_explicit(&self) -> bool {
        self.dir.is_some() || self.command.is_some()
    }

    /// Lê `--dir`, `--working-directory` e `-e` de `args` (sem o nome do
    /// programa). Diretório relativo é resolvido contra `base` (o diretório
    /// de quem chamou), porque a janela pode nascer em outro processo (o
    /// modo servidor).
    pub fn parse<I, S>(args: I, base: Option<&Path>) -> Result<Self, LaunchArgsError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut parsed = Self::default();
        let mut args = args.into_iter().map(|arg| arg.as_ref().to_string());
        while let Some(arg) = args.next() {
            if arg == "-e" || arg == "--command" {
                let command: Vec<String> = args.by_ref().collect();
                if command.is_empty() {
                    return Err(LaunchArgsError::MissingCommand);
                }
                parsed.command = Some(command);
                break;
            }
            let Some((name, inline)) = dir_option(&arg) else {
                continue;
            };
            let value = match inline {
                Some(value) => value,
                None => args
                    .next()
                    .ok_or_else(|| LaunchArgsError::MissingDir(name.to_string()))?,
            };
            if value.is_empty() {
                return Err(LaunchArgsError::MissingDir(name.to_string()));
            }
            parsed.dir = Some(resolve(PathBuf::from(value), base));
        }
        Ok(parsed)
    }

    /// Diretório da primeira tab: o pedido em `--dir` ou, sem ele, `fallback`
    /// (o diretório de quem chamou).
    pub fn cwd_or(&self, fallback: Option<PathBuf>) -> Option<PathBuf> {
        self.dir.clone().or(fallback)
    }
}

/// `--dir`/`--working-directory`, com o valor junto (`--dir=/tmp`) ou não.
fn dir_option(arg: &str) -> Option<(&str, Option<String>)> {
    for name in ["--dir", "--working-directory"] {
        if arg == name {
            return Some((name, None));
        }
        if let Some(value) = arg.strip_prefix(name).and_then(|v| v.strip_prefix('=')) {
            return Some((name, Some(value.to_string())));
        }
    }
    None
}

fn resolve(path: PathBuf, base: Option<&Path>) -> PathBuf {
    match base {
        Some(base) if path.is_relative() => base.join(path),
        _ => path,
    }
}

/// Divide o comando em programa e argumentos (o formato que o PTY recebe).
pub fn split_command(command: &[String]) -> Option<(&str, &[String])> {
    let (program, args) = command.split_first()?;
    Some((program.as_str(), args))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<LaunchArgs, LaunchArgsError> {
        LaunchArgs::parse(args, Some(Path::new("/home/ana")))
    }

    #[test]
    fn test_no_args_is_not_explicit() {
        let parsed = parse(&[]).unwrap();
        assert_eq!(parsed, LaunchArgs::default());
        assert!(!parsed.is_explicit());
    }

    #[test]
    fn test_dir_separate_and_inline() {
        assert_eq!(parse(&["--dir", "/tmp"]).unwrap().dir, Some("/tmp".into()));
        assert_eq!(parse(&["--dir=/tmp"]).unwrap().dir, Some("/tmp".into()));
        assert_eq!(
            parse(&["--working-directory", "/srv"]).unwrap().dir,
            Some("/srv".into())
        );
        assert_eq!(
            parse(&["--working-directory=/srv"]).unwrap().dir,
            Some("/srv".into())
        );
    }

    #[test]
    fn test_relative_dir_resolves_against_caller() {
        assert_eq!(
            parse(&["--dir", "src"]).unwrap().dir,
            Some("/home/ana/src".into())
        );
        let no_base = LaunchArgs::parse(["--dir", "src"], None).unwrap();
        assert_eq!(no_base.dir, Some("src".into()));
    }

    #[test]
    fn test_exec_takes_the_rest_as_command() {
        let parsed = parse(&["--dir=/tmp", "-e", "htop", "-d", "5", "--dir", "x"]).unwrap();
        assert_eq!(parsed.dir, Some("/tmp".into()));
        assert_eq!(
            parsed.command,
            Some(vec![
                "htop".to_string(),
                "-d".into(),
                "5".into(),
                "--dir".into(),
                "x".into()
            ])
        );
        assert!(parsed.is_explicit());
    }

    #[test]
    fn test_xdg_terminal_exec_order() {
        // xdg-terminal-exec monta: <terminal> <X-TerminalArgDir> <dir> <X-TerminalArgExec> <cmd>
        let parsed = parse(&["--dir", "/tmp", "-e", "htop"]).unwrap();
        assert_eq!(parsed.dir, Some("/tmp".into()));
        assert_eq!(parsed.command, Some(vec!["htop".to_string()]));
    }

    #[test]
    fn test_long_command_alias() {
        let parsed = parse(&["--command", "nvim", "a.txt"]).unwrap();
        assert_eq!(
            parsed.command,
            Some(vec!["nvim".to_string(), "a.txt".into()])
        );
    }

    #[test]
    fn test_other_flags_are_ignored() {
        let parsed = parse(&["--server", "--dir", "/tmp"]).unwrap();
        assert_eq!(parsed.dir, Some("/tmp".into()));
        assert_eq!(parsed.command, None);
        // `--directory` não é `--dir=`.
        assert_eq!(parse(&["--directory"]).unwrap().dir, None);
    }

    #[test]
    fn test_missing_values_are_errors() {
        assert_eq!(parse(&["-e"]), Err(LaunchArgsError::MissingCommand));
        assert_eq!(
            parse(&["--dir"]),
            Err(LaunchArgsError::MissingDir("--dir".into()))
        );
        assert_eq!(
            parse(&["--dir="]),
            Err(LaunchArgsError::MissingDir("--dir".into()))
        );
        assert_eq!(
            parse(&["--working-directory"]),
            Err(LaunchArgsError::MissingDir("--working-directory".into()))
        );
    }

    #[test]
    fn test_cwd_or_prefers_dir() {
        let parsed = parse(&["--dir", "/tmp"]).unwrap();
        assert_eq!(parsed.cwd_or(Some("/home".into())), Some("/tmp".into()));
        let parsed = parse(&[]).unwrap();
        assert_eq!(parsed.cwd_or(Some("/home".into())), Some("/home".into()));
    }

    #[test]
    fn test_split_command() {
        let command = vec!["htop".to_string(), "-d".into(), "5".into()];
        let (program, args) = split_command(&command).unwrap();
        assert_eq!(program, "htop");
        assert_eq!(args, ["-d".to_string(), "5".into()]);
        assert!(split_command(&[]).is_none());
    }

    #[test]
    fn test_desktop_entry_announces_dir_and_exec() {
        let desktop = include_str!("../../packaging/linux/code-terminal.desktop");
        // O que o xdg-terminal-exec usa para montar a linha de comando.
        assert!(desktop.lines().any(|line| line == "X-TerminalArgExec=-e"));
        assert!(desktop.lines().any(|line| line == "X-TerminalArgDir=--dir"));
        assert!(desktop
            .lines()
            .any(|line| line.starts_with("Categories=") && line.contains("TerminalEmulator;")));
    }
}

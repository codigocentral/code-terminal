//! Aviso de versão nova (GL-169-29).
//!
//! Uma consulta HTTPS à release pública mais recente, ao abrir e a cada
//! [`CHECK_INTERVAL`]. Nada é baixado nem instalado aqui: o aviso leva à página
//! da release. Sem rede ou com resposta inválida, a checagem automática fica
//! em silêncio.

use std::path::{Path, PathBuf};
use std::time::Duration;

use parking_lot::Mutex;
use serde::Deserialize;

/// Release pública mais recente (não traz rascunho nem pré-lançamento).
pub const LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/codigocentral/code-terminal/releases/latest";

/// Só páginas daqui são abertas pelo aviso.
const RELEASE_PAGE_PREFIX: &str = "https://github.com/codigocentral/code-terminal/releases/";

/// Intervalo entre as checagens automáticas.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// Limite da resposta: a release atual tem menos de 20 KB.
const MAX_RESPONSE_BYTES: usize = 512 * 1024;

/// Versão `maior.menor.correção`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u64, u64, u64);

impl Version {
    /// Lê `1.2.3` ou `v1.2.3`. Sufixo de pré-lançamento não é aceito.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut next = || {
            let part = parts.next()?;
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            part.parse().ok()
        };
        let version = Self(next()?, next()?, next()?);
        parts.next().is_none().then_some(version)
    }

    /// A versão deste binário.
    pub fn current() -> Option<Self> {
        Self::parse(env!("CARGO_PKG_VERSION"))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Debug, Deserialize)]
struct ReleaseResponse {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

/// Uma versão publicada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    /// Página da release (novidades e downloads).
    pub page: String,
}

/// Por que a checagem não deu resposta.
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error("network: {0}")]
    Network(#[from] reqwest::Error),
    #[error("runtime: {0}")]
    Runtime(#[from] std::io::Error),
    #[error("HTTP {0}")]
    Status(u16),
    #[error("invalid release response")]
    Invalid,
}

/// Página de release deste projeto, sem caractere que o `cmd /c start` do
/// Windows ou outro shell interprete.
fn is_release_page(url: &str) -> bool {
    url.strip_prefix(RELEASE_PAGE_PREFIX).is_some_and(|rest| {
        rest.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'-' | b'_'))
    })
}

/// Lê a resposta da API de releases.
pub fn parse_release(body: &[u8]) -> Result<Release, UpdateError> {
    let response: ReleaseResponse =
        serde_json::from_slice(body).map_err(|_| UpdateError::Invalid)?;
    if response.draft || response.prerelease || !is_release_page(&response.html_url) {
        return Err(UpdateError::Invalid);
    }
    Ok(Release {
        version: Version::parse(&response.tag_name).ok_or(UpdateError::Invalid)?,
        page: response.html_url,
    })
}

/// Consulta `url` (bloqueia: chame numa thread de fundo).
pub fn fetch_release(url: &str) -> Result<Release, UpdateError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .user_agent(concat!("code-terminal/", env!("CARGO_PKG_VERSION")))
            .build()?;
        let mut response = client
            .get(url)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(UpdateError::Status(response.status().as_u16()));
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
                return Err(UpdateError::Invalid);
            }
            body.extend_from_slice(&chunk);
        }
        parse_release(&body)
    })
}

/// O que o processo sabe sobre atualizações (vale para todas as janelas).
#[derive(Debug, Default)]
pub struct UpdateState {
    available: Option<Release>,
    dismissed: Option<Version>,
}

impl UpdateState {
    /// Guarda o resultado de uma checagem. `true` se há versão mais nova.
    pub fn record(&mut self, current: Version, release: Release) -> bool {
        let newer = release.version > current;
        self.available = newer.then_some(release);
        newer
    }

    /// A versão a avisar, se não foi dispensada.
    pub fn notice(&self) -> Option<&Release> {
        self.available
            .as_ref()
            .filter(|release| self.dismissed.is_none_or(|seen| release.version > seen))
    }

    /// "Depois": não avisa mais desta versão.
    pub fn dismiss(&mut self) -> Option<Version> {
        let version = self.available.as_ref()?.version;
        self.dismissed = Some(version);
        Some(version)
    }
}

static STATE: Mutex<UpdateState> = Mutex::new(UpdateState {
    available: None,
    dismissed: None,
});

/// Release a avisar nesta janela.
pub fn notice() -> Option<Release> {
    STATE.lock().notice().cloned()
}

/// Anuncia uma versão de exemplo, sem consultar a rede (prints do snapshot).
pub(crate) fn show_example() -> Release {
    let release = Release {
        version: Version(9, 0, 0),
        page: format!("{RELEASE_PAGE_PREFIX}tag/v9.0.0"),
    };
    STATE.lock().available = Some(release.clone());
    release
}

/// Dispensa a versão avisada e lembra da escolha entre execuções.
pub fn dismiss() {
    let Some(version) = STATE.lock().dismiss() else {
        return;
    };
    if let Some(path) = dismissed_path() {
        if let Err(e) = write_dismissed(&path, version) {
            tracing::warn!(error = %e, "Could not remember the dismissed update");
        }
    }
}

/// Resultado da checagem pedida pelo usuário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckOutcome {
    Available(Release),
    UpToDate,
    Failed,
}

/// Consulta agora e atualiza o aviso (bloqueia).
pub fn check_now() -> CheckOutcome {
    let Some(current) = Version::current() else {
        return CheckOutcome::Failed;
    };
    match fetch_release(LATEST_RELEASE_URL) {
        Ok(release) => {
            if STATE.lock().record(current, release.clone()) {
                CheckOutcome::Available(release)
            } else {
                CheckOutcome::UpToDate
            }
        }
        Err(e) => {
            tracing::debug!(error = %e, "Update check failed");
            CheckOutcome::Failed
        }
    }
}

/// Liga a checagem automática numa thread que dorme entre as consultas.
/// `enabled` é relido antes de cada uma; `on_available` acorda a janela.
pub fn start_background_checks(
    enabled: impl Fn() -> bool + Send + 'static,
    on_available: impl Fn() + Send + 'static,
) {
    let spawned = std::thread::Builder::new()
        .name("update-check".into())
        .spawn(move || {
            if let Some(path) = dismissed_path() {
                STATE.lock().dismissed = read_dismissed(&path);
            }
            loop {
                if enabled() && matches!(check_now(), CheckOutcome::Available(_)) {
                    on_available();
                }
                std::thread::sleep(CHECK_INTERVAL);
            }
        });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "Could not start the update check");
    }
}

fn dismissed_path() -> Option<PathBuf> {
    Some(
        dirs::data_local_dir()?
            .join("code-terminal")
            .join("update-dismissed"),
    )
}

fn read_dismissed(path: &Path) -> Option<Version> {
    Version::parse(&std::fs::read_to_string(path).ok()?)
}

fn write_dismissed(path: &Path, version: Version) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, version.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    fn body(tag: &str, page: &str, extra: &str) -> String {
        format!(r#"{{"tag_name":"{tag}","html_url":"{page}"{extra}}}"#)
    }

    fn page(tag: &str) -> String {
        format!("{RELEASE_PAGE_PREFIX}tag/{tag}")
    }

    fn release(tag: &str) -> Release {
        parse_release(body(tag, &page(tag), "").as_bytes()).unwrap()
    }

    /// Servidor de uma resposta só.
    fn serve(response: Vec<u8>) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/latest", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0u8; 4096];
            let _ = stream.read(&mut buffer);
            let _ = stream.write_all(&response);
        });
        url
    }

    fn http(status: &str, body: &str) -> Vec<u8> {
        format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .into_bytes()
    }

    #[test]
    fn versions_compare_by_number() {
        let parse = |text| Version::parse(text).unwrap();
        assert!(parse("0.1.10") > parse("0.1.9"));
        assert!(parse("v1.0.0") > parse("0.99.99"));
        assert_eq!(parse("v0.1.3").to_string(), "0.1.3");
        for invalid in ["", "1.2", "1.2.3.4", "1.2.3-beta", "1..3", "+1.2.3", "x"] {
            assert_eq!(Version::parse(invalid), None, "{invalid}");
        }
        assert!(Version::current().is_some());
    }

    #[test]
    fn release_rejects_foreign_pages_drafts_and_garbage() {
        assert_eq!(release("v0.2.0").version, Version(0, 2, 0));
        let ok = page("v0.2.0");
        for bad in [
            body("v0.2.0", "https://example.com/releases/tag/v0.2.0", ""),
            body("v0.2.0", &format!("{ok}&calc"), ""),
            body("v0.2.0", &ok, r#","draft":true"#),
            body("v0.2.0", &ok, r#","prerelease":true"#),
            body("nightly", &ok, ""),
            "<html>".to_string(),
        ] {
            assert!(parse_release(bad.as_bytes()).is_err(), "{bad}");
        }
    }

    #[test]
    fn notice_only_for_newer_and_not_dismissed_versions() {
        let current = Version(0, 1, 3);
        let mut state = UpdateState::default();
        assert!(!state.record(current, release("v0.1.3")));
        assert!(!state.record(current, release("v0.1.2")));
        assert_eq!(state.notice(), None);

        assert!(state.record(current, release("v0.1.4")));
        assert_eq!(state.notice(), Some(&release("v0.1.4")));
        assert_eq!(state.dismiss(), Some(Version(0, 1, 4)));
        assert_eq!(state.notice(), None);

        // A versão seguinte volta a avisar.
        assert!(state.record(current, release("v0.1.5")));
        assert_eq!(state.notice(), Some(&release("v0.1.5")));
    }

    #[test]
    fn dismissed_version_survives_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("code-terminal").join("update-dismissed");
        assert_eq!(read_dismissed(&path), None);
        write_dismissed(&path, Version(0, 2, 0)).unwrap();
        assert_eq!(read_dismissed(&path), Some(Version(0, 2, 0)));
    }

    #[test]
    fn fetch_reads_the_release_and_reports_errors() {
        let url = serve(http("200 OK", &body("v0.2.0", &page("v0.2.0"), "")));
        assert_eq!(fetch_release(&url).unwrap(), release("v0.2.0"));

        let url = serve(http("403 Forbidden", "{}"));
        assert!(matches!(fetch_release(&url), Err(UpdateError::Status(403))));

        let url = serve(http("200 OK", &" ".repeat(MAX_RESPONSE_BYTES + 1)));
        assert!(matches!(fetch_release(&url), Err(UpdateError::Invalid)));
    }
}

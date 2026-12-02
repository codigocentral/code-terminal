//! Transporte local de uso único para a senha da chave pedida pelo OpenSSH.

use std::ffi::OsStr;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Weak;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const ENDPOINT: &str = "CODE_TERMINAL_ASKPASS_ENDPOINT";
// O identificador enviado por essa variável é aleatório e vale para uma conexão.
const REQUEST_ID_ENV: &str = "CODE_TERMINAL_ASKPASS_REQUEST_ID";
const KEY: &str = "CODE_TERMINAL_ASKPASS_KEY";
const TIMEOUT: Duration = Duration::from_secs(2);
pub(crate) const MAX_PASSPHRASE_BYTES: usize = 1022;

pub(crate) struct Askpass {
    listener: TcpListener,
    token: uuid::Uuid,
    pub(crate) env: [(String, String); 5],
}

impl Askpass {
    pub(crate) fn new(key: &str) -> io::Result<Self> {
        let helper = std::env::current_exe()?
            .into_os_string()
            .into_string()
            .map_err(|_| io::Error::other("The app path must be valid Unicode"))?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let token = uuid::Uuid::new_v4();
        let env = [
            ("SSH_ASKPASS".into(), helper),
            ("SSH_ASKPASS_REQUIRE".into(), "force".into()),
            (ENDPOINT.into(), listener.local_addr()?.to_string()),
            (REQUEST_ID_ENV.into(), token.to_string()),
            (KEY.into(), key.into()),
        ];
        Ok(Self {
            listener,
            token,
            env,
        })
    }

    pub(crate) fn start(
        self,
        passphrase: Zeroizing<String>,
        running: Weak<AtomicBool>,
    ) -> io::Result<()> {
        crate::utils::spawn_named("ssh-askpass", move || {
            let deadline = Instant::now() + Duration::from_secs(120);
            while Instant::now() < deadline
                && running
                    .upgrade()
                    .is_some_and(|flag| flag.load(Ordering::Relaxed))
            {
                match self.listener.accept() {
                    Ok((mut stream, _)) => {
                        let mut received = [0; 16];
                        if stream.set_read_timeout(Some(TIMEOUT)).is_ok()
                            && stream.read_exact(&mut received).is_ok()
                            && &received == self.token.as_bytes()
                        {
                            let _ = stream.set_write_timeout(Some(TIMEOUT));
                            let _ = stream.write_all(passphrase.as_bytes());
                            break;
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(25));
                    }
                    Err(_) => break,
                }
            }
        })?;
        Ok(())
    }
}

fn is_key_prompt(prompt: &OsStr, key: &str) -> bool {
    // OpenSSH limits the path in its private-key prompt to 100 bytes.
    let key = key.as_bytes();
    prompt
        .as_encoded_bytes()
        .strip_prefix(b"Enter passphrase for key '")
        .and_then(|path| path.strip_suffix(b"': "))
        .is_some_and(|path| path == &key[..key.len().min(100)])
}

fn request_passphrase(endpoint: SocketAddr, token: uuid::Uuid) -> io::Result<Zeroizing<Vec<u8>>> {
    if endpoint.ip() != Ipv4Addr::LOCALHOST {
        return Err(io::Error::other("Invalid SSH askpass endpoint"));
    }
    let mut stream = TcpStream::connect_timeout(&endpoint, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.write_all(token.as_bytes())?;
    let mut reply = Zeroizing::new(Vec::with_capacity(MAX_PASSPHRASE_BYTES));
    stream
        .take(MAX_PASSPHRASE_BYTES as u64)
        .read_to_end(&mut reply)?;
    if reply.is_empty() {
        return Err(io::Error::other(
            "The SSH passphrase is no longer available",
        ));
    }
    Ok(reply)
}

/// Responde ao OpenSSH antes de inicializar a janela, os logs ou o shell.
#[doc(hidden)]
pub fn run_if_requested() -> Option<io::Result<()>> {
    let endpoint: SocketAddr = std::env::var(ENDPOINT).ok()?.parse().ok()?;
    let token: uuid::Uuid = std::env::var(REQUEST_ID_ENV).ok()?.parse().ok()?;
    let key = std::env::var(KEY).ok()?;
    let mut args = std::env::args_os().skip(1);
    let prompt = args.next()?;
    if args.next().is_some() {
        return None;
    }
    Some(answer(&prompt, &key, endpoint, token))
}

fn answer(prompt: &OsStr, key: &str, endpoint: SocketAddr, token: uuid::Uuid) -> io::Result<()> {
    let hint = std::env::var("SSH_ASKPASS_PROMPT").ok();
    // O OpenSSH pode chamar o helper só para avisar que uma chave física precisa de toque.
    if hint.as_deref() == Some("none") {
        eprintln!("{}", prompt.to_string_lossy());
        return Ok(());
    }
    let mut output = io::stdout().lock();
    if hint.as_deref() != Some("confirm") && is_key_prompt(prompt, key) {
        if let Ok(passphrase) = request_passphrase(endpoint, token) {
            output.write_all(&passphrase)?;
            return output.write_all(b"\n");
        }
    }

    // Confirmação de host e novas tentativas continuam no TTY local.
    let reply = Zeroizing::new(rpassword::prompt_password(prompt.to_string_lossy())?);
    let text = if hint.as_deref() == Some("confirm") && reply.is_empty() {
        "no"
    } else {
        &reply
    };
    output.write_all(text.as_bytes())?;
    output.write_all(b"\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn only_the_exact_private_key_prompt_matches() {
        let key = "/some path/key";
        assert!(is_key_prompt(
            OsStr::new("Enter passphrase for key '/some path/key': "),
            key
        ));
        assert!(!is_key_prompt(
            OsStr::new("Enter passphrase for key '/some path/other': "),
            key
        ));
        assert!(!is_key_prompt(
            OsStr::new("Are you sure you want to continue connecting? "),
            key
        ));
    }

    #[test]
    fn passphrase_is_redeemed_once_and_requires_token() {
        let broker = Askpass::new("/some path/key").unwrap();
        let endpoint = broker.listener.local_addr().unwrap();
        let token = broker.token;
        let running = Arc::new(AtomicBool::new(true));
        broker
            .start(
                Zeroizing::new("test passphrase".into()),
                Arc::downgrade(&running),
            )
            .unwrap();
        assert!(request_passphrase(endpoint, uuid::Uuid::new_v4()).is_err());
        assert_eq!(
            &*request_passphrase(endpoint, token).unwrap(),
            b"test passphrase"
        );
        assert!(request_passphrase(endpoint, token).is_err());
    }
}

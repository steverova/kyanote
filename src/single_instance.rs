//! One running Kyanote per user: a second launch forwards its request to the first window.
//!
//! Unix uses a socket in `$XDG_RUNTIME_DIR` (or the temp dir); Windows uses a loopback TCP
//! port. `--new-instance` bypasses this and is what "Open in new window" passes.

use std::path::PathBuf;

use rune::{AppHandle, Tx};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Forwarded {
    Focus,
    Open {
        vault: Option<PathBuf>,
        note: Option<String>,
    },
}

impl Forwarded {
    fn encode(&self) -> String {
        match self {
            Forwarded::Focus => "focus\n".into(),
            Forwarded::Open { vault, note } => format!(
                "open\n{}\n{}\n",
                vault
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default(),
                note.as_deref().unwrap_or_default()
            ),
        }
    }

    fn decode(text: &str) -> Option<Forwarded> {
        let mut lines = text.lines();
        match lines.next()? {
            "focus" => Some(Forwarded::Focus),
            "open" => {
                let vault = lines.next().unwrap_or_default();
                let note = lines.next().unwrap_or_default();
                Some(Forwarded::Open {
                    vault: (!vault.is_empty()).then(|| PathBuf::from(vault)),
                    note: (!note.is_empty()).then(|| note.to_string()),
                })
            }
            _ => None,
        }
    }
}

pub fn start<S: 'static>(
    handle: AppHandle<S>,
    apply: fn(&mut S, &mut Tx, Forwarded),
    forwarded: Forwarded,
) -> bool {
    #[cfg(unix)]
    {
        unix::start(handle, apply, forwarded)
    }
    #[cfg(not(unix))]
    {
        tcp::start(handle, apply, forwarded)
    }
}

fn dispatch<S: 'static>(handle: &AppHandle<S>, apply: fn(&mut S, &mut Tx, Forwarded), text: &str) {
    let Some(forwarded) = Forwarded::decode(text) else {
        return;
    };
    let handle = handle.clone();
    handle.update(move |state, tx| apply(state, tx, forwarded));
    handle.open();
    handle.focus();
}

#[cfg(unix)]
mod unix {
    use std::io::{Read, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};

    use super::{Forwarded, dispatch};
    use rune::{AppHandle, Tx};

    fn socket_path() -> PathBuf {
        let base = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let user = std::env::var("USER")
            .or_else(|_| std::env::var("LOGNAME"))
            .unwrap_or_else(|_| "user".into());
        base.join(format!("kyanote-dev-{user}.sock"))
    }

    fn forward(path: &Path, payload: &str) -> bool {
        UnixStream::connect(path)
            .ok()
            .is_some_and(|mut stream| stream.write_all(payload.as_bytes()).is_ok())
    }

    pub fn start<S: 'static>(
        handle: AppHandle<S>,
        apply: fn(&mut S, &mut Tx, Forwarded),
        forwarded: Forwarded,
    ) -> bool {
        let path = socket_path();
        let payload = forwarded.encode();
        if forward(&path, &payload) {
            return false;
        }
        let listener = match UnixListener::bind(&path) {
            Ok(listener) => listener,
            Err(_) => {
                if forward(&path, &payload) {
                    return false;
                }
                let _ = std::fs::remove_file(&path);
                match UnixListener::bind(&path) {
                    Ok(listener) => listener,
                    Err(_) => return true,
                }
            }
        };
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                let mut text = String::new();
                let _ = stream.read_to_string(&mut text);
                dispatch(&handle, apply, &text);
            }
        });
        true
    }
}

#[cfg(not(unix))]
mod tcp {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::time::Duration;

    use super::{Forwarded, dispatch};
    use rune::{AppHandle, Tx};

    const PORT: u16 = 47_822;

    fn addr() -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], PORT))
    }

    fn forward(payload: &str) -> bool {
        TcpStream::connect_timeout(&addr(), Duration::from_millis(500))
            .ok()
            .is_some_and(|mut stream| stream.write_all(payload.as_bytes()).is_ok())
    }

    pub fn start<S: 'static>(
        handle: AppHandle<S>,
        apply: fn(&mut S, &mut Tx, Forwarded),
        forwarded: Forwarded,
    ) -> bool {
        let payload = forwarded.encode();
        if forward(&payload) {
            return false;
        }
        let listener = match TcpListener::bind(addr()) {
            Ok(listener) => listener,
            Err(_) => {
                if forward(&payload) {
                    return false;
                }
                return true;
            }
        };
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let mut text = String::new();
                let _ = stream.read_to_string(&mut text);
                dispatch(&handle, apply, &text);
            }
        });
        true
    }
}

pub fn enabled() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--new-instance") {
        return false;
    }
    if std::env::var_os("RUNE_DEV_GUARDED").is_some() || std::env::var_os("RUNE_HOT").is_some() {
        return false;
    }
    const HEADLESS: &[&str] = &[
        "--snap",
        "--tree",
        "--script",
        "--list-scenes",
        "--list-windows",
        "--trace",
        "--strip",
        "--video",
        "--html",
        "--desktop",
        "--frames",
        "--duration",
        "--playground",
    ];
    !args.iter().any(|arg| HEADLESS.contains(&arg.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwarded_round_trips() {
        for value in [
            Forwarded::Focus,
            Forwarded::Open {
                vault: Some(PathBuf::from("/tmp/vault")),
                note: Some("Nota.md".into()),
            },
            Forwarded::Open {
                vault: None,
                note: None,
            },
        ] {
            assert_eq!(Forwarded::decode(&value.encode()), Some(value));
        }
    }
}

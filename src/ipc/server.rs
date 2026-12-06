use super::protocol::{Cmd, Endpoint, Request, State};
use crate::config::data_dir;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

pub trait Handler: Send + Sync + 'static {
    fn handle(&self, cmd: Cmd, since: u64) -> State;
}

fn random_token() -> String {
    let rnd = |_| RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", rnd(0), rnd(1))
}

/// Binds a loopback port, publishes it in `daemon.json` and serves in background threads.
pub fn serve(handler: Arc<dyn Handler>) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let token = random_token();
    let endpoint = Endpoint { port: listener.local_addr()?.port(), token: token.clone() };
    std::fs::create_dir_all(data_dir())?;
    std::fs::write(data_dir().join("daemon.json"), serde_json::to_string(&endpoint)?)?;

    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (handler, token) = (handler.clone(), token.clone());
            std::thread::spawn(move || connection(stream, handler, &token));
        }
    });
    Ok(())
}

fn connection(stream: TcpStream, handler: Arc<dyn Handler>, token: &str) {
    let Ok(read_half) = stream.try_clone() else { return };
    let mut writer = stream;
    for line in BufReader::new(read_half).lines() {
        let Ok(line) = line else { break };
        let Ok(req) = serde_json::from_str::<Request>(&line) else { break };
        if req.token != token {
            break;
        }
        let state = handler.handle(req.command, req.since);
        let Ok(mut out) = serde_json::to_string(&state) else { break };
        out.push('\n');
        if writer.write_all(out.as_bytes()).is_err() {
            break;
        }
    }
}

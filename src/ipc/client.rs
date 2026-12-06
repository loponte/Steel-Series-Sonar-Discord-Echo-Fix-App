use super::protocol::{Cmd, Endpoint, Request, State};
use crate::config::data_dir;
use std::io::{BufRead, BufReader, Error, ErrorKind, Result, Write};
use std::net::TcpStream;
use std::time::Duration;

pub struct Client {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    token: String,
}

impl Client {
    pub fn connect() -> Result<Self> {
        let json = std::fs::read_to_string(data_dir().join("daemon.json"))?;
        let ep: Endpoint = serde_json::from_str(&json).map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
        let stream = TcpStream::connect_timeout(&([127, 0, 0, 1], ep.port).into(), Duration::from_millis(800))?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        Ok(Self { reader: BufReader::new(stream.try_clone()?), writer: stream, token: ep.token })
    }

    pub fn send(&mut self, command: Cmd, since: u64) -> Result<State> {
        let req = Request { token: self.token.clone(), since, command };
        let mut line = serde_json::to_string(&req).map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
        line.push('\n');
        self.writer.write_all(line.as_bytes())?;
        let mut resp = String::new();
        if self.reader.read_line(&mut resp)? == 0 {
            return Err(Error::new(ErrorKind::UnexpectedEof, "daemon closed the connection"));
        }
        serde_json::from_str(&resp).map_err(|e| Error::new(ErrorKind::InvalidData, e))
    }
}

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    process::Command,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

const PAGE: &[u8] = include_bytes!("../../../site/index.html");
const CODEC: &[u8] = include_bytes!("../../../site/haylou.wasm");
const HOST: &str = "127.0.0.1:49663";
const URL: &str = "http://127.0.0.1:49663";
const LIMIT: usize = 8192;
pub type Request = (Value, Instant, SyncSender<Result<(), &'static str>>);

pub fn open() -> io::Result<()> {
    let mut hash = Sha256::new();
    hash.update(PAGE);
    hash.update(CODEC);
    let digest = format!("{:x}", hash.finalize());
    let folder = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Haylou Studio")
        .join("Hello App")
        .join(digest);
    fs::create_dir_all(&folder)?;
    let page = folder.join("Hello App.html");
    let source = std::str::from_utf8(PAGE).map_err(io::Error::other)?;
    let embedded = format!("<script>window.haylouEmbeddedCodec = {:?};</script>", CODEC);
    let standalone = source.replacen("<script>", &format!("{embedded}<script>"), 1);
    if fs::read(&page).as_deref().ok() != Some(standalone.as_bytes()) {
        fs::write(&page, standalone)?;
    }
    Command::new("explorer.exe").arg(page).spawn()?;
    Ok(())
}

pub struct Server {
    stop: Arc<AtomicBool>,
    receiver: Receiver<Request>,
    snapshot: Arc<Mutex<Vec<u8>>>,
}

impl Server {
    pub fn start(ctx: eframe::egui::Context) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 49663))?;
        listener.set_nonblocking(true)?;
        let stop = Arc::new(AtomicBool::new(false));
        let snapshot = Arc::new(Mutex::new(b"{}".to_vec()));
        let (sender, receiver) = mpsc::sync_channel(8);
        let worker_stop = stop.clone();
        let worker_snapshot = snapshot.clone();
        thread::spawn(move || {
            while !worker_stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_read_timeout(Some(Duration::from_millis(700)));
                        let _ = stream.set_write_timeout(Some(Duration::from_millis(700)));
                        let _ = respond(&mut stream, &worker_snapshot, &sender, &ctx, &worker_stop);
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(40))
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Self {
            stop,
            receiver,
            snapshot,
        })
    }

    pub fn show(&self) -> io::Result<()> {
        Command::new("explorer.exe")
            .arg(format!("{URL}/#advanced"))
            .spawn()?;
        Ok(())
    }

    pub fn pending(&self) -> Vec<Request> {
        self.receiver.try_iter().take(8).collect()
    }

    pub fn update(&self, state: Value) {
        if let (Ok(serialized), Ok(mut snapshot)) =
            (serde_json::to_vec(&state), self.snapshot.lock())
        {
            *snapshot = serialized;
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

struct HttpRequest {
    method: String,
    path: String,
    headers: std::collections::BTreeMap<String, String>,
    data: Vec<u8>,
}

impl HttpRequest {
    fn read(stream: &mut TcpStream) -> Option<Self> {
        let mut reader = stream.take(LIMIT as u64);
        let mut data = Vec::new();
        let mut byte = [0];
        // A strict size limit and a wall-time limit prevent slow connections blocking the bridge.
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        loop {
            if std::time::Instant::now() >= deadline || reader.read(&mut byte).ok()? != 1 {
                return None;
            }
            data.push(byte[0]);
            if data.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        let mut lines = std::str::from_utf8(&data).ok()?.split("\r\n");
        let mut request_line = lines.next()?.split_ascii_whitespace();
        let method = request_line.next()?.to_owned();
        let path = request_line.next()?.to_owned();
        if request_line.next()? != "HTTP/1.1" || request_line.next().is_some() {
            return None;
        }
        let mut headers = std::collections::BTreeMap::new();
        for line in lines.filter(|line| !line.is_empty()) {
            let (key, value) = line.split_once(':')?;
            if headers
                .insert(key.to_ascii_lowercase(), value.trim().to_owned())
                .is_some()
            {
                return None;
            }
        }
        if headers.contains_key("transfer-encoding") {
            return None;
        }
        let length: usize = headers
            .get("content-length")
            .map_or(Some(0), |n| n.parse().ok())?;
        if length > 2048 || length as u64 > reader.limit() {
            return None;
        }
        let mut body = Vec::new();
        let mut chunk = [0; 256];
        while body.len() < length {
            if std::time::Instant::now() >= deadline {
                return None;
            }
            let limit = (length - body.len()).min(chunk.len());
            let count = reader.read(&mut chunk[..limit]).ok()?;
            if count == 0 {
                return None;
            }
            body.extend_from_slice(&chunk[..count]);
        }
        Some(Self {
            method,
            path,
            headers,
            data: body,
        })
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }

    fn local_api(&self) -> bool {
        self.header("host") == Some(HOST)
            && self.header("x-hello-studio") == Some("1")
            && self.header("origin").is_none_or(|origin| origin == URL)
            && self
                .header("sec-fetch-site")
                .is_none_or(|site| site == "same-origin")
    }
}

fn reply(stream: &mut TcpStream, status: &str, mime: &str, data: &[u8]) -> io::Result<()> {
    write!(stream,
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\n\r\n",
        data.len()
    )?;
    stream.write_all(data)
}

fn respond(
    stream: &mut TcpStream,
    snapshot: &Mutex<Vec<u8>>,
    sender: &SyncSender<Request>,
    ctx: &eframe::egui::Context,
    stop: &AtomicBool,
) -> io::Result<()> {
    let Some(req) = HttpRequest::read(stream) else {
        return reply(stream, "400 Bad Request", "text/plain", b"Bad request");
    };
    if stop.load(Ordering::Relaxed) || req.header("host") != Some(HOST) {
        return reply(stream, "403 Forbidden", "text/plain", b"Local Studio only");
    }
    const JSON: &str = "application/json";
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => reply(stream, "200 OK", "text/html; charset=utf-8", PAGE),
        ("GET", "/haylou.wasm") => reply(stream, "200 OK", "application/wasm", CODEC),
        ("GET", "/api/state") if req.local_api() => {
            let state = snapshot
                .lock()
                .map_err(|_| io::Error::other("snapshot unavailable"))?;
            reply(stream, "200 OK", JSON, &state)
        }
        ("POST", "/api/action")
            if req.local_api()
                && req.header("origin") == Some(URL)
                && req.header("content-type") == Some(JSON) =>
        {
            let Ok(command) = serde_json::from_slice::<Value>(&req.data) else {
                return reply(
                    stream,
                    "400 Bad Request",
                    JSON,
                    br#"{"error":"invalid_request"}"#,
                );
            };
            let (tx, rx) = mpsc::sync_channel(1);
            if sender
                .try_send((command, Instant::now() + Duration::from_secs(2), tx))
                .is_err()
            {
                return reply(
                    stream,
                    "503 Service Unavailable",
                    JSON,
                    br#"{"error":"studio_busy"}"#,
                );
            }
            ctx.request_repaint();
            let result = rx
                .recv_timeout(Duration::from_secs(2))
                .unwrap_or(Err("studio_unavailable"));
            match result {
                Ok(()) => reply(stream, "200 OK", JSON, br#"{"ok":true}"#),
                Err(error) => reply(
                    stream,
                    "409 Conflict",
                    JSON,
                    json!({"error":error}).to_string().as_bytes(),
                ),
            }
        }
        _ => reply(stream, "404 Not Found", "text/plain", b"Not found"),
    }
}

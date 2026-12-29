//! The helper server: lets a page the user has open load Bonsai's script and post back to the agent, which waits for a
//! post with a poll. It trusts neither the page nor anything else that can reach the port. `clippy.toml` refuses socket
//! code outside this module.
#![expect(clippy::disallowed_types)]

use std::collections::VecDeque;
use std::ffi::OsStr;
use std::fs::File;
use std::io::ErrorKind::{Interrupted, TimedOut, WouldBlock};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, Shutdown, TcpListener, TcpStream};
use std::process::ExitCode;
use std::str::FromStr;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use serde_json::json;

const SCRIPT: &str = include_str!("page.js");
/// Room for the cookies of every app on this machine, which a browser sends to all its ports.
const LARGEST_HEAD: u64 = 16 << 10;
const LARGEST_BODY: u64 = 64 << 10;
/// For all that is read from one connection.
const CONNECTION_TIME: Duration = Duration::from_secs(2);
/// How many connections are open at once. Any more wait for one of them to end.
const CONNECTIONS: usize = 16;
/// How many posts are kept for the next poll. One more pushes out the oldest. It is not refused, because an agent that
/// reads what is printed never polls, and would get no more posts.
const KEPT: usize = 16;
/// How often a poll looks for a post.
const LOOK: Duration = Duration::from_millis(100);

/// The status line of an answer that refuses a request.
type Refusal = &'static str;
const MALFORMED: Refusal = "400 Bad Request";
const FORBIDDEN: Refusal = "403 Forbidden";
const NOT_FOUND: Refusal = "404 Not Found";
const TOO_SLOW: Refusal = "408 Request Timeout";
const TAKEN: Refusal = "409 Conflict";
const NO_LENGTH: Refusal = "411 Length Required";
const BODY_TOO_LARGE: Refusal = "413 Content Too Large";
const HEAD_TOO_LARGE: Refusal = "431 Request Header Fields Too Large";

/// The argument, if it is an origin written as a browser sends it. Any other would never match, and `null`, which a page
/// with no address of its own sends, would match every such page.
pub fn origin(argument: &OsStr) -> Option<&str> {
    let origin = argument.to_str()?;
    // A browser leaves the scheme's own port out.
    let (address, own_port) = match origin.strip_prefix("http://") {
        Some(address) => (address, 80),
        None => (origin.strip_prefix("https://")?, 443),
    };
    // The other colons of an IPv6 address are inside its brackets.
    let (host, port) = match address.rsplit_once(':') {
        Some((host, port)) if !port.ends_with(']') => (host, Some(port)),
        _ => (address, None),
    };
    let port_fits =
        port.is_none_or(|port| exactly::<u16>(port).is_some_and(|port| port != own_port));
    let host_fits = match host.strip_prefix('[') {
        Some(rest) => exactly::<Ipv6Addr>(rest.strip_suffix(']')?).is_some(),
        None => {
            let known = |byte: u8| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.');
            !host.is_empty() && host.bytes().all(known)
        }
    };
    (port_fits && host_fits).then_some(origin)
}

/// Reads a number or an address, if it is written in the one way a browser writes it.
fn exactly<T: FromStr + ToString>(text: &str) -> Option<T> {
    let value: T = text.parse().ok()?;
    (value.to_string() == text).then_some(value)
}

/// The line of JSON for a post, in printable ASCII only, so that nothing in a page's text can end the line or change how
/// it is shown.
fn line(post: &str) -> String {
    let mut line = String::new();
    for character in json!({ "post": post }).to_string().chars() {
        if matches!(character, ' '..='~') {
            line.push(character);
        } else {
            // Two for a character JSON writes as a surrogate pair.
            for unit in character.encode_utf16(&mut [0; 2]) {
                line += &format!("\\u{unit:04x}");
            }
        }
    }
    line
}

/// Listens until it has accepted no request and held no poll for as long as `idle`, or until a line cannot be printed.
/// The threads that answer only end with the process, so the caller has to exit then.
///
/// Prints one line of JSON with the port and the token, and one for each post.
pub fn serve(
    origin: &str,
    idle: Duration,
    print: impl Fn(&str) -> ExitCode + Send + Sync + 'static,
) -> io::Result<ExitCode> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let mut random = [0; 16];
    File::open("/dev/urandom")?.read_exact(&mut random)?;
    let token = format!("{:032x}", u128::from_ne_bytes(random));
    let session = Session {
        origin: origin.to_owned(),
        hosts: [format!("127.0.0.1:{port}"), format!("localhost:{port}")],
        query: format!("token={token}"),
    };
    let started = print(&json!({ "port": port, "token": token }).to_string());
    if started != ExitCode::SUCCESS {
        return Ok(started);
    }

    let (stop, stopped) = mpsc::channel();
    let server = Arc::new(Server {
        session,
        print,
        stop,
        polling: Mutex::new(()),
        state: Mutex::new(State {
            kept: VecDeque::new(),
            contact: Instant::now(),
        }),
    });
    let listener = Arc::new(listener);
    for _ in 0..CONNECTIONS {
        let (listener, server) = (listener.clone(), server.clone());
        std::thread::spawn(move || {
            for connection in listener.incoming().flatten() {
                server.answer(&connection);
            }
        });
    }
    loop {
        let contact = server.state.lock().unwrap().contact;
        let Some(left) = idle.checked_sub(contact.elapsed()) else {
            return Ok(ExitCode::SUCCESS);
        };
        if let Ok(exit) = stopped.recv_timeout(left) {
            return Ok(exit);
        }
    }
}

/// What the threads that answer share.
struct Server<P> {
    session: Session,
    print: P,
    stop: mpsc::Sender<ExitCode>,
    /// Locked by the poll that is held.
    polling: Mutex<()>,
    state: Mutex<State>,
}

struct State {
    /// The lines of the posts no poll has taken, oldest first.
    kept: VecDeque<String>,
    /// When a request was last accepted, or a held poll's client was last there.
    contact: Instant,
}

impl<P: Fn(&str) -> ExitCode> Server<P> {
    fn answer(&self, connection: &TcpStream) {
        let mut client = BufReader::new(Client {
            connection,
            deadline: Instant::now() + CONNECTION_TIME,
        });
        let request = self.session.read(&mut client);
        if request.is_ok() {
            self.state.lock().unwrap().contact = Instant::now();
        }
        let answer = match request {
            Ok(Request::Script) => Ok((
                "200 OK",
                "Content-Type: text/javascript\r\nCache-Control: no-store\r\n".to_owned(),
                SCRIPT.to_owned(),
            )),
            Ok(Request::Post(text)) => {
                let printed = self.post(line(&text));
                if printed != ExitCode::SUCCESS {
                    let _ = self.stop.send(printed);
                    return;
                }
                let fields = format!("Access-Control-Allow-Origin: {}\r\n", self.session.origin);
                Ok(("204 No Content", fields, String::new()))
            }
            Ok(Request::Poll) => self.poll(connection).map(|line| {
                let fields = "Content-Type: application/json\r\n".to_owned();
                ("200 OK", fields, line + "\n")
            }),
            Err(refusal) => Err(refusal),
        };
        let (status, fields, body) =
            answer.unwrap_or_else(|refusal| (refusal, String::new(), String::new()));
        let answer = format!("HTTP/1.1 {status}\r\nConnection: close\r\n{fields}\r\n{body}");
        // A client that has gone away is no concern of the next one.
        let _ = connection
            .set_write_timeout(Some(CONNECTION_TIME))
            .and_then(|()| (&*connection).write_all(answer.as_bytes()))
            .and_then(|()| connection.shutdown(Shutdown::Write));
        // Closing with something unread would discard the answer before the client reads it.
        let _ = io::copy(&mut client.take(LARGEST_BODY), &mut io::sink());
    }

    /// Prints a post's line and keeps it for a poll, under one lock, so that both have the posts in the same order.
    fn post(&self, line: String) -> ExitCode {
        let mut state = self.state.lock().unwrap();
        let printed = (self.print)(&line);
        if state.kept.len() == KEPT {
            state.kept.pop_front();
        }
        state.kept.push_back(line);
        printed
    }

    /// Waits for as long as the client does, and takes the oldest line that is kept.
    fn poll(&self, mut connection: &TcpStream) -> Result<String, Refusal> {
        let _held = self.polling.try_lock().map_err(|_| TAKEN)?;
        connection
            .set_read_timeout(Some(LOOK))
            .map_err(|_| MALFORMED)?;
        loop {
            // Before each look, so that no line is spent on a client that has gone away. A client has nothing to add to
            // a poll, so anything but silence ends it. Linux interrupts this read when the machine or the process has been
            // suspended and goes on.
            match connection.read(&mut [0]) {
                Err(error) if matches!(error.kind(), WouldBlock | TimedOut | Interrupted) => {}
                _ => return Err(MALFORMED),
            }
            let mut state = self.state.lock().unwrap();
            state.contact = Instant::now();
            if let Some(line) = state.kept.pop_front() {
                return Ok(line);
            }
        }
    }
}

/// A connection whose reads all count against one deadline, so that a client that sends a byte at a time gains nothing.
struct Client<'a> {
    connection: &'a TcpStream,
    deadline: Instant,
}

impl Read for Client<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        // No time left is an error of this call too.
        self.connection.set_read_timeout(Some(
            self.deadline.saturating_duration_since(Instant::now()),
        ))?;
        self.connection.read(buffer)
    }
}

enum Request {
    Script,
    Post(String),
    Poll,
}

/// What a request has to carry.
struct Session {
    origin: String,
    hosts: [String; 2],
    query: String,
}

impl Session {
    fn read(&self, client: &mut impl BufRead) -> Result<Request, Refusal> {
        let mut head = Vec::new();
        let mut lines = client.by_ref().take(LARGEST_HEAD);
        while !head.ends_with(b"\r\n\r\n") {
            match lines.read_until(b'\n', &mut head) {
                Ok(0) if lines.limit() == 0 => return Err(HEAD_TOO_LARGE),
                Ok(0) => return Err(MALFORMED),
                Ok(_) => {}
                Err(_) => return Err(TOO_SLOW),
            }
        }
        // A cookie of another app may hold any byte. The fields that count are compared whole, and no replaced byte matches.
        let head = String::from_utf8_lossy(&head);
        let (request, fields) = head.split_once("\r\n").ok_or(MALFORMED)?;
        let [method, target, "HTTP/1.1"] = request.split(' ').collect::<Vec<_>>()[..] else {
            return Err(MALFORMED);
        };
        let (mut host, mut origin, mut length) = (None, None, None);
        for (name, value) in fields.lines().filter_map(|field| field.split_once(':')) {
            let field = match name.to_ascii_lowercase().as_str() {
                "host" => &mut host,
                "origin" => &mut origin,
                "content-length" => &mut length,
                _ => continue,
            };
            // With two there would be a question of which one counts.
            if field.replace(value.trim()).is_some() {
                return Err(MALFORMED);
            }
        }

        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        // A script tag sends no origin, so the script rests on the host and the token.
        if !self.hosts.iter().any(|own| host == Some(own))
            || origin.is_some_and(|origin| origin != self.origin)
            || query != self.query
        {
            return Err(FORBIDDEN);
        }
        match (method, path) {
            ("GET", "/page.js") => return Ok(Request::Script),
            ("POST", "/post") => {}
            // A browser sends an origin with every POST, so only the agent can take a post, never a page.
            ("POST", "/poll") => {
                return match (origin, length) {
                    (None, None | Some("0")) => Ok(Request::Poll),
                    (None, _) => Err(MALFORMED),
                    _ => Err(FORBIDDEN),
                };
            }
            _ => return Err(NOT_FOUND),
        }
        if origin.is_none() {
            return Err(FORBIDDEN);
        }
        let length: u64 = length
            .and_then(|length| length.parse().ok())
            .ok_or(NO_LENGTH)?;
        if length > LARGEST_BODY {
            return Err(BODY_TOO_LARGE);
        }
        let mut body = Vec::new();
        client
            .take(length)
            .read_to_end(&mut body)
            .map_err(|_| TOO_SLOW)?;
        if body.len() as u64 != length {
            return Err(MALFORMED);
        }
        String::from_utf8(body)
            .map(Request::Post)
            .map_err(|_| MALFORMED)
    }
}

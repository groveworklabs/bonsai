//! The helper server: lets a page the user has open load Bonsai's script and post back to the agent. It trusts neither
//! the page nor anything else that can reach the port. `clippy.toml` refuses socket code outside this module.
#![expect(clippy::disallowed_types)]

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, Shutdown, TcpListener, TcpStream};
use std::process::ExitCode;
use std::str::FromStr;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::json;

const SCRIPT: &str = include_str!("page.js");
/// Room for the cookies of every app on this machine, which a browser sends to all its ports.
const LARGEST_HEAD: u64 = 16 << 10;
const LARGEST_BODY: u64 = 64 << 10;
/// For all that is read from one connection.
/// shortcut: connections are answered one at a time, so each silent client delays the next by this much; give each a
/// thread when the long poll holds one open.
const CONNECTION_TIME: Duration = Duration::from_secs(2);

/// The status line of an answer that refuses a request.
type Refusal = &'static str;
const MALFORMED: Refusal = "400 Bad Request";
const FORBIDDEN: Refusal = "403 Forbidden";
const NOT_FOUND: Refusal = "404 Not Found";
const TOO_SLOW: Refusal = "408 Request Timeout";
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

/// Listens until it has accepted no request for as long as `idle`, or until a line cannot be printed.
///
/// Prints one line of JSON with the port and the token, and one for each post.
pub fn serve(
    origin: &str,
    idle: Duration,
    print: impl Fn(&str) -> ExitCode,
) -> io::Result<ExitCode> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let mut random = [0; 16];
    File::open("/dev/urandom")?.read_exact(&mut random)?;
    let token = format!("{:032x}", u128::from_ne_bytes(random));
    let session = Session {
        origin,
        hosts: [format!("127.0.0.1:{port}"), format!("localhost:{port}")],
        query: format!("token={token}"),
    };
    let started = print(&json!({ "port": port, "token": token }).to_string());
    if started != ExitCode::SUCCESS {
        return Ok(started);
    }

    // The standard library cannot stop waiting for a connection, so a thread waits for them and this one keeps the time.
    let (sender, receiver) = mpsc::sync_channel(0);
    std::thread::spawn(move || {
        listener
            .incoming()
            .flatten()
            .try_for_each(|connection| sender.send(connection))
    });
    let mut accepted = Instant::now();
    while let Some(left) = idle.checked_sub(accepted.elapsed())
        && let Ok(connection) = receiver.recv_timeout(left)
    {
        let mut client = BufReader::new(Client {
            connection: &connection,
            deadline: Instant::now() + CONNECTION_TIME,
        });
        let request = session.read(&mut client);
        if request.is_ok() {
            accepted = Instant::now();
        }
        let (status, fields, body) = match request {
            Ok(Request::Script) => (
                "200 OK",
                "Content-Type: text/javascript\r\nCache-Control: no-store\r\n".to_owned(),
                SCRIPT,
            ),
            Ok(Request::Post(text)) => {
                let printed = print(&line(&text));
                if printed != ExitCode::SUCCESS {
                    return Ok(printed);
                }
                let fields = format!("Access-Control-Allow-Origin: {origin}\r\n");
                ("204 No Content", fields, "")
            }
            Err(refusal) => (refusal, String::new(), ""),
        };
        let answer = format!("HTTP/1.1 {status}\r\nConnection: close\r\n{fields}\r\n{body}");
        // A client that has gone away is no concern of the next one.
        let _ = connection
            .set_write_timeout(Some(CONNECTION_TIME))
            .and_then(|()| (&connection).write_all(answer.as_bytes()))
            .and_then(|()| connection.shutdown(Shutdown::Write));
        // Closing with something unread would discard the answer before the client reads it.
        let _ = io::copy(&mut client.take(LARGEST_BODY), &mut io::sink());
    }
    Ok(ExitCode::SUCCESS)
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
}

/// What a request has to carry.
struct Session<'a> {
    origin: &'a str,
    hosts: [String; 2],
    query: String,
}

impl Session<'_> {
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

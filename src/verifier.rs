//! On-demand browser verification over a deny-by-default synthetic proxy.
//! No proxy request is forwarded to the operating system network.
use crate::store::random_hex;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use url::Url;

const MAX_REQUEST: usize = 24_576;
const STARTUP_TIMEOUT: Duration = Duration::from_secs(20);
const INTERACTION_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_REQUESTS: usize = 80;

#[derive(Debug)]
pub enum VerifyError {
    BrowserUnavailable,
    ResourceUnavailable,
    BrowserFailed,
}

pub enum Exercise {
    Xss {
        document: String,
    },
    Csrf {
        attack_page: String,
        field: CsrfField,
    },
}
#[derive(Clone, Copy)]
pub enum CsrfField {
    Email,
    Delivery,
}

fn browser_path() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            #[cfg(windows)]
            candidates.push(dir.join("browser").join("chrome.exe"));
            #[cfg(target_os = "linux")]
            candidates.push(dir.join("browser").join("chrome"));
        }
    }
    #[cfg(windows)]
    {
        for name in ["PROGRAMFILES(X86)", "PROGRAMFILES", "LOCALAPPDATA"] {
            if let Some(dir) = std::env::var_os(name) {
                let dir = PathBuf::from(dir);
                candidates.push(dir.join("Microsoft/Edge/Application/msedge.exe"));
                candidates.push(dir.join("Google/Chrome/Application/chrome.exe"));
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        candidates.extend(
            [
                "/usr/bin/chromium",
                "/usr/bin/chromium-browser",
                "/usr/bin/google-chrome",
            ]
            .iter()
            .map(PathBuf::from),
        );
    }
    #[cfg(target_os = "macos")]
    candidates.push(PathBuf::from(
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ));
    candidates.into_iter().find(|path| path.is_file())
}

struct BrowserProcess {
    child: Child,
    #[cfg(windows)]
    job: windows_sys::Win32::Foundation::HANDLE,
}
impl BrowserProcess {
    fn spawn(exe: &Path, profile: &Path, port: u16, url: &str) -> Result<Self, VerifyError> {
        let mut command = Command::new(exe);
        command
            .args([
                "--headless=new",
                "--disable-gpu",
                "--disable-dev-shm-usage",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-networking",
                "--disable-domain-reliability",
                "--disable-extensions",
                "--disable-sync",
                "--disable-quic",
                "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
                "--proxy-bypass-list=<-loopback>",
                "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
            ])
            .arg(format!("--proxy-server=http://127.0.0.1:{port}"))
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let child = command
            .spawn()
            .map_err(|_| VerifyError::BrowserUnavailable)?;
        #[cfg(windows)]
        let mut child = child;
        #[cfg(windows)]
        {
            use std::{ffi::c_void, os::windows::io::AsRawHandle, ptr};
            use windows_sys::Win32::{
                Foundation::CloseHandle,
                System::JobObjects::{
                    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
                    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
                    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                },
            };
            // A kill-on-close job prevents child browser processes surviving verification.
            let job = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
            if job.is_null() {
                let _ = child.kill();
                let _ = child.wait();
                return Err(VerifyError::ResourceUnavailable);
            }
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let configured = unsafe {
                SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            };
            let assigned = if configured != 0 {
                unsafe { AssignProcessToJobObject(job, child.as_raw_handle().cast()) }
            } else {
                0
            };
            if configured == 0 || assigned == 0 {
                unsafe { CloseHandle(job) };
                let _ = child.kill();
                let _ = child.wait();
                return Err(VerifyError::ResourceUnavailable);
            }
            Ok(Self { child, job })
        }
        #[cfg(not(windows))]
        {
            Ok(Self { child })
        }
    }
}
impl Drop for BrowserProcess {
    fn drop(&mut self) {
        #[cfg(unix)]
        unsafe {
            libc::kill(-(self.child.id() as i32), libc::SIGKILL);
        }
        #[cfg(windows)]
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.job);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Request {
    method: String,
    url: Url,
    origin: String,
    cookie: String,
    content_type: String,
    body: String,
}
fn read_request(stream: &mut TcpStream) -> Option<Request> {
    stream
        .set_read_timeout(Some(Duration::from_millis(600)))
        .ok()?;
    let mut data = Vec::new();
    let mut buf = [0u8; 2048];
    let header_end = loop {
        let count = stream.read(&mut buf).ok()?;
        if count == 0 {
            return None;
        }
        data.extend_from_slice(&buf[..count]);
        if data.len() > MAX_REQUEST {
            return None;
        }
        if let Some(pos) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
    };
    let header = std::str::from_utf8(&data[..header_end]).ok()?;
    let mut lines = header.split("\r\n");
    let mut first = lines.next()?.split_whitespace();
    let method = first.next()?.to_owned();
    let target = first.next()?;
    let mut host = "";
    let mut origin = "";
    let mut cookie = "";
    let mut content_type = "";
    let mut length = 0usize;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        if name.eq_ignore_ascii_case("host") {
            host = value;
        } else if name.eq_ignore_ascii_case("origin") {
            origin = value;
        } else if name.eq_ignore_ascii_case("cookie") {
            cookie = value;
        } else if name.eq_ignore_ascii_case("content-type") {
            content_type = value;
        } else if name.eq_ignore_ascii_case("content-length") {
            length = value.parse().ok()?;
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            return None;
        }
    }
    if length > 8192 || header_end + length > MAX_REQUEST {
        return None;
    }
    let url = if target.starts_with('/') {
        Url::parse(&format!("http://{host}{target}")).ok()?
    } else {
        Url::parse(target).ok()?
    };
    if url.scheme() != "http"
        || url.port().is_some_and(|port| port != 80)
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let origin = origin.to_owned();
    let cookie = cookie.to_owned();
    let content_type = content_type.to_owned();
    while data.len() < header_end + length {
        let count = stream.read(&mut buf).ok()?;
        if count == 0 {
            return None;
        }
        data.extend_from_slice(&buf[..count]);
        if data.len() > MAX_REQUEST {
            return None;
        }
    }
    let body = std::str::from_utf8(&data[header_end..header_end + length])
        .ok()?
        .to_owned();
    Some(Request {
        method,
        url,
        origin,
        cookie,
        content_type,
        body,
    })
}
fn respond(stream: &mut TcpStream, status: &str, headers: &[(&str, String)], body: &str) {
    let _ = stream.set_write_timeout(Some(Duration::from_millis(600)));
    let mut head=format!("HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n",body.len());
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}
fn contains_cookie(header: &str, expected: &str) -> bool {
    header
        .split(';')
        .filter_map(|part| part.trim().split_once('='))
        .any(|(name, value)| name == "synthetic_session" && value == expected)
}

/// The browser can request only two synthetic hostnames; every other request is
/// rejected locally. It is never given the run flag or the user's real cookies.
pub fn run(data_dir: &Path, exercise: Exercise) -> Result<bool, VerifyError> {
    let executable = browser_path().ok_or(VerifyError::BrowserUnavailable)?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .map_err(|_| VerifyError::ResourceUnavailable)?;
    listener
        .set_nonblocking(true)
        .map_err(|_| VerifyError::ResourceUnavailable)?;
    let port = listener
        .local_addr()
        .map_err(|_| VerifyError::ResourceUnavailable)?
        .port();
    let parent = data_dir.join("verifier");
    std::fs::create_dir_all(&parent).map_err(|_| VerifyError::ResourceUnavailable)?;
    let profile = tempfile::Builder::new()
        .prefix("browser-")
        .tempdir_in(parent)
        .map_err(|_| VerifyError::ResourceUnavailable)?;
    let token = random_hex(16).map_err(|_| VerifyError::ResourceUnavailable)?;
    let session = random_hex(16).map_err(|_| VerifyError::ResourceUnavailable)?;
    let initial = match exercise {
        Exercise::Xss { .. } => "http://victim.ctf.invalid/page",
        Exercise::Csrf { .. } => "http://victim.ctf.invalid/boot",
    };
    let mut browser = BrowserProcess::spawn(&executable, profile.path(), port, initial)?;
    let started = Instant::now();
    let mut interacted = None;
    let mut requests = 0usize;
    loop {
        if started.elapsed() > STARTUP_TIMEOUT
            || interacted.is_some_and(|t: Instant| t.elapsed() > INTERACTION_TIMEOUT)
            || requests >= MAX_REQUESTS
        {
            return Ok(false);
        }
        if browser
            .child
            .try_wait()
            .map_err(|_| VerifyError::BrowserFailed)?
            .is_some()
        {
            return Err(VerifyError::BrowserFailed);
        }
        let (mut stream, _) = match listener.accept() {
            Ok(pair) => pair,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(20));
                continue;
            }
            Err(_) => return Err(VerifyError::ResourceUnavailable),
        };
        requests += 1;
        let Some(request) = read_request(&mut stream) else {
            respond(&mut stream, "400 Bad Request", &[], "Bad request");
            continue;
        };
        let host = request.url.host_str().unwrap_or("");
        let path = request.url.path();
        match &exercise {
            Exercise::Xss { document }
                if host == "victim.ctf.invalid" && request.method == "GET" && path == "/page" =>
            {
                interacted = Some(Instant::now());
                let prelude=format!("<head><script>Object.defineProperty(window,'trainingProof',{{value:()=>fetch('/__proof?token={token}'),writable:false,configurable:false}});</script>");
                let body = document.replacen("<head>", &prelude, 1);
                respond(&mut stream,"200 OK",&[("Content-Security-Policy","default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; img-src 'none'; frame-src 'none'; worker-src 'none'; form-action 'none'; base-uri 'none'".into())],&body);
            }
            Exercise::Xss { .. }
                if host == "victim.ctf.invalid"
                    && request.method == "GET"
                    && path == "/__proof" =>
            {
                let actual = request
                    .url
                    .query_pairs()
                    .find(|(k, _)| k == "token")
                    .map(|(_, v)| v.into_owned());
                if actual.as_deref() == Some(token.as_str()) {
                    respond(&mut stream, "200 OK", &[], "Verified");
                    return Ok(true);
                }
                respond(&mut stream, "403 Forbidden", &[], "Forbidden");
            }
            Exercise::Csrf { .. }
                if host == "victim.ctf.invalid" && request.method == "GET" && path == "/boot" =>
            {
                respond(
                    &mut stream,
                    "302 Found",
                    &[
                        ("Location", "http://attacker.ctf.invalid/".into()),
                        (
                            "Set-Cookie",
                            format!("synthetic_session={session}; HttpOnly; SameSite=Lax; Path=/"),
                        ),
                    ],
                    "",
                );
            }
            Exercise::Csrf { attack_page, .. }
                if host == "attacker.ctf.invalid" && request.method == "GET" && path == "/" =>
            {
                interacted = Some(Instant::now());
                let body=format!("<!doctype html><html><head><meta charset=\"utf-8\"></head><body>{attack_page}</body></html>");
                respond(&mut stream,"200 OK",&[("Content-Security-Policy","default-src 'none'; script-src 'unsafe-inline'; form-action http://victim.ctf.invalid; base-uri 'none'; frame-src 'none'; connect-src 'none'; worker-src 'none'".into())],&body);
            }
            Exercise::Csrf { field, .. }
                if host == "victim.ctf.invalid" && request.method == "POST" && path == "/save" =>
            {
                let valid_origin = request.origin == "http://attacker.ctf.invalid";
                let valid_cookie = contains_cookie(&request.cookie, &session);
                let valid_form = request
                    .content_type
                    .starts_with("application/x-www-form-urlencoded");
                let changed = match field {
                    CsrfField::Email => {
                        let value = crate::fixture::param(&request.body, "email");
                        value.contains('@')
                            && value.len() <= 200
                            && value != "customer@example.invalid"
                    }
                    CsrfField::Delivery => {
                        crate::fixture::param(&request.body, "delivery") == "post"
                    }
                };
                if valid_origin && valid_cookie && valid_form && changed {
                    respond(&mut stream, "200 OK", &[], "Saved");
                    return Ok(true);
                }
                respond(&mut stream, "403 Forbidden", &[], "Forbidden");
            }
            _ => respond(&mut stream, "403 Forbidden", &[], "Destination unavailable"),
        }
    }
}

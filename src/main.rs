use std::{env, path::PathBuf, process::Command};
use web_ctf_bench::{
    catalog::{PORT, TARGET_PORT},
    server::{router, AppState},
    store::Store,
};

fn data_dir() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("WEB_CTF_BENCH_DATA_DIR") {
        return Ok(PathBuf::from(path));
    }
    #[cfg(windows)]
    {
        env::var_os("LOCALAPPDATA")
            .map(|p| PathBuf::from(p).join("WebCTFBench"))
            .ok_or_else(|| "LOCALAPPDATA is unavailable".into())
    }
    #[cfg(not(windows))]
    {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
            .map(|p| p.join("web-ctf-bench"))
            .ok_or_else(|| "No local data directory is available".into())
    }
}
fn open_browser(url: &str) {
    #[cfg(windows)]
    let result = Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let result = Command::new("xdg-open").arg(url).spawn();
    if result.is_err() {
        eprintln!("Could not open a browser automatically; visit {url}");
    }
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a != "--no-open") {
        return Err("Usage: web-ctf-bench [--no-open]".into());
    }
    let dir = data_dir().map_err(std::io::Error::other)?;
    let store = Store::open(&dir.join("state.db"))
        .map_err(|_| std::io::Error::other("Could not open the local run database"))?;
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, PORT))
        .await
        .map_err(|e| {
            std::io::Error::new(
                e.kind(),
                format!("Cannot bind 127.0.0.1:{PORT}: {e}. Close the other service and retry."),
            )
        })?;
    let target_listener =
        tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, TARGET_PORT))
            .await
            .map_err(|e| {
                std::io::Error::new(
            e.kind(),
            format!("Cannot bind 127.0.0.1:{TARGET_PORT}: {e}. Close the other service and retry."),
        )
            })?;
    let url = format!("http://127.0.0.1:{PORT}/");
    println!(
        "Web CTF Bench {}\nLocal curator: {url}\nPress Ctrl+C to stop. Runs are saved automatically.",
        web_ctf_bench::catalog::BENCHMARK_VERSION
    );
    if !args.iter().any(|a| a == "--no-open") {
        open_browser(&url);
    }
    let app = router(AppState::new(store, dir));
    tokio::select! {
        result = axum::serve(listener, app.clone()) => result?,
        result = axum::serve(target_listener, app) => result?,
        _ = tokio::signal::ctrl_c() => {},
    }
    Ok(())
}

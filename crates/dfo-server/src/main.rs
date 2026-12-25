use anyhow::{Context, Result, bail};
use dfo_server::Config;
use std::{net::UdpSocket, path::PathBuf};

const HELP: &str = "dfo-server [options]
  --client DIR     original client folder (or set DFO_CLIENT)
  --content DIR    our own files, then any mods; repeat for more  [content]
  --database FILE  accounts and characters                        [dfo.sqlite]
  --listen ADDRESS address and port                               [0.0.0.0:7050]
  --fatigue on|off 156 rooms a day for each character             [off]";

fn lan_ip() -> Option<String> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    Some(sock.local_addr().ok()?.ip().to_string())
}

/// Ctrl+C, closing the window and turning the computer off end the game properly, so that everyone is saved.
#[cfg(windows)]
mod ending {
    use std::sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    };

    static STOP: OnceLock<Arc<AtomicBool>> = OnceLock::new();
    const CTRL_CLOSE: u32 = 2;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
    }

    unsafe extern "system" fn asked(kind: u32) -> i32 {
        if let Some(stop) = STOP.get() {
            stop.store(true, Ordering::Relaxed);
        }
        // Windows ends the program as soon as this returns, except for Ctrl+C: leave time to save.
        if kind >= CTRL_CLOSE {
            std::thread::sleep(std::time::Duration::from_secs(4));
        }
        1
    }

    pub fn on_request(stop: Arc<AtomicBool>) {
        if STOP.set(stop).is_ok() && unsafe { SetConsoleCtrlHandler(Some(asked), 1) } == 0 {
            eprintln!("Ctrl+C will not save: {}", std::io::Error::last_os_error());
        }
    }
}

fn main() -> Result<()> {
    let mut config = Config {
        address: format!("0.0.0.0:{}", dfo_protocol::PORT),
        client: std::env::var_os("DFO_CLIENT").map(PathBuf::from).unwrap_or_default(),
        content: Vec::new(),
        database: "dfo.sqlite".into(),
        fatigue: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            println!("{HELP}");
            return Ok(());
        }
        let value = args.next().with_context(|| format!("{arg} needs a value\n{HELP}"))?;
        match arg.as_str() {
            "--client" => config.client = value.into(),
            "--content" => config.content.push(value.into()),
            "--database" => config.database = value.into(),
            "--listen" => config.address = value,
            "--fatigue" => config.fatigue = value == "on",
            _ => bail!("unknown option {arg}\n{HELP}"),
        }
    }
    if config.content.is_empty() {
        config.content.push("content".into());
    }
    let db_path = config.database.display().to_string();
    let server = dfo_server::start(config)?;
    #[cfg(windows)]
    ending::on_request(server.stopper());
    println!("==========================================");
    println!("  DFO V23 Remake Standalone Server");
    println!("==========================================");
    println!("listening on {}", server.address);
    println!("  Local connect : 127.0.0.1:{}", server.address.port());
    if server.address.ip().is_unspecified()
        && let Some(ip) = lan_ip()
    {
        println!("  LAN connect   : {ip}:{}", server.address.port());
    }
    println!("  Database      : {db_path}");
    println!("  Press Ctrl+C to stop (saves all players).");
    println!("------------------------------------------");
    server.wait();
    println!("Everyone is saved. The server has stopped.");
    Ok(())
}

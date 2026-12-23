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
    Ok(())
}

use anyhow::{Context, Result, bail};
use dfo_server::Config;
use std::path::PathBuf;

const HELP: &str = "dfo-server [options]
  --client DIR     original client folder (or set DFO_CLIENT)
  --content DIR    our own files, then any mods; repeat for more  [content]
  --database FILE  accounts and characters                        [dfo.sqlite]
  --listen ADDRESS address and port                               [0.0.0.0:7050]";

fn main() -> Result<()> {
    let mut config = Config {
        address: format!("0.0.0.0:{}", dfo_protocol::PORT),
        client: std::env::var_os("DFO_CLIENT").map(PathBuf::from).unwrap_or_default(),
        content: Vec::new(),
        database: "dfo.sqlite".into(),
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
            _ => bail!("unknown option {arg}\n{HELP}"),
        }
    }
    if config.content.is_empty() {
        config.content.push("content".into());
    }
    let server = dfo_server::start(config)?;
    println!("listening on {}", server.address);
    server.wait();
    Ok(())
}

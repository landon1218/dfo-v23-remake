//! Live TCP server + headless client protocol smoke test per class.

use crate::Env;
use anyhow::{Result, bail, ensure};
use dfo_protocol::*;
use dfo_server::{Config, start};
use dfo_sim::Control;
use std::time::{Duration, Instant};

pub fn run(env: &Env, classes: &[(i32, &str, &str)]) -> Result<bool> {
    println!("\n=== LIVE SERVER PROTOCOL SMOKE TEST ===");
    let db = std::env::temp_dir().join(format!("dfo-tester-live-{}.sqlite", std::process::id()));
    for end in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{end}", db.display()));
    }
    let server = start(Config {
        address: "127.0.0.1:0".into(),
        client: env.client.clone(),
        content: vec![env.root.join("content")],
        database: db.clone(),
        fatigue: false,
    })?;

    let mut all_ok = true;
    for &(job, folder, label) in classes {
        let res = (|| -> Result<()> {
            let mut stream = connect(server.address)?;
            stream.set_read_timeout(Some(Duration::from_secs(10)))?;
            let account = format!("tester_{folder}");
            send(&mut stream, &ToServer::Hello { version: VERSION })?;
            let _ = receive::<ToClient>(&mut stream)?;
            send(&mut stream, &ToServer::Register { name: account.clone(), password: "testpass123".into() })?;
            let msg: ToClient = receive(&mut stream)?;
            ensure!(matches!(msg, ToClient::Welcome), "register failed: {msg:?}");
            let _ = receive::<ToClient>(&mut stream)?; // initial Characters([])
            send(&mut stream, &ToServer::CreateCharacter { name: account.clone(), job })?;
            let chars = match receive::<ToClient>(&mut stream)? {
                ToClient::Characters(c) => c,
                other => bail!("create failed: {other:?}"),
            };
            ensure!(!chars.is_empty(), "no character created");
            send(&mut stream, &ToServer::Play { id: chars[0].id })?;

            let start_t = Instant::now();
            let mut placed = false;
            let mut got_sheet = false;
            while start_t.elapsed() < Duration::from_secs(5) && !(placed && got_sheet) {
                match receive::<ToClient>(&mut stream)? {
                    ToClient::Place(_) => placed = true,
                    ToClient::Sheet(s) => {
                        ensure!(s.level >= 1, "invalid sheet level {}", s.level);
                        got_sheet = true;
                    }
                    _ => {}
                }
            }
            ensure!(placed && got_sheet, "did not receive Place + Sheet for {label}");
            // Send a brief movement input and verify snapshot broadcast arrives.
            send(&mut stream, &ToServer::Control(Control { x: 1, ..Control::default() }))?;
            let mut saw_snap = false;
            let t2 = Instant::now();
            while t2.elapsed() < Duration::from_secs(2) {
                if matches!(receive::<ToClient>(&mut stream)?, ToClient::Snapshot { .. }) {
                    saw_snap = true;
                    break;
                }
            }
            ensure!(saw_snap, "no Snapshot update received for {label}");
            Ok(())
        })();
        match res {
            Ok(()) => println!("  [PASS] {label} (job {job}): register -> create -> enter town -> move"),
            Err(e) => {
                println!("  [FAIL] {label} (job {job}): {e:#}");
                all_ok = false;
            }
        }
    }

    drop(server);
    for end in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{end}", db.display()));
    }
    Ok(all_ok)
}

//! Connections. Each has a thread that reads and one that writes; the game runs
//! on its own thread and only ever sees finished messages.

use crate::{
    db::Db,
    game::{Conn, Game, Incoming, Outbox},
};
use anyhow::{Context, Result};
use dfo_protocol::{ToClient, ToServer, VERSION, encode, receive, send};
use dfo_sim::TICK;
use std::{
    io::{ErrorKind, Write},
    net::{Shutdown, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::{Duration, Instant},
};

/// Messages that may wait for a slow client before further ones are lost.
const BACKLOG: usize = 2048;

pub struct Server {
    pub address: SocketAddr,
    stop: Arc<AtomicBool>,
    game: thread::JoinHandle<()>,
}

impl Server {
    pub fn start(listener: TcpListener, game: Game, db: PathBuf) -> Result<Self> {
        let address = listener.local_addr()?;
        let (to_game, from_clients) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let game = thread::Builder::new().name("game".into()).spawn(move || run(game, &from_clients, &stopping))?;
        thread::Builder::new().name("accept".into()).spawn(move || accept(&listener, &to_game, &db))?;
        Ok(Self { address, stop, game })
    }

    pub fn wait(self) {
        let _ = self.game.join();
    }

    /// Set to true to end the game thread, which saves everyone on its way out.
    pub fn stopper(&self) -> Arc<AtomicBool> {
        self.stop.clone()
    }

    /// Ends the game thread after saving everyone.
    pub fn stop(self) {
        self.stop.store(true, Ordering::Relaxed);
        self.wait();
    }
}

#[cfg(windows)]
mod timer {
    #[link(name = "winmm")]
    unsafe extern "system" {
        fn timeBeginPeriod(uPeriod: u32) -> u32;
        fn timeEndPeriod(uPeriod: u32) -> u32;
    }

    pub struct HighResTimer;
    impl HighResTimer {
        pub fn new() -> Self {
            unsafe {
                timeBeginPeriod(1);
            }
            Self
        }
    }
    impl Drop for HighResTimer {
        fn drop(&mut self) {
            unsafe {
                timeEndPeriod(1);
            }
        }
    }
}

fn run(mut game: Game, incoming: &Receiver<Incoming>, stop: &AtomicBool) {
    #[cfg(windows)]
    let _timer = timer::HighResTimer::new();
    let step = Duration::from_secs_f32(TICK);
    let spin_guard = Duration::from_micros(1500);
    let mut next = Instant::now() + step;
    while !stop.load(Ordering::Relaxed) {
        loop {
            let left = next.saturating_duration_since(Instant::now());
            if left.is_zero() {
                while let Ok(message) = incoming.try_recv() {
                    game.handle(message);
                }
                break;
            }
            if left <= spin_guard {
                while let Ok(message) = incoming.try_recv() {
                    game.handle(message);
                }
                if Instant::now() >= next {
                    break;
                }
                thread::yield_now();
                continue;
            }
            match incoming.recv_timeout(left - spin_guard) {
                Ok(message) => game.handle(message),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    thread::sleep(left - spin_guard);
                }
            }
        }
        game.tick();
        next += step;
        // After a long stall, carry on from now rather than racing to catch up.
        if next + step * 15 < Instant::now() {
            eprintln!("the game stood still for {:.1} s", (Instant::now() - next).as_secs_f32());
            next = Instant::now();
        }
    }
    game.save_all();
}

fn accept(listener: &TcpListener, to_game: &Sender<Incoming>, db: &Path) {
    for (conn, stream) in (1..).zip(listener.incoming()) {
        let Ok(stream) = stream else { continue };
        let peer = stream.peer_addr().map(|a| a.to_string()).unwrap_or_else(|_| "unknown".into());
        println!("[server] client {conn} connected from {peer}");
        let (to_game, db) = (to_game.clone(), db.to_owned());
        let client = move || {
            if let Err(e) = serve(conn, &stream, &to_game, &db) {
                eprintln!("client {conn}: {e:#}");
            }
            println!("[server] client {conn} disconnected ({peer})");
            let _ = to_game.send(Incoming::Left(conn));
            let _ = stream.shutdown(Shutdown::Both);
        };
        if let Err(e) = thread::Builder::new().name(format!("client {conn}")).spawn(client) {
            eprintln!("client {conn}: {e}");
        }
    }
}

fn serve(conn: Conn, stream: &TcpStream, to_game: &Sender<Incoming>, db: &Path) -> Result<()> {
    stream.set_nodelay(true)?;
    let (mut reader, mut writer) = (stream.try_clone()?, stream.try_clone()?);
    reader.set_read_timeout(Some(Duration::from_secs(10)))?;
    // Port scanners and the like just go away.
    let Ok(ToServer::Hello { version }) = receive(&mut reader) else { return Ok(()) };
    send(&mut writer, &ToClient::Hello { version: VERSION })?;
    if version != VERSION {
        return Ok(());
    }
    reader.set_read_timeout(None)?;
    let db = Db::open(db)?;
    let (out, queue) = mpsc::sync_channel::<Arc<[u8]>>(BACKLOG);
    to_game.send(Incoming::Joined(conn, out.clone()))?;
    thread::Builder::new().name(format!("writer {conn}")).spawn(move || {
        for bytes in queue {
            if writer.write_all(&bytes).is_err() {
                break;
            }
        }
        let _ = writer.shutdown(Shutdown::Both);
    })?;
    loop {
        let message = match receive::<ToServer>(&mut reader) {
            Ok(message) => message,
            Err(e) if e.kind() == ErrorKind::InvalidData => return Err(e).context("bad message"),
            Err(_) => return Ok(()),
        };
        // Checking a password is slow on purpose, so it stays off the game thread.
        let account = match &message {
            ToServer::Register { name, password } => db.register(name, password),
            ToServer::Login { name, password } => db.login(name, password),
            _ => {
                to_game.send(Incoming::Said(conn, message))?;
                continue;
            }
        };
        match account {
            Ok(account) => to_game.send(Incoming::LoggedIn(conn, account))?,
            Err(e) => refuse(&out, &format!("{e:#}")),
        }
    }
}

fn refuse(out: &Outbox, reason: &str) {
    if let Ok(bytes) = encode(&ToClient::Refused { reason: reason.into() }) {
        let _ = out.try_send(bytes.into());
    }
}

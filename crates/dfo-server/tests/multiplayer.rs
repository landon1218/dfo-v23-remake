//! End-to-end multiplayer integration test over real TCP sockets:
//! two clients connect to a standalone server, see each other in town, chat,
//! form a party, use party chat, and enter a shared co-op dungeon together.

use dfo_protocol::{Look, NX_TOKEN_10, NxPurchase, PlaceKind, STARTING_NX, ToClient, ToServer, connect, receive, send};
use dfo_server::Config;
use std::{
    net::TcpStream,
    path::PathBuf,
    time::{Duration, Instant},
};

fn client_folder() -> Option<PathBuf> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.parent()?.parent()?;
    let candidates = [root.join("client/game"), root.parent()?.join("DFO")];
    candidates.into_iter().find(|p| p.join("Script.pvf").exists())
}

fn wait_for<T>(stream: &mut TcpStream, timeout: Duration, mut pred: impl FnMut(&ToClient) -> Option<T>) -> T {
    let deadline = Instant::now() + timeout;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "timed out waiting for server message");
        stream.set_read_timeout(Some(left)).unwrap();
        let msg: ToClient = receive(stream).expect("receive message");
        if let Some(found) = pred(&msg) {
            return found;
        }
    }
}

fn register_and_enter(addr: std::net::SocketAddr, account: &str, char_name: &str, job: i32) -> (TcpStream, u32) {
    let mut s = connect(addr).expect("connect to server");
    send(&mut s, &ToServer::Register { name: account.into(), password: "password123".into() }).unwrap();
    wait_for(&mut s, Duration::from_secs(5), |m| matches!(m, ToClient::Characters(_)).then_some(()));
    send(&mut s, &ToServer::CreateCharacter { name: char_name.into(), job }).unwrap();
    let id = wait_for(&mut s, Duration::from_secs(5), |m| match m {
        ToClient::Characters(cards) => cards.first().map(|c| c.id),
        _ => None,
    });
    send(&mut s, &ToServer::Play { id }).unwrap();
    let you = wait_for(&mut s, Duration::from_secs(5), |m| match m {
        ToClient::Place(p) => Some(p.you),
        _ => None,
    });
    (s, you)
}

#[test]
fn two_players_town_party_and_coop_dungeon() {
    let Some(client) = client_folder() else {
        eprintln!("skipping multiplayer test: no DFO client files found");
        return;
    };
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let content = manifest.parent().unwrap().parent().unwrap().join("content");
    let db = std::env::temp_dir().join(format!("dfo_mp_test_{}.sqlite", std::process::id()));
    let _ = std::fs::remove_file(&db);

    let server = dfo_server::start(Config {
        address: "127.0.0.1:0".into(),
        client,
        content: vec![content],
        database: db.clone(),
        fatigue: false,
    })
    .expect("start standalone server");
    let addr = server.address;

    let (mut alice, alice_id) = register_and_enter(addr, "mp_alice", "AliceSlayer", 0);
    let (mut bob, bob_id) = register_and_enter(addr, "mp_bob", "BobGunner", 2);

    // 1. Alice sees Bob appear in the same town, and receives authoritative CharacterStats in Sheet!
    let mut alice_got_stats = false;
    wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::Sheet(s) => {
            if s.stats.strength > 0.0 && s.stats.vitality > 0.0 && s.grow_type == 0 {
                alice_got_stats = true;
            }
            None
        }
        ToClient::Appear(card) if card.id == bob_id && card.name == "BobGunner" => Some(()),
        _ => None,
    });
    if !alice_got_stats {
        // Trigger a fresh sheet if Sheet arrived before Bob joined.
        send(&mut alice, &ToServer::Sort { first: 9 }).unwrap();
        wait_for(&mut alice, Duration::from_secs(5), |m| match m {
            ToClient::Sheet(s) if s.stats.strength > 0.0 && s.stats.vitality > 0.0 && s.grow_type == 0 => Some(()),
            _ => None,
        });
    }

    // 2. Town chat is broadcast to both players.
    send(&mut alice, &ToServer::Say { text: "Hello Bob!".into() }).unwrap();
    wait_for(&mut bob, Duration::from_secs(5), |m| match m {
        ToClient::Said { from, text } if from == "AliceSlayer" && text == "Hello Bob!" => Some(()),
        _ => None,
    });

    // 3. Online player list shows both players.
    send(&mut alice, &ToServer::ListPlayers).unwrap();
    let online = wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::OnlinePlayers { players, .. } => Some(players.clone()),
        _ => None,
    });
    assert!(online.iter().any(|p| p.name == "AliceSlayer"));
    assert!(online.iter().any(|p| p.name == "BobGunner"));

    // 4. Alice invites Bob (auto-creating a party), Bob accepts, both receive PartyState with 2 members.
    send(&mut alice, &ToServer::InviteParty { target: "BobGunner".into() }).unwrap();
    let party_id = wait_for(&mut bob, Duration::from_secs(5), |m| match m {
        ToClient::PartyInvite { party, from, .. } if from == "AliceSlayer" => Some(*party),
        _ => None,
    });
    send(&mut bob, &ToServer::RespondInvite { party: party_id, accept: true }).unwrap();

    wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::PartyState(Some(p)) if p.members.len() == 2 && p.leader == alice_id => Some(()),
        _ => None,
    });
    wait_for(&mut bob, Duration::from_secs(5), |m| match m {
        ToClient::PartyState(Some(p)) if p.members.len() == 2 && p.leader == alice_id => Some(()),
        _ => None,
    });

    // 5. Party chat works!
    send(&mut bob, &ToServer::SayParty { text: "Ready for Lorien!".into() }).unwrap();
    wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::PartySaid { from, text } if from == "BobGunner" && text == "Ready for Lorien!" => Some(()),
        _ => None,
    });

    // 6. Non-leader cannot start a dungeon, leader can — and both enter the SAME dungeon room!
    // Move Alice right until she reaches the Elvenguard dungeon gate (town 1, area 0 -> area 1 -> gate).
    // Even simpler: in Elvenguard area 0, let's check if area 0 is a dungeon gate or walk right to area 1.
    // Let's walk Alice right until we get ToClient::Gate!
    send(
        &mut alice,
        &ToServer::Control(dfo_sim::Control { x: 1, y: 0, run: true, ..Default::default() }),
    )
    .unwrap();
    let choices = wait_for(&mut alice, Duration::from_secs(20), |m| match m {
        ToClient::Gate(list) if !list.is_empty() => Some(list.clone()),
        _ => None,
    });
    send(&mut alice, &ToServer::Control(dfo_sim::Control::default())).unwrap();
    let dungeon = choices.iter().find(|c| c.difficulty.is_some()).expect("an open dungeon").index;

    // Non-leader Bob trying to enter is refused.
    send(&mut bob, &ToServer::EnterDungeon { dungeon, difficulty: 0, hell: false }).unwrap();
    wait_for(&mut bob, Duration::from_secs(5), |m| match m {
        ToClient::Refused { reason } if reason.contains("leader") => Some(()),
        _ => None,
    });

    // Leader Alice enters the dungeon -> BOTH Alice and Bob arrive in the dungeon together!
    send(&mut alice, &ToServer::EnterDungeon { dungeon, difficulty: 0, hell: false }).unwrap();
    let alice_map = wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::Place(p) if matches!(p.kind, PlaceKind::Dungeon { .. }) => Some(p.map.clone()),
        _ => None,
    });
    let bob_map = wait_for(&mut bob, Duration::from_secs(5), |m| match m {
        ToClient::Place(p) if matches!(p.kind, PlaceKind::Dungeon { .. }) => Some(p.map.clone()),
        _ => None,
    });
    assert_eq!(alice_map, bob_map, "party members must spawn in the same dungeon room");

    // Bob sees Alice inside the dungeon!
    wait_for(&mut bob, Duration::from_secs(5), |m| match m {
        ToClient::Appear(card) if card.id == alice_id && matches!(card.look, Look::Player { .. }) => Some(()),
        _ => None,
    });

    // 7. Bob leaves party -> Alice gets PartyState with 1 member, Bob gets PartyState(None).
    send(&mut bob, &ToServer::LeaveParty).unwrap();
    wait_for(&mut bob, Duration::from_secs(5), |m| matches!(m, ToClient::PartyState(None)).then_some(()));
    wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::PartyState(Some(p)) if p.members.len() == 1 => Some(()),
        _ => None,
    });

    drop(alice);
    drop(bob);
    server.stop();
    let _ = std::fs::remove_file(&db);
    let _ = std::fs::remove_file(db.with_extension("sqlite-wal"));
    let _ = std::fs::remove_file(db.with_extension("sqlite-shm"));
}

#[test]
fn nx_shop_friends_block_and_skill_reset() {
    let Some(client) = client_folder() else {
        eprintln!("skipping nx/friends test: no DFO client files found");
        return;
    };
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let content = manifest.parent().unwrap().parent().unwrap().join("content");
    let db = std::env::temp_dir().join(format!("dfo_nx_test_{}.sqlite", std::process::id()));
    let _ = std::fs::remove_file(&db);

    let server = dfo_server::start(Config {
        address: "127.0.0.1:0".into(),
        client,
        content: vec![content],
        database: db.clone(),
        fatigue: false,
    })
    .expect("start standalone server");
    let addr = server.address;

    let (mut alice, _) = register_and_enter(addr, "nx_alice", "NxAlice", 0);
    let (mut bob, _) = register_and_enter(addr, "nx_bob", "NxBob", 2);

    // 1. Alice starts with 2,000 NX!
    let sheet = wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::Sheet(s) => Some(s.clone()),
        _ => None,
    });
    assert_eq!(sheet.nx, STARTING_NX, "characters must start with 2,000 NX");
    let start_tokens = sheet.tokens;

    // 2. Alice buys a 10-Life-Token pack for 150 NX.
    send(&mut alice, &ToServer::BuyNx { items: vec![NxPurchase { item: NX_TOKEN_10, count: 1, plan: 0, option: 0 }] }).unwrap();
    let after_buy = wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::Sheet(s) if s.nx == STARTING_NX - 150 => Some(s.clone()),
        _ => None,
    });
    assert_eq!(after_buy.tokens, start_tokens + 10);

    // 3. Alice adds Bob as a friend and sees him online!
    send(&mut alice, &ToServer::AddFriend { name: "NxBob".into() }).unwrap();
    let friends = wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::Friends { friends, .. } if friends.iter().any(|f| f.name == "NxBob" && f.online) => Some(friends.clone()),
        _ => None,
    });
    assert_eq!(friends.len(), 1);

    // 4. Bob blocks Alice -> Alice's party invite to Bob is refused!
    send(&mut bob, &ToServer::BlockPlayer { name: "NxAlice".into() }).unwrap();
    wait_for(&mut bob, Duration::from_secs(5), |m| match m {
        ToClient::Friends { blocked, .. } if blocked.iter().any(|b| b == "NxAlice") => Some(()),
        _ => None,
    });
    send(&mut alice, &ToServer::InviteParty { target: "NxBob".into() }).unwrap();
    wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::Refused { reason } if reason.contains("not accepting invitations") => Some(()),
        _ => None,
    });

    // 5. Alice removes Bob from friends -> empty list.
    send(&mut alice, &ToServer::RemoveFriend { name: "NxBob".into() }).unwrap();
    wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::Friends { friends, .. } if friends.is_empty() => Some(()),
        _ => None,
    });

    // 6. Skill reset with no learned skills returns a clear message (no crash).
    send(&mut alice, &ToServer::ResetSkills).unwrap();
    wait_for(&mut alice, Duration::from_secs(5), |m| match m {
        ToClient::Refused { reason } if reason.contains("no learned skills") => Some(()),
        _ => None,
    });

    drop(alice);
    drop(bob);
    server.stop();
    let _ = std::fs::remove_file(&db);
    let _ = std::fs::remove_file(db.with_extension("sqlite-wal"));
    let _ = std::fs::remove_file(db.with_extension("sqlite-shm"));
}

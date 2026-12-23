//! What items do besides changing a fighter, and what players give each other, through a real server.

use dfo_protocol::{Item, NxPurchase, Sheet, ToClient, ToServer, Trade, TradeStep, connect, receive, send};
use dfo_server::{Config, db::Db};
use serde_json::json;
use std::{
    net::TcpStream,
    path::PathBuf,
    time::{Duration, Instant},
};

const SHIRT: i32 = 10051;
const CANDLE: i32 = 14;
const KALEIDO: i32 = 15;
const CONTRACT: i32 = 31;
const MEGAPHONE: i32 = 37;
const RECIPE: i32 = 5002;
const POT: i32 = 7110;

struct Player(TcpStream);

impl Player {
    fn wait<T>(&mut self, what: &str, mut found: impl FnMut(&ToClient) -> Option<T>) -> T {
        let end = Instant::now() + Duration::from_secs(8);
        loop {
            let left = end.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "never came: {what}");
            self.0.set_read_timeout(Some(left)).unwrap();
            let message: ToClient = receive(&mut self.0).unwrap_or_else(|e| panic!("{what}: {e:#}"));
            if let ToClient::Refused { reason } = &message
                && !what.starts_with("no:")
            {
                panic!("{what}: {reason}");
            }
            if let Some(it) = found(&message) {
                return it;
            }
        }
    }

    fn tell(&mut self, message: ToServer) {
        send(&mut self.0, &message).unwrap();
    }

    fn sheet(&mut self, what: &str, right: impl Fn(&Sheet) -> bool) -> Sheet {
        self.wait(what, |m| if let ToClient::Sheet(s) = m { right(s).then(|| s.clone()) } else { None })
    }

    fn refused(&mut self, message: ToServer) -> String {
        self.tell(message);
        self.wait("no: refusal", |m| if let ToClient::Refused { reason } = m { Some(reason.clone()) } else { None })
    }

    fn trade(&mut self, right: impl Fn(&Trade) -> bool) -> Trade {
        let hit = |m: &ToClient| if let ToClient::Trade(Some(t)) = m { right(t).then(|| t.clone()) } else { None };
        self.wait("the table", hit)
    }
}

fn find(sheet: &Sheet, index: i32) -> Option<(u16, Item)> {
    sheet.bag.iter().find(|(_, i)| i.index == index).cloned()
}

fn count(sheet: &Sheet, index: i32) -> u32 {
    sheet.bag.iter().filter(|(_, i)| i.index == index).map(|(_, i)| i.count).sum()
}

#[test]
fn services_trade_and_mail() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    if !client.join("Script.pvf").exists() {
        return eprintln!("skipped: no original client");
    }
    let database = std::env::temp_dir().join(format!("dfo_services_{}.sqlite", std::process::id()));
    let _ = std::fs::remove_file(&database);
    {
        let db = Db::open(&database).unwrap();
        for (name, bag) in [
            ("Asha", json!([
                [SHIRT, 1], [CANDLE, 60], [KALEIDO, 5], [CONTRACT, 1], [MEGAPHONE, 2], [RECIPE, 2], [POT, 1],
                [3055, 30], [3037, 9], [3043, 2],
            ])),
            ("Bren", json!([[1008, 5]])),
        ] {
            let save = json!({
                "name": name, "job": 0, "town": 1, "area": 0, "worn": {}, "exp": 60_000, "gold": 50_000,
                "nx": 20_000, "nx_seeded": true, "bag": bag,
            });
            let account = db.register(name, "password").unwrap();
            db.create(account, &serde_json::from_value(save).unwrap()).unwrap();
        }
    }
    let server = dfo_server::start(Config {
        address: "127.0.0.1:0".into(),
        client,
        content: vec![root.join("content")],
        database,
        fatigue: false,
    })
    .unwrap();
    let enter = |name: &str| {
        let mut p = Player(connect(server.address).unwrap());
        p.tell(ToServer::Login { name: name.into(), password: "password".into() });
        let id = p.wait("characters", |m| if let ToClient::Characters(c) = m { Some(c[0].id) } else { None });
        p.tell(ToServer::Play { id });
        let sheet = p.sheet("the first sheet", |s| !s.bag.is_empty());
        (p, sheet)
    };
    let ((mut a, mut sheet), (mut b, _)) = (enter("Asha"), enter("Bren"));

    // Wearing sealed clothes breaks the seal; candles close it again.
    let (place, shirt) = find(&sheet, SHIRT).unwrap();
    assert!(!shirt.open);
    a.tell(ToServer::Equip { place });
    sheet = a.sheet("worn", |s| s.worn.iter().any(|(_, i)| i.index == SHIRT && i.open));
    a.tell(ToServer::Unequip { slot: "coat".into() });
    let had = count(&sheet, CANDLE);
    sheet = a.sheet("taken off", |s| find(s, SHIRT).is_some());
    let (place, _) = find(&sheet, SHIRT).unwrap();
    let (candle, _) = find(&sheet, CANDLE).unwrap();
    a.tell(ToServer::UseOn { place: candle, on: place });
    sheet = a.sheet("sealed again", |s| find(s, SHIRT).is_some_and(|(_, i)| !i.open && i.sealed == 1));
    assert!(count(&sheet, CANDLE) < had);

    // The box gives it other numbers, sooner or later.
    let (kaleido, _) = find(&sheet, KALEIDO).unwrap();
    for left in (1..5).rev() {
        a.tell(ToServer::UseOn { place: kaleido, on: place });
        sheet = a.sheet("rolled", |s| count(s, KALEIDO) == left);
    }
    assert_ne!(find(&sheet, SHIRT).unwrap().1.quality, 50);

    // A contract lets one learn and wear more for three days.
    let (contract, _) = find(&sheet, CONTRACT).unwrap();
    a.tell(ToServer::Use { place: contract });
    sheet = a.sheet("signed", |s| !s.contracts.is_empty());
    assert!(find(&sheet, CONTRACT).is_none());

    // Recipes need everything, and are used up.
    let (recipe, _) = find(&sheet, RECIPE).unwrap();
    a.tell(ToServer::Craft { place: recipe, count: 1 });
    let made = a.wait("crafted", |m| if let ToClient::Opened { item: RECIPE, got } = m { Some(got.clone()) } else { None });
    assert_eq!((made[0].index, made[0].count), (1008, 30));
    sheet = a.sheet("potions", |s| count(s, 1008) == 30);
    assert_eq!((count(&sheet, 3055), count(&sheet, RECIPE)), (0, 1));
    assert!(a.refused(ToServer::Craft { place: recipe, count: 1 }).contains("more"));

    let (pot, _) = find(&sheet, POT).unwrap();
    a.tell(ToServer::Use { place: pot });
    let got = a.wait("the pot", |m| if let ToClient::Opened { item: POT, got } = m { Some(got.clone()) } else { None });
    assert_eq!(got.len(), 1);
    sheet = a.sheet("out of the pot", |s| find(s, POT).is_none());
    assert!(find(&sheet, got[0].index).is_some());

    let (phone, _) = find(&sheet, MEGAPHONE).unwrap();
    a.tell(ToServer::Shout { place: phone, text: "Hello, Arad!".into() });
    b.wait("the shout", |m| matches!(m, ToClient::Shouted { from, .. } if from == "Asha").then_some(()));
    b.tell(ToServer::Whisper { to: "asha".into(), text: "Psst.".into() });
    a.wait("the whisper", |m| matches!(m, ToClient::Whispered { from, .. } if from == "Bren").then_some(()));

    // Both have to lock and agree; a new offer opens both locks again.
    a.tell(ToServer::Trade(TradeStep::Ask { name: "Bren".into() }));
    b.wait("the question", |m| matches!(m, ToClient::TradeAsked { from } if from == "Asha").then_some(()));
    b.tell(ToServer::Trade(TradeStep::Answer { from: "Asha".into(), accept: true }));
    a.trade(|_| true);
    a.tell(ToServer::Trade(TradeStep::Offer { items: vec![(place, 1)], gold: 1_000 }));
    b.trade(|t| t.theirs.gold == 1_000 && t.theirs.items.len() == 1);
    b.tell(ToServer::Trade(TradeStep::Lock));
    a.trade(|t| t.theirs.locked);
    assert!(a.refused(ToServer::Trade(TradeStep::Agree)).contains("lock"));
    a.tell(ToServer::Trade(TradeStep::Offer { items: vec![(place, 1)], gold: 2_000 }));
    b.trade(|t| t.theirs.gold == 2_000 && !t.mine.locked);
    for p in [&mut a, &mut b] {
        p.tell(ToServer::Trade(TradeStep::Lock));
    }
    a.trade(|t| t.mine.locked && t.theirs.locked);
    b.trade(|t| t.mine.locked && t.theirs.locked);
    for p in [&mut a, &mut b] {
        p.tell(ToServer::Trade(TradeStep::Agree));
    }
    let theirs = b.sheet("traded", |s| find(s, SHIRT).is_some());
    assert_eq!(theirs.gold, 52_000);
    sheet = a.sheet("given", |s| find(s, SHIRT).is_none());

    // There is a mailbox in Seria's room only.
    let (potions, _) = find(&sheet, 1008).unwrap();
    let letter = |place| ToServer::SendMail { to: "bren".into(), text: "For you.".into(), gold: 10, place, count: 3 };
    let no = a.refused(letter(potions));
    assert!(no.contains("mailbox"), "{no}");

    // What the cash shop sells comes in the original's sets, and not in others.
    let kaleidos = |count| ToServer::BuyNx { items: vec![NxPurchase { item: KALEIDO, count, plan: 0, option: 0 }] };
    assert!(a.refused(kaleidos(7)).contains("not available"));
    let before = count(&sheet, KALEIDO);
    a.tell(kaleidos(10));
    let after = a.sheet("bought", |s| count(s, KALEIDO) == before + 10);
    assert!(after.nx < sheet.nx);
}

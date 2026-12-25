//! Guilds through a real server: founding one, who may do what, and what it earns for its members.

use dfo_protocol::{Guild, GuildStep, Look, Sheet, ToClient, ToServer, connect, receive, send};
use dfo_server::{
    Config,
    db::Db,
    game::guild::{Fellow, Fellowship},
};
use serde_json::json;
use std::{
    net::TcpStream,
    path::PathBuf,
    time::{Duration, Instant},
};

const STAT_BOOST: u16 = 200;
const EXP_BOOST: u16 = 201;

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

    fn guild(&mut self, step: GuildStep) {
        send(&mut self.0, &ToServer::Guild(step)).unwrap();
    }

    fn refused(&mut self, step: GuildStep) -> String {
        self.guild(step);
        self.wait("no: refusal", |m| if let ToClient::Refused { reason } = m { Some(reason.clone()) } else { None })
    }

    fn card(&mut self, what: &str, right: impl Fn(&Guild) -> bool) -> Guild {
        self.wait(what, |m| if let ToClient::Guild(Some(g)) = m { right(g).then(|| g.clone()) } else { None })
    }

    fn sheet(&mut self, what: &str, right: impl Fn(&Sheet) -> bool) -> Sheet {
        self.wait(what, |m| if let ToClient::Sheet(s) = m { right(s).then(|| s.clone()) } else { None })
    }

    /// The guild beside somebody's name.
    fn badge(&mut self, of: &str, guild: Option<&str>) {
        self.wait("a badge", |m| match m {
            ToClient::Appear(c) if c.name == of && matches!(c.look, Look::Player { .. }) => {
                (c.badge.as_ref().map(|b| b.guild.as_str()) == guild).then_some(())
            }
            _ => None,
        });
    }
}

#[test]
fn guilds_are_founded_and_grow() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    if !client.join("Script.pvf").exists() {
        return eprintln!("skipped: no original client");
    }
    let database = std::env::temp_dir().join(format!("dfo_guilds_{}.sqlite", std::process::id()));
    let _ = std::fs::remove_file(&database);
    {
        let db = Db::open(&database).unwrap();
        let mut numbers = Vec::new();
        for name in ["Asha", "Bren", "Cole"] {
            // Bucken stands in the middle of Hendon Myre.
            let save = json!({
                "name": name, "job": 0, "town": 2, "area": 1, "worn": {}, "exp": 60_000, "gold": 2_000_000,
                "nx_seeded": true, "bag": [[1008, 5]],
            });
            let account = db.register(name, "password").unwrap();
            numbers.push(db.create(account, &serde_json::from_value(save).unwrap()).unwrap());
        }
        // One that is about to reach the next level.
        let cole = Fellow {
            character: numbers[2], name: "Cole".into(), job: 0, grow_type: 0, level: 1, rank: 0, memo: String::new(), seen: 0,
        };
        let guild = Fellowship {
            name: "Oldies".into(), mark: 5, level: 1, exp: 1350, notice: String::new(), skills: [].into(), members: vec![cole],
            wars: [0; 2],
        };
        db.found_guild(&guild).unwrap();
    }
    let server = || {
        let (client, content, database) = (client.clone(), vec![root.join("content")], database.clone());
        dfo_server::start(Config { address: "127.0.0.1:0".into(), client, content, database, fatigue: false }).unwrap()
    };
    let running = server();
    let address = running.address;
    let enter = |name: &str| {
        let mut p = Player(connect(address).unwrap());
        send(&mut p.0, &ToServer::Login { name: name.into(), password: "password".into() }).unwrap();
        let id = p.wait("characters", |m| if let ToClient::Characters(c) = m { Some(c[0].id) } else { None });
        send(&mut p.0, &ToServer::Play { id }).unwrap();
        let sheet = p.sheet("the first sheet", |s| !s.bag.is_empty());
        (p, sheet)
    };
    let ((mut a, _), (mut b, plain), (mut c, own)) = (enter("Asha"), enter("Bren"), enter("Cole"));
    c.card("the guild from before", |g| g.name == "Oldies" && g.exp == g.need);

    // Founding one costs what the original says, and its name is its own.
    let found = |name: &str| GuildStep::Found { name: name.into(), mark: 7 };
    assert!(a.refused(found("oldies")).contains("already is a guild"));
    // Nor is every name allowed.
    assert!(a.refused(found("G-M")).contains("cannot use that name"));
    a.guild(found("Newbies"));
    a.sheet("it was paid", |s| s.gold == 1_700_000);
    let guild = a.card("one's own guild", |g| g.name == "Newbies");
    assert_eq!((guild.level, guild.need, guild.price, guild.points, guild.rank, guild.mark), (1, 1350, 300_000, 1, 0, 7));
    b.badge("Asha", Some("Newbies"));

    // Somebody joins, as a recruit, who has few rights and nothing of what the guild learns.
    let invite = |name: &str| GuildStep::Invite { name: name.into() };
    assert!(a.refused(invite("Cole")).contains("already in a guild"));
    a.guild(invite("Bren"));
    let asked = |m: &ToClient| if let ToClient::GuildInvite { from, guild } = m { Some((from.clone(), guild.clone())) } else { None };
    assert_eq!(b.wait("an invitation", asked), ("Asha".into(), "Newbies".into()));
    b.guild(GuildStep::Answer { accept: true });
    let guild = a.card("two members", |g| g.members.len() == 2);
    assert_eq!((guild.members[1].name.as_str(), guild.members[1].rank), ("Bren", 5));
    assert!(guild.members.iter().all(|m| m.place.is_some()));
    assert!(b.refused(GuildStep::Expel { name: "Asha".into() }).contains("cannot expel"));
    assert!(b.refused(GuildStep::Notice { text: "Mine!".into() }).contains("Only"));
    a.guild(GuildStep::Notice { text: "Welcome.".into() });
    b.card("the announcement", |g| g.notice == "Welcome.");
    b.guild(GuildStep::Say { text: "Hello /hi damn".into() });
    let said = |m: &ToClient| if let ToClient::GuildSaid { from, text } = m { Some((from.clone(), text.clone())) } else { None };
    assert_eq!(a.wait("a word", said), ("Bren".into(), "Hello /hi #$%^&".into()));

    // The first point goes into more experience; the stats need a higher level.
    assert!(a.refused(GuildStep::Learn { skill: STAT_BOOST }).contains("level 2"));
    a.guild(GuildStep::Learn { skill: EXP_BOOST });
    let guild = a.card("the first skill", |g| g.points == 0);
    let lesson = |g: &Guild, skill: u16| g.lessons.iter().find(|l| l.skill == skill).unwrap().clone();
    let boost = lesson(&guild, EXP_BOOST);
    assert_eq!((boost.level, boost.most, boost.required), (1, 5, 3));
    assert_eq!(boost.gives, [vec![1.0], vec![2.0]]);

    // The older one is raised and learns to be stronger, which its members feel at once unless they are recruits.
    c.guild(GuildStep::Grow);
    c.card("the next level", |g| g.level == 2 && g.exp == 0 && g.need == 4894 && g.points == 2);
    assert!(c.refused(GuildStep::Grow).contains("experience"));
    c.guild(GuildStep::Learn { skill: STAT_BOOST });
    let more = own.stats.strength + 4.0;
    c.sheet("stronger", |s| (s.stats.strength - more).abs() < 0.01 && s.gold == 1_600_000);
    b.guild(GuildStep::Leave);
    b.wait("out", |m| matches!(m, ToClient::Guild(None)).then_some(()));
    c.guild(invite("Bren"));
    b.wait("another invitation", asked);
    b.guild(GuildStep::Answer { accept: true });
    b.card("the older guild", |g| g.name == "Oldies" && g.rank == 5);
    let sheet = b.sheet("a recruit", |_| true);
    assert!((sheet.stats.strength - plain.stats.strength).abs() < 0.01);
    c.guild(GuildStep::Rank { name: "Bren".into(), rank: 4 });
    b.sheet("no longer a recruit", |s| (s.stats.strength - plain.stats.strength - 4.0).abs() < 0.01);

    // A master has to hand it on before leaving, and there is only one.
    assert!(c.refused(GuildStep::Leave).contains("Guild Master first"));
    c.guild(GuildStep::Rank { name: "Bren".into(), rank: 0 });
    let guild = c.card("another master", |g| g.rank == 1);
    assert_eq!(guild.members.iter().filter(|m| m.rank == 0).count(), 1);
    b.guild(GuildStep::Expel { name: "Cole".into() });
    c.wait("thrown out", |m| matches!(m, ToClient::Guild(None)).then_some(()));
    c.sheet("as weak as before", |s| (s.stats.strength - own.stats.strength).abs() < 0.01);

    // What is left is there after a restart, and gone once it is disbanded.
    a.guild(GuildStep::Disband);
    a.wait("no guild", |m| matches!(m, ToClient::Guild(None)).then_some(()));
    drop((a, b, c));
    running.stop();
    let db = Db::open(&database).unwrap();
    let left = db.guilds().unwrap();
    assert_eq!(left.iter().map(|(_, g)| (g.name.as_str(), g.level, g.members.len())).collect::<Vec<_>>(), [("Oldies", 2, 1)]);
    drop(db);
    let _ = std::fs::remove_file(&database);
}

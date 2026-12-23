//! Which attacks of monsters do nothing: `idlers INDEX...` lets each fight somebody who stands still for a minute and
//! tells, for every attack it used, how often it did, how many blows landed and how many things or others came of it.

use dfo_data::Content;
use dfo_sim::*;
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

const ME: Id = 1;
const FOE: Id = 2;

fn main() -> anyhow::Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    let library = Arc::new(Library::new(Arc::new(Content::open(client, vec![root.join("content")])?))?);
    let far = std::env::var_os("FAR").is_some();
    let down = std::env::var_os("DOWN").is_some();
    let level = std::env::var("LEVEL").ok().and_then(|l| l.parse().ok()).unwrap_or(30);
    for index in std::env::args().skip(1).filter_map(|n| n.parse::<i32>().ok()) {
        let body = match library.monster(index, level, 0) {
            Ok(body) => body,
            Err(e) => {
                println!("{index}: {e:#}");
                continue;
            }
        };
        let name = body.name.clone();
        // For each attack: uses, blows, things.
        let mut found: BTreeMap<u8, [u32; 3]> = BTreeMap::new();
        let mut mistakes = std::collections::BTreeSet::new();
        for seed in 1..=3 {
            let mut r = Room::new(Ground::open(1600.0, 400.0), seed).with_library(library.clone(), 0);
            r.add(Actor::new(ME, CHARACTERS, Arc::new(library.player(0, 0, 40, &[])?), [700.0, 200.0, 0.0]));
            r.actors.get_mut(&ME).unwrap().stats.hp_max = 1e7;
            r.add(Actor::new(FOE, MONSTERS, body.clone(), [900.0, 200.0, 0.0]));
            let mut last = None;
            for t in 0..(45.0 / TICK) as u32 {
                let me = r.actors.get_mut(&ME).unwrap();
                me.hp = 1e7;
                // With FAR it does not stand still: every four seconds somewhere else.
                if far && t % 240 == 0 {
                    let at = r.actors.get(&FOE).map_or(700.0, |f| f.pos[0]);
                    let off = [-200.0, 8.0, 380.0, -60.0, 130.0, -300.0][(t / 240 % 6) as usize];
                    let to = at + off;
                    let to = if (50.0..1550.0).contains(&to) { to } else { at - off };
                    r.actors.get_mut(&ME).unwrap().pos = [to, 200.0, 0.0];
                }
                if let Some(foe) = r.actors.get_mut(&FOE) {
                    // Some things only happen once it is hurt.
                    let share = [0.9, 0.65, 0.35, 0.12][(t as usize / 675).min(3)];
                    foe.hp = foe.stats.hp_max * share;
                    let now = match foe.state {
                        State::Attack(n) => Some(n),
                        // What a program begins of itself, counted from 100.
                        State::Custom(n) => Some(100 + n),
                        _ => None,
                    };
                    if let Some(n) = now
                        && last != now
                    {
                        found.entry(n).or_default()[0] += 1;
                    }
                    if now.is_some() {
                        last = now;
                    } else if t % 90 == 0 {
                        // A thrown thing may land a little later.
                        last = None;
                    }
                }
                if std::env::var_os("SHOW").is_some() && t % 10 == 0 && seed == 1 {
                    let say = |id| r.actors.get(&id).map(|f| (f.pos, f.state, f.frame, f.left));
                    println!("{t}: {:?} against {:?}", say(FOE), say(ME));
                }
                // With DOWN it is thrown now and then, and a player who fights back wounds it.
                if down && t % 420 == 200 {
                    r.actors.get_mut(&FOE).into_iter().for_each(|f| f.throw(60.0, 300.0));
                }
                if down && t % 60 == 0 {
                    r.actors.get_mut(&ME).unwrap().begin_attack(0);
                }
                r.step();
                // A blow may land in the very step in which its attack begins.
                if let Some(State::Attack(n)) = r.actors.get(&FOE).map(|f| f.state)
                    && last != Some(n)
                {
                    found.entry(n).or_default()[0] += 1;
                    last = Some(n);
                }
                for event in std::mem::take(&mut r.events) {
                    let Some(n) = last else { continue };
                    match event {
                        Event::Hit { to: ME, .. } if std::env::var_os("SHOW").is_some() && seed == 1 => println!("{t}: a blow of attack {n}"),
                        Event::Hit { to: ME, .. } => found.entry(n).or_default()[1] += 1,
                        Event::Arrived { id } if std::env::var_os("SHOW").is_some() => {
                            let thing = r.actors.get(&id).map(|a| (a.body.index, a.pos, a.vel));
                            println!("{t}: from {:?} comes {thing:?}", r.actors.get(&FOE).map(|a| a.pos));
                        }
                        Event::Arrived { .. } => found.entry(n).or_default()[2] += 1,
                        _ => {}
                    }
                }
            }
            mistakes.extend(r.mistakes());
        }
        mistakes.iter().for_each(|m| println!("{index} {name}: MISTAKE {m}"));
        let has: Vec<u8> = (0..16).filter(|n| body.clips.contains_key(&Motion::Attack(*n))).collect();
        let idle: Vec<_> = found.iter().filter(|(_, f)| f[1] + f[2] == 0).map(|(n, f)| format!("{n} ({}x)", f[0])).collect();
        let never: Vec<_> = has.iter().filter(|n| !found.contains_key(n)).collect();
        let blows: u32 = found.values().map(|f| f[1]).sum();
        println!("{index} {name}: attacks {has:?}, blows {blows}, idle {idle:?}, never used {never:?}");
        let each: Vec<_> = found.iter().map(|(n, [uses, blows, things])| format!("{n}: {uses}x {blows}b {things}t")).collect();
        println!("    {}", each.join(" | "));
        // Of those never used: whether their pictures have boxes that hit, whether there is a file about the blow, a
        // script, and what they are weighed by.
        let habits = body.habits.as_ref();
        for n in never {
            let motion = Motion::Attack(*n);
            let boxes = body.clips[&motion].frames.iter().any(|f| !f.hits.is_empty());
            let choice = habits.and_then(|h| h.attacks.iter().find(|c| c.attack == *n));
            let (blow, script) = (body.attacks.contains_key(&motion), body.scripts.contains_key(&motion));
            println!("    {n}: boxes {boxes}, blow {blow}, script {script}, choice {:?}", choice.map(|c| (c.weight, c.area)));
        }
    }
    Ok(())
}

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
    for index in std::env::args().skip(1).filter_map(|n| n.parse::<i32>().ok()) {
        let body = match library.monster(index, 30, 0) {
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
        for seed in 1..=2 {
            let mut r = Room::new(Ground::open(1600.0, 400.0), seed).with_library(library.clone(), 0);
            r.add(Actor::new(ME, CHARACTERS, Arc::new(library.player(0, 0, 40, &[])?), [700.0, 200.0, 0.0]));
            r.actors.get_mut(&ME).unwrap().stats.hp_max = 1e7;
            r.add(Actor::new(FOE, MONSTERS, body.clone(), [900.0, 200.0, 0.0]));
            let mut last = None;
            for t in 0..(30.0 / TICK) as u32 {
                r.actors.get_mut(&ME).unwrap().hp = 1e7;
                if let Some(foe) = r.actors.get_mut(&FOE) {
                    // Some things only happen once it is hurt.
                    foe.hp = foe.stats.hp_max * if t > 900 { 0.4 } else { 0.9 };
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
                if std::env::var_os("SHOW").is_some() && t % 120 == 0 && seed == 1 {
                    let foe = &r.actors.get(&FOE);
                    println!("{t}: {:?}", foe.map(|f| (f.pos, f.state, f.target, f.left)));
                }
                r.step();
                for event in std::mem::take(&mut r.events) {
                    let Some(n) = last else { continue };
                    match event {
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

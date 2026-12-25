//! Pictures, animations and scripts from the original client, loaded when first needed.

use anyhow::{Context, Result};
use dfo_data::{
    Action, Amplify, Ani, AudioTags, CashShop, Character, Content, Creature, CutIn, Lessons, Raising, Duels, Dungeon, Emoticon, Enchanting, Episode, Equipment, Form, Goods, GoodsList, GraphicEffect, GuildRules, List,
    Monster, Npc, Object, Particle, Prices, Quest, QuestRules, RegionMap, Reseal, Shine, Shop, Skill, Speaker, Tables, Town, Upgrades, Voices, WorldMap, fill_image_name, normalize_job,
    quest_list,
};
use dfo_formats::{Packs, Script};
use dfo_protocol::Look;
use dfo_sim::{Motion, Scripts, extra_scripts, monster_scripts, motion_files, motion_named, object_scripts};
use godot::{
    classes::{
        AudioStream, AudioStreamOggVorbis, AudioStreamWav, Image, ImageTexture,
        audio_stream_wav::Format as WavFormat, image::Format,
    },
    prelude::*,
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    hash::Hash,
    path::PathBuf,
    rc::Rc,
    sync::Arc,
};

/// How a picture's colours are prepared. All kinds draw with the same blend
/// mode, for which colours are multiplied by alpha beforehand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ink {
    Plain,
    /// Adds light to what is behind it: its alpha is cleared.
    Glow,
    /// Only its shape, in white.
    Shape,
}

pub struct Picture {
    pub texture: Gd<ImageTexture>,
    pub offset: Vector2,
    pub size: Vector2,
}

/// Results by key; `None` remembers that loading failed, so it is tried once.
struct Cache<K, V>(RefCell<HashMap<K, Option<Rc<V>>>>);

impl<K: Hash + Eq + Clone, V> Cache<K, V> {
    fn new() -> Self {
        Self(RefCell::new(HashMap::new()))
    }

    fn get(&self, key: &K, what: &dyn Fn() -> String, load: impl FnOnce() -> Result<V>) -> Option<Rc<V>> {
        if let Some(found) = self.0.borrow().get(key) {
            return found.clone();
        }
        let loaded = load().inspect_err(|e| godot_warn!("{}: {e:#}", what())).ok().map(Rc::new);
        self.0.borrow_mut().insert(key.clone(), loaded.clone());
        loaded
    }
}

/// The coloured trail that a piece of gear leaves as it moves: its colour, and for how many ms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trail {
    pub color: [f32; 4],
    pub ms: f32,
}

/// One thing drawn as part of a fighter: its order, animation files and picture numbers.
#[derive(Default, Clone)]
struct Layer {
    order: i32,
    files: HashMap<Motion, String>,
    numbers: Vec<u32>,
    weapon: bool,
    trail: Option<Trail>,
}

/// One animation to draw for a motion.
pub struct Part<'a> {
    pub order: i32,
    pub ani: Rc<Ani>,
    pub numbers: &'a [u32],
    pub offset: [f32; 2],
    pub weapon: bool,
    pub trail: Option<Trail>,
}

/// What is left of a monster when it falls.
#[derive(Debug, Clone, Copy)]
pub struct Corpse {
    /// See [`Monster::die_effect`].
    pub effect: [i32; 3],
    pub weight: f32,
}

/// How a fighter looks: the body and everything worn, back to front.
#[derive(Default, Clone)]
pub struct Costume {
    layers: Vec<Layer>,
    /// Where the bare body comes among them.
    body: i32,
    pub weapon_sounds: Vec<String>,
    /// Pictures that a script adds to a motion: file, offset and order.
    added: HashMap<Motion, Vec<(String, [f32; 2], i32)>>,
    /// Shadows that do what it did a moment ago: how many, and how many ms each comes after the one before.
    pub shadows: Option<(u32, f32)>,
    /// Specks that rise from it all the time, and from where.
    pub pours: Vec<(String, [f32; 3])>,
    /// A spirit at its side: a folder with `stay1`, `stay2` and `move1`, `move2`, and its place.
    pub spirit: Option<(String, [f32; 3])>,
    /// Shown all the time, whatever it does.
    pub always: Vec<(String, i32)>,
    pub voices: Voices,
    pub corpse: Option<Corpse>,
    pub weight: f32,
    pub face: Option<(String, u32)>,
    /// What kinds of monster it is, as pictures of `category.img`.
    pub kinds: Vec<u32>,
    pub layer: Option<dfo_data::Layer>,
    /// The light around a reinforced weapon.
    pub shine: Option<Shine>,
    /// Goes along with whoever wears this.
    pub creature: Option<Rc<Creature>>,
}

/// A player's bare body among the layers. Read off the original's numbers:
/// "back" parts are below 1000 and "front" parts above.
pub const BODY_ORDER: i32 = 1000;
/// The same of a monster: an expeller's legs are at -200 and his head at 200.
const MONSTER_BODY_ORDER: i32 = 0;

/// Kinds of monster that have a picture, in the original's order.
const KINDS: [(&str, u32); 10] = [
    ("human", 0),
    ("beast", 1),
    ("plant", 2),
    ("insect", 3),
    ("machine", 4),
    ("hybrid", 5),
    ("devil", 6),
    ("spirit", 7),
    ("dragon", 8),
    ("undead", 9),
];

pub struct Assets {
    pub client: PathBuf,
    pub content: Arc<Content>,
    sprites: Packs,
    sounds: Packs,
    tags: AudioTags,
    characters: List,
    monsters: List,
    goods: GoodsList,
    shops: BTreeMap<i32, Shop>,
    pub prices: Prices,
    pub upgrades: Upgrades,
    pub amplify: Amplify,
    pub reseal: Reseal,
    pub cash: CashShop,
    quest_files: List,
    pub quest_rules: QuestRules,
    pub episodes: Vec<Episode>,
    pub regions: Vec<RegionMap>,
    /// Large pictures of people for conversations.
    pub portraits: HashMap<Speaker, (String, u32)>,
    fighters: List,
    npcs: List,
    objects: List,
    dungeons: List,
    world_maps: List,
    towns: List,
    creature_files: List,
    creatures: Cache<i32, Creature>,
    pub raising: Raising,
    /// By monster number.
    /// How weapons shine from +1 on.
    shines: Vec<Shine>,
    pub emoticons: Vec<Emoticon>,
    pub lessons: Lessons,
    /// What slides in for awakening skills, by class and skill.
    pub cut_ins: BTreeMap<(i32, u16), CutIn>,
    pub guild_price: i64,
    pub duels: Duels,
    pub enchanting: Enchanting,
    voices: HashMap<i32, Voices>,
    pictures: Cache<(String, u32, Ink), Picture>,
    particles: Cache<String, Arc<Particle>>,
    anis: Cache<String, Ani>,
    costumes: Cache<String, Costume>,
    streams: Cache<String, Gd<AudioStream>>,
    items: Cache<i32, Goods>,
    classes: Cache<i32, Character>,
    skills: Cache<(i32, u16), Skill>,
    quests: Cache<i32, Quest>,
    scripts: Cache<String, Script>,
    nx_avatar_cache: RefCell<HashMap<(i32, String), Vec<i32>>>,
    nx_creature_cache: RefCell<Option<Vec<i32>>>,
}

fn shops(content: &Content) -> Result<BTreeMap<i32, Shop>> {
    let list = Shop::list(content)?;
    let there = list.iter().filter(|(_, path)| content.exists(path));
    there.map(|(index, path)| Ok((*index, Shop::load(content, path)?))).collect()
}

impl Assets {
    pub fn open(client: PathBuf, mods: Vec<PathBuf>) -> Result<Self> {
        let content = Arc::new(Content::open(&client, mods)?);
        let goods = GoodsList::load(&content)?;
        Ok(Self {
            sprites: Packs::sprites(&client)?,
            sounds: Packs::sounds(&client)?,
            tags: AudioTags::load(&client)?,
            characters: content.list("character/character.usa.lst")?,
            monsters: content.list("monster/monster.usa.lst")?,
            cash: CashShop::load(&content, &goods)?,
            goods,
            shops: shops(&content)?,
            prices: Prices::load(&content)?,
            upgrades: Upgrades::load(&content)?,
            amplify: Amplify::load(&content)?,
            reseal: Reseal::load(&content)?,
            quest_files: quest_list(&content)?,
            quest_rules: QuestRules::load(&content)?,
            episodes: Episode::list(&content)?,
            regions: RegionMap::list(&content),
            portraits: dfo_data::portraits(&content),
            fighters: content.list("aicharacter/aicharacter.usa.lst")?,
            npcs: content.list("npc/npc.usa.lst")?,
            objects: {
                let mut objects = content.list("passiveobject/passiveobject.usa.lst")?;
                dfo_data::add_performers(&content, &mut objects);
                objects
            },
            dungeons: content.list("dungeon/dungeon.usa.lst")?,
            world_maps: content.list("worldmap/worldmap.usa.lst")?,
            towns: content.list("town/town.usa.lst")?,
            creature_files: content.list("creature/creature.usa.lst")?,
            creatures: Cache::new(),
            raising: Raising::load(&content)?,
            voices: Voices::of_monsters(&content),
            shines: Shine::all(&content)?,
            emoticons: Emoticon::all(&content)?,
            cut_ins: CutIn::all(&content)?,
            lessons: Lessons::load(&content)?,
            guild_price: GuildRules::load(&content)?.price,
            duels: Duels::load(&content)?,
            enchanting: Enchanting::load(&content)?,
            pictures: Cache::new(),
            particles: Cache::new(),
            anis: Cache::new(),
            costumes: Cache::new(),
            streams: Cache::new(),
            items: Cache::new(),
            classes: Cache::new(),
            skills: Cache::new(),
            quests: Cache::new(),
            scripts: Cache::new(),
            nx_avatar_cache: RefCell::new(HashMap::new()),
            nx_creature_cache: RefCell::new(None),
            client,
            content,
        })
    }

    pub fn picture(&self, name: &str, frame: u32, ink: Ink) -> Option<Rc<Picture>> {
        let key = (name.to_owned(), frame, ink);
        self.pictures.get(&key, &|| format!("picture {name} {frame}"), || {
            let mut s = self.sprites.sprite(name, frame as usize)?;
            for p in s.rgba.chunks_exact_mut(4) {
                let a = u16::from(p[3]);
                p[..3].iter_mut().for_each(|c| *c = if ink == Ink::Shape { a as u8 } else { (u16::from(*c) * a / 255) as u8 });
                if ink == Ink::Glow {
                    p[3] = 0;
                }
            }
            Ok(Picture {
                texture: texture(s.width, s.height, &s.rgba)?,
                offset: Vector2::new(s.x as f32, s.y as f32),
                size: Vector2::new(s.width as f32, s.height as f32),
            })
        })
    }

    /// For the interface, which draws pictures the ordinary way.
    pub fn plain_texture(&self, name: &str, frame: u32) -> Option<(Gd<ImageTexture>, Vector2)> {
        let s = self.sprites.sprite(name, frame as usize).ok()?;
        Some((texture(s.width, s.height, &s.rgba).ok()?, Vector2::new(s.x as f32, s.y as f32)))
    }

    /// The size of the sheet a picture was cut from, which is what the original goes by.
    pub fn canvas(&self, name: &str, frame: u32) -> Option<Vector2> {
        let [w, h] = self.sprites.sprite(name, frame as usize).ok()?.canvas;
        Some(Vector2::new(w as f32, h as f32))
    }

    pub fn ani(&self, path: &str) -> Option<Rc<Ani>> {
        self.anis.get(&path.to_owned(), &|| format!("animation {path}"), || self.load_ani(path))
    }

    /// `a/b#0,1.ani` is `a/b.ani` with those numbers in the names of its pictures. With `+` after them it glows, and
    /// with `!` its last frame stays for good.
    /// `worn/JOB/LAYER/etc 12/6/FILE.equ.ani` is one frame of what somebody of that class wears.
    fn load_ani(&self, path: &str) -> Result<Ani> {
        if let Some(rest) = path.strip_prefix("worn/") {
            return self.worn_frame(rest.trim_end_matches(".ani")).context("nothing worn like that");
        }
        let Some((file, numbers)) = path.split_once('#') else { return Ani::load(&self.content, path) };
        let numbers = numbers.trim_end_matches(".ani");
        let (glows, stays) = (numbers.contains('+'), numbers.contains('!'));
        let numbers: Vec<u32> = numbers.trim_end_matches(['+', '!']).split(',').filter_map(|n| n.parse().ok()).collect();
        let mut ani = Ani::load(&self.content, &format!("{file}.ani"))?;
        for frame in &mut ani.frames {
            if let Some((image, _)) = &mut frame.image {
                *image = fill_image_name(image, &numbers);
            }
            if glows {
                frame.effect = GraphicEffect::LinearDodge;
            }
        }
        if let Some(last) = ani.frames.last_mut().filter(|_| stays) {
            last.delay = crate::effects::WAITS_MS as _;
        }
        Ok(ani)
    }

    fn worn_frame(&self, which: &str) -> Option<Ani> {
        let parts: Vec<_> = which.splitn(5, '/').collect();
        let &[job, layer, motion, frame, file] = parts.as_slice() else { return None };
        let (frame, layer): (usize, usize) = (frame.parse().ok()?, layer.parse().ok()?);
        let item = Equipment::load(&self.content, file).ok()?;
        let mut layers = worn_layers(&item, item.layers_for(&self.class(job.parse().ok()?)?.job));
        layers.sort_by_key(|l| l.order);
        let mut ani = (*self.ani(layers.get(layer)?.files.get(&motion_named(motion)?)?)?).clone();
        ani.frames = vec![ani.frames.get(frame)?.clone()];
        if let Some((image, _)) = &mut ani.frames[0].image {
            *image = fill_image_name(image, &item.variation);
        }
        Some(ani)
    }

    pub fn particle(&self, path: &str) -> Option<Arc<Particle>> {
        let load = || Ok(Arc::new(Particle::load(&self.content, path)?));
        self.particles.get(&path.to_owned(), &|| format!("particles {path}"), load).map(|p| (*p).clone())
    }

    pub fn script(&self, path: &str) -> Option<Rc<Script>> {
        if !self.content.exists(path) {
            return None;
        }
        self.scripts.get(&path.to_owned(), &|| path.to_owned(), || self.content.script(path))
    }

    pub fn item(&self, index: i32) -> Option<Rc<Goods>> {
        self.items.get(&index, &|| format!("item {index}"), || self.goods.read(&self.content, index))
    }

    /// What the original's shop sells in one of its tabs, in its order. Each row is as long as `wide`.
    /// It names some things that this version does not have.
    fn sold(&self, tab: &str, wide: usize) -> Vec<i32> {
        let Some(script) = self.script("etc/newcashshop.etc") else { return Vec::new() };
        let mut seen = std::collections::HashSet::new();
        let rows = script.get(tab).unwrap_or_default().chunks_exact(wide);
        let known = |i: &i32| self.goods.equipment.contains_key(i) || self.goods.stackables.contains_key(i);
        rows.filter_map(|row| Some(row[1].as_i64()? as i32)).filter(|i| known(i) && seen.insert(*i)).collect()
    }

    /// The avatars for one place of a class, such as `hair avatar`.
    pub fn nx_avatars(&self, job: i32, slot: &str) -> Vec<i32> {
        let key = (job, slot.to_owned());
        if let Some(cached) = self.nx_avatar_cache.borrow().get(&key) {
            return cached.clone();
        }
        let folder = match job {
            0 => "swordman/avatar",
            1 => "fighter/avatar",
            2 => "gunner/avatar",
            3 => "mage/avatar",
            4 => "priest/avatar",
            5 => "gunner/at_avatar",
            _ => return Vec::new(),
        };
        let kind = match slot {
            "hat avatar" => "cap",
            "hair avatar" => "hair",
            "face avatar" => "face",
            "breast avatar" => "neck",
            "coat avatar" => "coat",
            "skin avatar" => "skin",
            "waist avatar" => "belt",
            "pants avatar" => "pants",
            "shoes avatar" => "shoes",
            _ => return Vec::new(),
        };
        let folder = format!("equipment/character/{folder}/{kind}/");
        let mut out = self.sold("avatar", 6);
        out.retain(|i| self.goods.equipment.get(i).is_some_and(|p| p.starts_with(&folder)));
        out.retain(|i| self.gear(*i).is_some_and(|e| e.slot == slot && e.icon.is_some() && !e.name.trim().is_empty()));
        self.nx_avatar_cache.borrow_mut().insert(key, out.clone());
        out
    }

    /// Eggs: those the shop sold one by one, then those that came in its packages.
    pub fn nx_creatures(&self) -> Vec<i32> {
        if let Some(cached) = self.nx_creature_cache.borrow().as_ref() {
            return cached.clone();
        }
        let mut out = self.sold("creature", 9);
        let others = self.goods.equipment.iter().filter(|(_, p)| p.starts_with("equipment/creature/egg_"));
        let others: Vec<i32> = others.map(|(i, _)| *i).filter(|i| !out.contains(i)).collect();
        out.extend(others);
        out.retain(|i| self.creature(*i).is_some());
        *self.nx_creature_cache.borrow_mut() = Some(out.clone());
        out
    }

    /// The same for something to wear.
    fn gear(&self, index: i32) -> Option<Arc<Equipment>> {
        match &*self.item(index)? {
            Goods::Equipment(e) => Some(e.clone()),
            Goods::Stackable(_) => None,
        }
    }

    pub fn shop(&self, index: i32) -> Option<&Shop> {
        self.shops.get(&index)
    }

    pub fn class(&self, job: i32) -> Option<Rc<Character>> {
        self.classes.get(&job, &|| format!("class {job}"), || {
            Character::load(&self.content, self.characters.get(&job).context("not in the list")?)
        })
    }

    pub fn jobs(&self) -> impl Iterator<Item = i32> {
        self.characters.keys().copied()
    }

    fn skill_list(&self, job: i32) -> Result<List> {
        let class = self.class(job).context("no such class")?;
        self.content.list(&format!("skill/{}skill.lst", normalize_job(&class.job)))
    }

    pub fn skill_indexes(&self, job: i32) -> Vec<u16> {
        self.skill_list(job).map(|l| l.keys().filter_map(|&k| k.try_into().ok()).collect()).unwrap_or_default()
    }

    pub fn skill(&self, job: i32, skill: u16) -> Option<Rc<Skill>> {
        self.skills.get(&(job, skill), &|| format!("skill {skill} of class {job}"), || {
            let list = self.skill_list(job)?;
            Skill::load(&self.content, list.get(&skill.into()).context("not in the list")?)
        })
    }

    /// Whether there is a program for a skill.
    pub fn performs(&self, job: i32, skill: u16) -> bool {
        let list = self.skill_list(job).unwrap_or_default();
        let Some(file) = list.get(&skill.into()).map(|f| f.trim_end_matches(".skl")) else { return false };
        // The female Gunner runs the Gunner's programs when she has no separate override.
        let gunner = file.strip_prefix("skill/atgunner/").map(|s| format!("skill/gunner/{s}"));
        // Skills that all classes have are written once.
        let common = format!("skill/common/{}", file.rsplit('/').next().unwrap_or(file));
        [Some(file.to_owned()), gunner, Some(common)]
            .into_iter()
            .flatten()
            .any(|f| self.content.exists(&format!("remake/{f}.rhai")))
    }

    pub fn npc(&self, index: i32) -> Option<Npc> {
        Npc::load(&self.content, index, self.npcs.get(&index)?).ok()
    }

    pub fn quest(&self, index: i32) -> Option<Rc<Quest>> {
        let load = || Quest::load(&self.content, self.quest_files.get(&index).context("not in the list")?);
        self.quests.get(&index, &|| format!("quest {index}"), load)
    }

    pub fn monster_name(&self, index: i32) -> String {
        let load = |path: &String| Monster::load(&self.content, path).ok();
        self.monsters.get(&index).and_then(load).map(|m| m.name).unwrap_or_default()
    }

    /// Someone who fights like a player: their name, class, sub-class and level.
    pub fn fighter(&self, index: i32) -> Option<(String, i32, i32, u32)> {
        let who = dfo_data::Fighter::load(&self.content, self.fighters.get(&index)?).ok()?;
        Some((who.name.trim().to_owned(), who.job, who.grow_type as i32, who.level))
    }

    /// Their name alone.
    pub fn fighter_name(&self, index: i32) -> String {
        let script = self.fighters.get(&index).and_then(|path| self.script(path));
        script.map(|s| self.content.tag_text(&s, "minimum info")).unwrap_or_default()
    }

    pub fn fighter_job(&self, index: i32) -> Option<i32> {
        let script = self.fighters.get(&index).and_then(|path| self.script(path))?;
        Some(script.get("minimum info")?.get(1)?.as_i64()? as i32)
    }

    pub fn object(&self, index: i32) -> Option<Object> {
        let path = self.objects.get(&index).filter(|p| self.content.exists(p))?;
        Object::load(&self.content, path).ok()
    }

    /// The health of a monster without any strong or weak points.
    pub fn usual_health(&self, level: u32) -> Option<f64> {
        Some(Tables::load(&self.content).ok()?.monster(level).hp)
    }

    pub fn dungeon(&self, index: i32) -> Option<Dungeon> {
        Dungeon::load(&self.content, self.dungeons.get(&index)?).ok()
    }

    pub fn town_name(&self, index: i32) -> String {
        let town = self.towns.get(&index).and_then(|p| Town::load(&self.content, p).ok());
        town.map(|t| t.name).unwrap_or_default()
    }

    /// The first world map that shows a dungeon.
    pub fn world_map(&self, dungeon: i32) -> Option<WorldMap> {
        let files = self.world_maps.values().filter(|p| self.content.exists(p));
        let mut maps = files.filter_map(|p| WorldMap::load(&self.content, p).ok());
        maps.find(|m| m.dungeons.iter().any(|(d, _)| *d == dungeon))
    }

    // ---- fighters ----

    /// How someone looks who has taken these forms, the last one on top.
    pub fn costume_in(&self, look: &Look, forms: &[String]) -> Option<Rc<Costume>> {
        let plain = self.costume(look)?;
        Some(forms.iter().filter_map(|name| Form::load(&self.content, name).ok()).fold(plain, |c, f| Rc::new(c.in_form(&f))))
    }

    pub fn costume(&self, look: &Look) -> Option<Rc<Costume>> {
        let key = format!("{look:?}");
        self.costumes.get(&key, &|| key.clone(), || match look {
            Look::Player { job, grow_type, worn, shine } | Look::Fighter { job, grow_type, worn, shine, .. } => {
                self.dress(*job, *grow_type, worn, *shine)
            }
            Look::Monster { index, .. } => {
                let m = Monster::load(&self.content, self.monsters.get(index).context("not in the list")?)?;
                let mut files = motions(motion_files(&m.motions, &m.attack_motions, &m.etc_motions));
                let added = self.scripted(&mut files, monster_scripts(&m));
                let mut layers = vec![Layer { order: MONSTER_BODY_ORDER, files, ..Layer::default() }];
                for (file, numbers) in &m.equipment {
                    let file = format!("equipment/{file}");
                    if !self.content.exists(&file) {
                        continue;
                    }
                    let mut item = Equipment::load(&self.content, &file)?;
                    if !numbers.is_empty() {
                        item.variation.clone_from(numbers);
                    }
                    layers.extend(worn_layers(&item, item.layers.iter()));
                }
                let weight = m.stat("weight", m.level[0]).unwrap_or(60_000.0) as f32;
                Ok(Costume {
                    added,
                    voices: self.voices.get(index).cloned().unwrap_or_default(),
                    corpse: Some(Corpse { effect: m.die_effect, weight }),
                    weight,
                    face: m.face.clone(),
                    kinds: KINDS.iter().filter(|(k, _)| m.categories.iter().any(|c| c == k)).map(|k| k.1).collect(),
                    body: MONSTER_BODY_ORDER,
                    ..Costume::new(layers)
                })
            }
            Look::Npc { index } => {
                let ani = self.npc(*index).and_then(|n| n.ani).context("has no picture")?;
                let same = [Motion::Waiting, Motion::Move, Motion::Dash, Motion::SimpleRest, Motion::SimpleMove];
                let files = motions(same.into_iter().map(|m| (m, ani.as_str())));
                Ok(Costume::new(vec![Layer { order: BODY_ORDER, files, ..Layer::default() }]))
            }
            Look::Object { index } => {
                let o = Object::load(&self.content, self.objects.get(index).context("not in the list")?)?;
                let etc = o.etc_anis.iter().enumerate();
                let etc = etc.filter_map(|(i, f)| Some((Motion::Etc(i as u8), f.as_deref()?)));
                let mut files = motions(o.ani.as_deref().map(|f| (Motion::Waiting, f)).into_iter().chain(etc));
                let added = self.scripted(&mut files, object_scripts(&o));
                let layers = vec![Layer { order: BODY_ORDER, files, numbers: vec![0], ..Layer::default() }];
                Ok(Costume { added, always: o.effects.clone(), layer: Some(o.layer), ..Costume::new(layers) })
            }
        })
    }

    /// Add the animations of scripts where there is none yet, in the way the
    /// server does, and return the pictures they add.
    fn scripted(
        &self,
        files: &mut HashMap<Motion, String>,
        scripts: Scripts,
    ) -> HashMap<Motion, Vec<(String, [f32; 2], i32)>> {
        files.retain(|_, f| self.content.exists(f));
        let extras = extra_scripts(&self.content, &scripts);
        let extras = extras.into_iter().enumerate().map(|(i, (_, action))| (Motion::Extra(i as u8), action));
        let all: Vec<(Motion, Arc<Action>)> = scripts.into_iter().chain(extras).collect();
        for (motion, action) in &all {
            if let Some(ani) = action.ani.as_ref().filter(|f| self.content.exists(f)) {
                files.entry(*motion).or_insert_with(|| ani.clone());
            }
        }
        if let Some(still) = files.get(&Motion::Waiting).cloned() {
            for (motion, _) in &all {
                files.entry(*motion).or_insert_with(|| still.clone());
            }
        }
        all.into_iter().filter(|(_, a)| !a.sub_anis.is_empty()).map(|(m, a)| (m, a.sub_anis.clone())).collect()
    }

    /// The companion that an item brings, if it is one.
    pub fn creature(&self, item: i32) -> Option<Rc<Creature>> {
        let species = self.gear(Some(item).filter(|&i| i >= 0)?).filter(|e| e.slot == "creature")?.species?;
        let file = self.creature_files.get(&species)?;
        self.creatures.get(&species, &|| format!("creature {species}"), || Creature::load(&self.content, file))
    }

    fn dress(&self, job: i32, grow_type: u8, worn: &[i32], shine: u8) -> Result<Costume> {
        let class = self.class(job).context("no such class")?;
        let file = format!("remake/class/{}.cls", normalize_job(&class.job));
        let own = self.script(&file);
        let outfit = own.as_ref().and_then(|s| s.numbers("outfit")).unwrap_or_default();
        // Plain clothes first, so that anything worn in the same place replaces them.
        let mut by_slot = BTreeMap::new();
        for item in outfit.iter().map(|&i| i as i32).chain(worn.iter().copied()).filter_map(|i| self.gear(i)) {
            by_slot.insert(item.slot.clone(), item);
        }
        let skin = by_slot.get("skin avatar").map(|s| s.variation.clone()).unwrap_or_default();
        let files = motions(motion_files(&class.motions, &class.attack_motions, &class.etc_motions));
        let mut layers = vec![Layer { order: BODY_ORDER, files, numbers: skin, ..Layer::default() }];
        layers.extend(by_slot.values().flat_map(|i| worn_layers(i, i.layers_for(&class.job))));
        // What shows the sub-class, such as the Monk's glowing fists, comes on top of whatever is worn.
        let marks = own.as_ref().and_then(|s| s.block("sub-class look")).unwrap_or_default();
        let (mut pours, mut spirit) = (Vec::new(), None);
        for mark in marks.chunks_exact(5).filter(|m| m[0].as_i64() == Some(grow_type.into())) {
            let Some(file) = mark[1].as_str() else { continue };
            let at = [2, 3, 4].map(|i| mark[i].as_f64().unwrap_or(0.0) as f32);
            if file.ends_with(".ptl") {
                pours.push((file.to_owned(), at));
            } else if let Some(folder) = file.strip_suffix('*') {
                spirit = Some((folder.to_owned(), at));
            } else {
                let item = Equipment::load(&self.content, file)?;
                layers.extend(worn_layers(&item, item.layers_for(&class.job)));
            }
        }
        let weapon = by_slot.get("weapon").map_or(0, |w| w.sub_type as usize);
        Ok(Costume {
            weapon_sounds: class.weapon_sounds.get(weapon).cloned().unwrap_or_default(),
            voices: own.map(|s| Voices::of_class(&s)).unwrap_or_default(),
            weight: class.initial.get("weight") as f32,
            creature: worn.iter().find_map(|&i| self.creature(i)),
            pours,
            spirit,
            shine: self.shines.get(usize::from(shine).min(self.shines.len()).wrapping_sub(1)).cloned(),
            ..Costume::new(layers)
        })
    }

    // ---- sounds ----

    /// A sound tag as something Godot can play. The flag says it is music.
    pub fn stream(&self, tag: &str, roll: f32) -> Option<(Gd<AudioStream>, bool)> {
        let (file, music) = self.tags.file(tag, roll)?;
        let stream = self.streams.get(&file.to_owned(), &|| format!("sound {tag}"), || {
            if music {
                let bytes = std::fs::read(self.client.join(file)).with_context(|| file.to_owned())?;
                let mut ogg = AudioStreamOggVorbis::load_from_buffer(&bytes.into()).context("not an ogg file")?;
                ogg.set_loop(true);
                Ok(ogg.upcast())
            } else {
                let bytes = self.sounds.data(file)?;
                let other = || AudioStreamWav::load_from_buffer(&PackedByteArray::from(&bytes[..]));
                Ok(wav(&bytes).or_else(other).context("not a sound file")?.upcast())
            }
        })?;
        Some(((*stream).clone(), music))
    }
}

fn texture(width: u32, height: u32, rgba: &[u8]) -> Result<Gd<ImageTexture>> {
    let image =
        Image::create_from_data(width as i32, height as i32, false, Format::RGBA8, &PackedByteArray::from(rgba));
    ImageTexture::create_from_image(&image.context("bad picture size")?).context("no texture")
}

/// Read a plain PCM file ourselves: many of the original's have lengths in their
/// headers that are wrong, which Godot's reader complains about.
fn wav(bytes: &[u8]) -> Option<Gd<AudioStreamWav>> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut at, mut format) = (12, None);
    loop {
        let (kind, size) = (bytes.get(at..at + 4)?, u32_at(at + 4)? as usize);
        let body = at + 8;
        if kind == b"fmt " {
            format = Some((u16_at(body)?, u16_at(body + 2)?, u32_at(body + 4)?, u16_at(body + 14)?));
        } else if kind == b"data" {
            let (1, channels @ 1..=2, rate, bits @ (8 | 16)) = format? else { return None };
            let end = bytes.len().min(body.saturating_add(size));
            let whole = usize::from(channels * bits / 8);
            let mut data = bytes[body..body + (end - body) / whole * whole].to_vec();
            if bits == 8 {
                // These files count from 0 to 255, Godot from -128 to 127.
                data.iter_mut().for_each(|b| *b ^= 0x80);
            }
            let mut wav = AudioStreamWav::new_gd();
            wav.set_format(if bits == 8 { WavFormat::FORMAT_8_BITS } else { WavFormat::FORMAT_16_BITS });
            wav.set_mix_rate(rate as i32);
            wav.set_stereo(channels == 2);
            wav.set_data(&PackedByteArray::from(data.as_slice()));
            return Some(wav);
        }
        at = body.checked_add(size)?.next_multiple_of(2);
    }
}

fn motions<'a>(files: impl Iterator<Item = (Motion, &'a str)>) -> HashMap<Motion, String> {
    files.map(|(motion, file)| (motion, file.to_owned())).collect()
}

fn worn_layers<'a>(item: &Equipment, layers: impl Iterator<Item = &'a dfo_data::EquipLayer>) -> Vec<Layer> {
    let layer = |l: &dfo_data::EquipLayer| Layer {
        order: l.order,
        files: motions(motion_files(&l.motions, &l.attack_motions, &l.etc_motions)),
        numbers: item.variation.clone(),
        weapon: item.slot == "weapon",
        trail: item.trail.map(|[r, g, b, a, ms]| Trail { color: [r, g, b, a].map(|c| c / 255.0), ms }),
    };
    layers.map(layer).collect()
}

/// The picture of an animation frame, in the ink it asks for unless another is given.
pub fn frame_picture(
    assets: &Assets,
    ani: &Ani,
    frame: usize,
    numbers: &[u32],
    ink: Option<Ink>,
) -> Option<Rc<Picture>> {
    let f = ani.frames.get(frame)?;
    let (image, index) = f.image.as_ref()?;
    let ink = ink.unwrap_or(match f.effect {
        GraphicEffect::LinearDodge | GraphicEffect::Dodge => Ink::Glow,
        _ => Ink::Plain,
    });
    if image.contains('%') {
        assets.picture(&fill_image_name(image, numbers), *index, ink)
    } else {
        assets.picture(image, *index, ink)
    }
}

impl Costume {
    /// What becomes of it in another form.
    pub fn in_form(&self, form: &Form) -> Self {
        let mut costume = self.clone();
        let named = |list: &[(String, String)]| -> HashMap<Motion, String> {
            list.iter().filter_map(|(motion, file)| Some((motion_named(motion)?, file.clone()))).collect()
        };
        if form.whole {
            let mut layers = Vec::new();
            for (order, mut files) in [(self.body, named(&form.motions)), (self.body + 1, named(&form.lights))] {
                let Some(still) = files.get(&Motion::Waiting).cloned() else { continue };
                for motion in self.bare().into_iter().flat_map(|l| l.files.keys()) {
                    files.entry(*motion).or_insert_with(|| still.clone());
                }
                layers.push(Layer { order, files, numbers: vec![0], ..Layer::default() });
            }
            (costume.layers, costume.shine) = (layers, None);
            costume.added.clear();
            return costume;
        }
        costume.shadows = form.shadows.or(costume.shadows);
        if form.bare_hands {
            costume.layers.retain(|l| !l.weapon);
        }
        for layer in &mut costume.layers {
            for (motion, own) in &form.motions {
                let (Some(motion), Some(own)) = (motion_named(motion), motion_named(own)) else { continue };
                match layer.files.get(&own).cloned() {
                    Some(file) => layer.files.insert(motion, file),
                    None => layer.files.remove(&motion),
                };
            }
        }
        costume
    }

    fn new(mut layers: Vec<Layer>) -> Self {
        layers.sort_by_key(|l| l.order);
        Self { layers, body: BODY_ORDER, ..Self::default() }
    }

    /// Animations of a motion, back to front.
    pub fn parts<'a>(&'a self, assets: &Assets, motion: Motion) -> Vec<Part<'a>> {
        let worn = self.layers.iter().filter_map(|l| {
            let ani = assets.ani(l.files.get(&motion).filter(|f| assets.content.exists(f))?)?;
            Some(Part { order: l.order, ani, numbers: &l.numbers, offset: [0.0; 2], weapon: l.weapon, trail: l.trail })
        });
        let added = self.added.get(&motion).into_iter().flatten().filter_map(|(file, offset, order)| {
            let ani = assets.ani(Some(file).filter(|f| assets.content.exists(f))?)?;
            // A script counts from its own body.
            Some(Part { order: self.body + order, ani, numbers: &[0], offset: *offset, weapon: false, trail: None })
        });
        let mut parts: Vec<Part<'a>> = worn.chain(added).collect();
        parts.sort_by_key(|p| p.order);
        parts
    }

    pub fn body(&self, assets: &Assets, motion: Motion) -> Option<Rc<Ani>> {
        let body = self.bare()?;
        assets.ani(body.files.get(&motion).filter(|f| assets.content.exists(f))?)
    }

    /// The body's own picture numbers.
    pub fn numbers(&self) -> &[u32] {
        self.bare().map_or(&[], |l| &l.numbers)
    }

    fn bare(&self) -> Option<&Layer> {
        self.layers.iter().find(|l| l.order == self.body)
    }

    /// How long back what it did is still to be seen, in ms.
    pub fn trail_ms(&self) -> f64 {
        let shadows = self.shadows.map_or(0.0, |(n, ms)| f64::from(n as f32 * ms) + 100.0);
        self.layers.iter().filter_map(|l| Some(f64::from(l.trail?.ms))).fold(shadows, f64::max)
    }

    /// How far it reaches above its feet while it stands.
    pub fn height(&self, assets: &Assets) -> f32 {
        let top = self.body(assets, Motion::Waiting).and_then(|ani| {
            let picture = frame_picture(assets, &ani, 0, self.numbers(), None)?;
            let f = ani.frames.first()?;
            Some(-(f.pos[1] + picture.offset.y) * f.scale[1])
        });
        top.filter(|h| *h > 0.0).unwrap_or(100.0)
    }

    /// Size of the body's first picture.
    pub fn size(&self, assets: &Assets) -> Vector2 {
        let body = self.body(assets, Motion::Waiting);
        let picture = body.and_then(|ani| frame_picture(assets, &ani, 0, self.numbers(), None));
        picture.map_or(Vector2::new(60.0, 100.0), |p| p.size)
    }
}

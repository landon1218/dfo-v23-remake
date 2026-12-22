//! Pictures, animations and scripts from the original client, loaded when first needed.

use anyhow::{Context, Result};
use dfo_data::{
    Action, Ani, AudioTags, Character, Content, Dungeon, Episode, Equipment, Goods, GoodsList, GraphicEffect, List,
    Monster, Npc, Object, Particle, Prices, Quest, QuestRules, RegionMap, Shop, Skill, Tables, Town, Upgrades, Voices, WorldMap, fill_image_name, normalize_job,
    quest_list,
};
use dfo_formats::{Packs, Script};
use dfo_protocol::Look;
use dfo_sim::{Motion, Scripts, extra_scripts, monster_scripts, motion_files, object_scripts};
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

/// One thing drawn as part of a fighter: its order, animation files and picture numbers.
struct Layer {
    order: i32,
    files: HashMap<Motion, String>,
    numbers: Vec<u32>,
}

/// One animation to draw for a motion.
pub struct Part<'a> {
    pub order: i32,
    pub ani: Rc<Ani>,
    pub numbers: &'a [u32],
    pub offset: [f32; 2],
}

/// What is left of a monster when it falls.
#[derive(Debug, Clone, Copy)]
pub struct Corpse {
    /// See [`Monster::die_effect`].
    pub effect: [i32; 3],
    pub weight: f32,
}

/// How a fighter looks: the body and everything worn, back to front.
#[derive(Default)]
pub struct Costume {
    layers: Vec<Layer>,
    pub weapon_sounds: Vec<String>,
    /// Pictures that a script adds to a motion: file, offset and order.
    added: HashMap<Motion, Vec<(String, [f32; 2], i32)>>,
    /// Shown all the time, whatever it does.
    pub always: Vec<(String, i32)>,
    pub voices: Voices,
    pub corpse: Option<Corpse>,
    pub weight: f32,
    pub face: Option<(String, u32)>,
    /// What kinds of monster it is, as pictures of `category.img`.
    pub kinds: Vec<u32>,
    pub layer: Option<dfo_data::Layer>,
}

/// The bare body's place among the layers. Read off the original's numbers:
/// "back" parts are below 1000 and "front" parts above.
pub const BODY_ORDER: i32 = 1000;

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
    quest_files: List,
    pub quest_rules: QuestRules,
    pub episodes: Vec<Episode>,
    pub regions: Vec<RegionMap>,
    /// Large pictures of people for conversations.
    pub portraits: HashMap<i32, (String, u32)>,
    fighters: List,
    npcs: List,
    objects: List,
    dungeons: List,
    world_maps: List,
    towns: List,
    /// By monster number.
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
    nx_item_cache: RefCell<Option<Vec<i32>>>,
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
        Ok(Self {
            sprites: Packs::sprites(&client)?,
            sounds: Packs::sounds(&client)?,
            tags: AudioTags::load(&client)?,
            characters: content.list("character/character.usa.lst")?,
            monsters: content.list("monster/monster.usa.lst")?,
            goods: GoodsList::load(&content)?,
            shops: shops(&content)?,
            prices: Prices::load(&content)?,
            upgrades: Upgrades::load(&content)?,
            quest_files: quest_list(&content)?,
            quest_rules: QuestRules::load(&content)?,
            episodes: Episode::list(&content)?,
            regions: RegionMap::list(&content),
            portraits: dfo_data::portraits(&content),
            fighters: content.list("aicharacter/aicharacter.usa.lst")?,
            npcs: content.list("npc/npc.usa.lst")?,
            objects: content.list("passiveobject/passiveobject.usa.lst")?,
            dungeons: content.list("dungeon/dungeon.usa.lst")?,
            world_maps: content.list("worldmap/worldmap.usa.lst")?,
            towns: content.list("town/town.usa.lst")?,
            voices: Voices::of_monsters(&content),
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
            nx_item_cache: RefCell::new(None),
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
        self.anis.get(&path.to_owned(), &|| format!("animation {path}"), || Ani::load(&self.content, path))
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

    /// Curated real avatars for a class and optional slot filter (e.g. `"hair avatar"`, or `""` for all slots).
    pub fn nx_avatars(&self, job: i32, slot_filter: &str) -> Vec<i32> {
        let key = (job, slot_filter.to_owned());
        if let Some(cached) = self.nx_avatar_cache.borrow().get(&key) {
            return cached.clone();
        }
        let prefix = match job {
            0 => "equipment/character/swordman/avatar/",
            1 => "equipment/character/fighter/avatar/",
            2 => "equipment/character/gunner/avatar/",
            3 => "equipment/character/mage/avatar/",
            4 => "equipment/character/priest/avatar/",
            5 => "equipment/character/gunner/at_avatar/",
            _ => return Vec::new(),
        };
        let Some(class) = self.class(job) else { return Vec::new() };
        let sub_hint: Option<&str> = match slot_filter {
            "hat avatar" => Some("/cap/"),
            "hair avatar" => Some("/hair/"),
            "face avatar" => Some("/face/"),
            "breast avatar" => Some("/neck/"),
            "coat avatar" => Some("/coat/"),
            "skin avatar" => Some("/skin/"),
            "waist avatar" => Some("/belt/"),
            "pants avatar" => Some("/pants/"),
            "shoes avatar" => Some("/shoes/"),
            _ => None,
        };
        let mut out = Vec::new();
        let mut seen_names: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut per_slot: HashMap<String, usize> = HashMap::new();
        let cap_per_slot: usize = if slot_filter.is_empty() { 8 } else { 36 };
        let total_cap: usize = if slot_filter.is_empty() { 72 } else { 36 };

        // Step stride across matching paths so we sample visually diverse avatar series across the archive.
        let candidates: Vec<(i32, &String)> = self
            .goods
            .equipment
            .iter()
            .filter(|(_, p)| {
                let p = p.as_str();
                p.starts_with(prefix) && sub_hint.is_none_or(|h| p.contains(h))
            })
            .map(|(&id, p)| (id, p))
            .collect();

        // Sample with small stride when huge so player sees varied sets rather than 30 variants of 1 hat.
        let stride = (candidates.len() / 260).max(1);
        for &(id, _) in candidates.iter().step_by(stride).chain(candidates.iter()) {
            if out.len() >= total_cap {
                break;
            }
            if out.contains(&id) {
                continue;
            }
            let Some(goods) = self.item(id) else { continue };
            let Goods::Equipment(e) = &*goods else { continue };
            if !e.slot.contains("avatar") {
                continue;
            }
            if !slot_filter.is_empty() && e.slot != slot_filter {
                continue;
            }
            if e.name.trim().is_empty() || e.icon.is_none() || !goods.suits(&class.job) {
                continue;
            }
            if e.slot != "skin avatar" && e.layers.is_empty() {
                continue;
            }
            let lower_name = e.name.to_lowercase();
            if lower_name.contains("default") || lower_name.contains("basic ") || lower_name.contains("clone") {
                continue;
            }
            let slot_count = per_slot.entry(e.slot.clone()).or_insert(0);
            if *slot_count >= cap_per_slot {
                continue;
            }
            if !seen_names.insert(lower_name) {
                continue;
            }
            *slot_count += 1;
            out.push(id);
        }
        self.nx_avatar_cache.borrow_mut().insert(key, out.clone());
        out
    }

    /// Real usable consumables from `stackable/cash/` for the NX Item Shop.
    pub fn nx_cash_items(&self) -> Vec<i32> {
        if let Some(cached) = self.nx_item_cache.borrow().as_ref() {
            return cached.clone();
        }
        let mut out = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for (&id, path) in &self.goods.stackables {
            if out.len() >= 20 {
                break;
            }
            if !path.starts_with("stackable/cash/") {
                continue;
            }
            let Some(goods) = self.item(id) else { continue };
            let Goods::Stackable(s) = &*goods else { continue };
            if s.name.trim().is_empty() || s.icon.is_none() || s.effects.is_empty() {
                continue;
            }
            if seen.insert(s.name.to_lowercase()) {
                out.push(id);
            }
        }
        *self.nx_item_cache.borrow_mut() = Some(out.clone());
        out
    }

    /// Real creatures & creature artifacts for the NX Creature tab.
    pub fn nx_creatures(&self) -> Vec<i32> {
        if let Some(cached) = self.nx_creature_cache.borrow().as_ref() {
            return cached.clone();
        }
        let mut out = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for (&id, path) in &self.goods.equipment {
            if out.len() >= 30 {
                break;
            }
            if !path.starts_with("equipment/creature/") {
                continue;
            }
            let Some(goods) = self.item(id) else { continue };
            let Goods::Equipment(e) = &*goods else { continue };
            if e.name.trim().is_empty() || e.icon.is_none() {
                continue;
            }
            if !(e.slot.contains("creature") || e.slot.contains("artifact")) {
                continue;
            }
            if seen.insert(e.name.to_lowercase()) {
                out.push(id);
            }
        }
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

    /// Of someone who fights like a player.
    pub fn fighter_name(&self, index: i32) -> String {
        let script = self.fighters.get(&index).and_then(|path| self.script(path));
        script.map(|s| self.content.tag_text(&s, "minimum info")).unwrap_or_default()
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

    pub fn costume(&self, look: &Look) -> Option<Rc<Costume>> {
        let key = format!("{look:?}");
        self.costumes.get(&key, &|| key.clone(), || match look {
            Look::Player { job, worn } => self.dress(*job, worn),
            Look::Monster { index, .. } => {
                let m = Monster::load(&self.content, self.monsters.get(index).context("not in the list")?)?;
                let mut files = motions(motion_files(&m.motions, &m.attack_motions, &m.etc_motions));
                let added = self.scripted(&mut files, monster_scripts(&m));
                let mut layers = vec![Layer { order: BODY_ORDER, files, numbers: Vec::new() }];
                for item in m.equipment.iter().map(|e| format!("equipment/{e}")).filter(|p| self.content.exists(p)) {
                    layers.extend(worn_layers(&Equipment::load(&self.content, &item)?));
                }
                let weight = m.stat("weight", m.level[0]).unwrap_or(60_000.0) as f32;
                Ok(Costume {
                    added,
                    voices: self.voices.get(index).cloned().unwrap_or_default(),
                    corpse: Some(Corpse { effect: m.die_effect, weight }),
                    weight,
                    face: m.face.clone(),
                    kinds: KINDS.iter().filter(|(k, _)| m.categories.iter().any(|c| c == k)).map(|k| k.1).collect(),
                    ..Costume::new(layers)
                })
            }
            Look::Object { index } => {
                let o = Object::load(&self.content, self.objects.get(index).context("not in the list")?)?;
                let etc = o.etc_anis.iter().enumerate();
                let etc = etc.filter_map(|(i, f)| Some((Motion::Etc(i as u8), f.as_deref()?)));
                let mut files = motions(o.ani.as_deref().map(|f| (Motion::Waiting, f)).into_iter().chain(etc));
                let added = self.scripted(&mut files, object_scripts(&o));
                let layers = vec![Layer { order: BODY_ORDER, files, numbers: vec![0] }];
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

    fn dress(&self, job: i32, worn: &[i32]) -> Result<Costume> {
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
        let mut layers = vec![Layer { order: BODY_ORDER, files, numbers: skin }];
        layers.extend(by_slot.values().flat_map(|i| worn_layers(i)));
        let weapon = by_slot.get("weapon").map_or(0, |w| w.sub_type as usize);
        Ok(Costume {
            weapon_sounds: class.weapon_sounds.get(weapon).cloned().unwrap_or_default(),
            voices: own.map(|s| Voices::of_class(&s)).unwrap_or_default(),
            weight: class.initial.get("weight") as f32,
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

fn worn_layers(item: &Equipment) -> Vec<Layer> {
    let layer = |l: &dfo_data::EquipLayer| Layer {
        order: l.order,
        files: motions(motion_files(&l.motions, &l.attack_motions, &l.etc_motions)),
        numbers: item.variation.clone(),
    };
    item.layers.iter().map(layer).collect()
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
    fn new(mut layers: Vec<Layer>) -> Self {
        layers.sort_by_key(|l| l.order);
        Self { layers, ..Self::default() }
    }

    /// Animations of a motion, back to front.
    pub fn parts<'a>(&'a self, assets: &Assets, motion: Motion) -> Vec<Part<'a>> {
        let worn = self.layers.iter().filter_map(|l| {
            let ani = assets.ani(l.files.get(&motion).filter(|f| assets.content.exists(f))?)?;
            Some(Part { order: l.order, ani, numbers: &l.numbers, offset: [0.0; 2] })
        });
        let added = self.added.get(&motion).into_iter().flatten().filter_map(|(file, offset, order)| {
            let ani = assets.ani(Some(file).filter(|f| assets.content.exists(f))?)?;
            // A script counts from its own body.
            Some(Part { order: BODY_ORDER + order, ani, numbers: &[0], offset: *offset })
        });
        let mut parts: Vec<Part<'a>> = worn.chain(added).collect();
        parts.sort_by_key(|p| p.order);
        parts
    }

    pub fn body(&self, assets: &Assets, motion: Motion) -> Option<Rc<Ani>> {
        let body = self.layers.iter().find(|l| l.order == BODY_ORDER)?;
        assets.ani(body.files.get(&motion).filter(|f| assets.content.exists(f))?)
    }

    /// The body's own picture numbers.
    pub fn numbers(&self) -> &[u32] {
        self.layers.iter().find(|l| l.order == BODY_ORDER).map_or(&[], |l| &l.numbers)
    }

    /// How far it reaches above its feet while it stands.
    pub fn height(&self, assets: &Assets) -> f32 {
        let top = self.body(assets, Motion::Waiting).and_then(|ani| {
            let picture = frame_picture(assets, &ani, 0, self.numbers(), None)?;
            let f = ani.frames.first()?;
            Some(-(f.pos[1] + picture.offset.y * f.scale[1]))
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

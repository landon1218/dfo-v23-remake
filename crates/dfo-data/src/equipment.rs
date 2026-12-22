use crate::{
    Content, Element, Stats,
    character::motion_name,
    normalize_path,
    powers::{Powers, Sets, plain_numbers},
    resolve, tag_name,
};
use anyhow::Result;
use dfo_formats::{Script, Token};
use std::collections::BTreeMap;

/// One drawn layer of a worn item. Layers with a higher order are in front.
#[derive(Debug, Clone, Default)]
pub struct EquipLayer {
    pub order: i32,
    /// The class it is drawn for, from the `[animation job]` before it. Guns have layers for both gunners.
    pub job: Option<String>,
    pub motions: BTreeMap<String, String>,
    pub attack_motions: Vec<Option<String>>,
    pub etc_motions: Vec<Option<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct Equipment {
    pub name: String,
    pub grade: u32,
    pub rarity: u32,
    /// `weapon`, `coat`, `hair avatar`…
    pub slot: String,
    pub sub_type: u32,
    pub jobs: Vec<String>,
    pub min_level: u32,
    /// A skill that must be learned before it can be worn, such as Boxing Glove use for boxing gloves.
    pub required_skill: Option<u16>,
    pub weight: f64,
    pub durability: u32,
    pub price: i64,
    pub value: i64,
    pub repair_price: i64,
    /// What shops want for it besides gold.
    pub needs: Vec<(i32, u32)>,
    pub medals: u32,
    /// `free`, `trade`, `trade delete` or `sealing`.
    pub attach: String,
    pub explain: String,
    pub flavor: String,
    /// Relative chance to appear as loot; 0 never drops.
    pub creation_rate: u32,
    pub icon: Option<(String, u32)>,
    pub field_image: Option<(String, u32)>,
    pub stats: Stats,
    /// `equipment physical attack` and friends as a lowest to highest range.
    pub ranges: BTreeMap<String, (f64, f64)>,
    /// Fills the `%02d` or `%04d` parts of the layers' image names.
    pub variation: Vec<u32>,
    pub layers: Vec<EquipLayer>,
    /// Of creatures: which one it is, and what comes out of an egg or of growing up.
    pub species: Option<i32>,
    pub becomes: Option<i32>,
    pub move_wav: Option<String>,
    /// What the class's own code makes of them, such as how a gun shoots.
    pub int_data: Vec<i64>,
    pub string_data: Vec<String>,
    /// What it does beyond its numbers.
    pub powers: Powers,
    /// Number of the set its piece belongs to, or 0, and what so many pieces of it do.
    pub part_set: i32,
    /// Of weapons: their blows have it unless the attack has one of its own.
    pub element: Element,
    pub pieces: Vec<(u32, Powers)>,
    /// Older sets: all its items and what they do together. Only one item of a set says so.
    pub set: Option<(Vec<i32>, Powers)>,
    /// Item that knows about the set this one belongs to.
    pub set_of: Option<i32>,
    pub set_name: String,
    /// What the set does, in words.
    pub set_explain: String,
}

pub(crate) fn image(s: &Script, tag: &str) -> Option<(String, u32)> {
    let v = s.get(tag)?;
    let file = v.first()?.as_str().filter(|f| !f.trim().is_empty())?;
    Some((normalize_path(file), v.get(1).and_then(Token::as_i64).unwrap_or(0).max(0) as u32))
}

impl Equipment {
    /// What a class shows of it.
    pub fn layers_for(&self, job: &str) -> impl Iterator<Item = &EquipLayer> {
        let job = crate::normalize_job(job);
        self.layers.iter().filter(move |l| l.job.as_ref().is_none_or(|j| *j == job))
    }

    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let text = content.text(file)?;
        let s = Script::parse(&text);
        let int = |tag: &str| s.i64(tag).unwrap_or(0);
        let price = int("price");
        let value = s.i64("value").unwrap_or(price);
        let (stats, ranges) = plain_numbers(&s);
        let sets = Sets::read(&s);
        let texts = |tags: &[&str]| {
            let found = tags.iter().map(|tag| content.tag_text(&s, tag)).filter(|t| !t.is_empty());
            found.collect::<Vec<_>>().join("\n")
        };
        Ok(Self {
            name: content.tag_text(&s, "name"),
            grade: int("grade").max(0) as u32,
            rarity: int("rarity").max(0) as u32,
            slot: tag_name(&s, "equipment type").unwrap_or_default(),
            sub_type: int("sub type").max(0) as u32,
            jobs: s.block("usable job").unwrap_or_default().iter().filter_map(crate::name).collect(),
            min_level: int("minimum level").max(0) as u32,
            required_skill: u16::try_from(int("required skill")).ok().filter(|&n| n > 0),
            weight: s.f64("weight").unwrap_or(0.0),
            durability: int("durability").max(0) as u32,
            price,
            value,
            repair_price: s.i64("repair price").unwrap_or(value),
            needs: crate::stackable::counted(s.get("need material").unwrap_or_default()),
            medals: int("medal").max(0) as u32,
            attach: tag_name(&s, "attach type").unwrap_or_default(),
            explain: texts(&["explain", "basic explain", "detail explain"]),
            flavor: content.tag_text(&s, "flavor text"),
            creation_rate: int("creation rate").max(0) as u32,
            icon: image(&s, "icon"),
            field_image: image(&s, "field image"),
            stats,
            ranges,
            variation: s.numbers("variation").unwrap_or_default().iter().map(|&v| v as u32).collect(),
            layers: layers(content, file, &s),
            move_wav: s.str("move wav").map(str::to_owned),
            int_data: s.get("int data").unwrap_or_default().iter().filter_map(Token::as_i64).collect(),
            powers: Powers::read(&s),
            part_set: int("part set index") as i32,
            element: Element::of(&s),
            pieces: sets.pieces,
            set: sets.set,
            species: s.i64("creature species").map(|n| n as i32),
            becomes: s.i64("output index").map(|n| n as i32),
            set_of: s.i64("set item master").map(|n| n as i32),
            set_name: content.tag_text(&s, "set name"),
            set_explain: texts(&["fullset explain", "fullset basic explain", "fullset detail explain"]),
            string_data: s.get("string data").unwrap_or_default().iter().filter_map(Token::as_str).map(str::to_owned).collect(),
        })
    }
}

/// Layers come either written out after `[layer]`, or as `[layer variation]`
/// naming a folder that an included template fills in for `%s`.
fn layers(content: &Content, file: &str, s: &Script) -> Vec<EquipLayer> {
    let is_layer = |t: &Token| matches!(t, Token::Tag(n) if n == "layer" || n == "layer variation");
    let starts: Vec<usize> = (0..s.tokens.len()).filter(|&i| is_layer(&s.tokens[i])).collect();
    let job_at = |at: usize| {
        let i = s.tokens[..at].iter().rposition(|t| matches!(t, Token::Tag(n) if n == "animation job"))?;
        Some(crate::normalize_job(&crate::name(s.tokens.get(i + 1)?)?))
    };
    let mut out = Vec::new();
    for (n, &start) in starts.iter().enumerate() {
        let body = &s.tokens[start + 1..starts.get(n + 1).copied().unwrap_or(s.tokens.len())];
        let Some(order) = body.first().and_then(Token::as_i64) else { continue };
        let folder = body.get(1).and_then(Token::as_str);
        let include = body.windows(2).find_map(|w| match w {
            [Token::Word(word), Token::Str(path)] if word == "<include>" => content.script(path).ok(),
            _ => None,
        });
        let template = include.map_or_else(|| body.to_vec(), |s| s.tokens);
        out.push(EquipLayer { job: job_at(start), ..layer(file, order as i32, folder, template) });
    }
    out
}

fn layer(file: &str, order: i32, folder: Option<&str>, tokens: Vec<Token>) -> EquipLayer {
    let s = Script { tokens };
    let place = |p: &str| {
        let p = folder.map_or_else(|| p.to_owned(), |f| p.replace("%s", f));
        (!p.trim().is_empty()).then(|| resolve(file, &p))
    };
    let many = |tag: &str| -> Vec<Option<String>> {
        s.block(tag).unwrap_or_default().iter().filter_map(Token::as_str).map(place).collect()
    };
    let mut motions = BTreeMap::new();
    for pair in s.tokens.windows(2) {
        if let [Token::Tag(tag), Token::Str(path)] = pair {
            motions.extend(motion_name(tag).and_then(|name| Some((name, place(path)?))));
        }
    }
    EquipLayer { order, job: None, motions, attack_motions: many("attack motion"), etc_motions: many("etc motion") }
}

/// Fill `%02d`-style holes in an image name, in order. Numbers come in pairs of two digits
/// each, so a hole of four takes both: skin `0 2` is the picture `sm_body0002.img`.
pub fn fill_image_name(pattern: &str, numbers: &[u32]) -> String {
    let (mut out, mut rest, mut numbers) = (String::new(), pattern, numbers.iter());
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        let body = &rest[at + 1..];
        let Some(end) = body.find('d').filter(|&e| body[..e].bytes().all(|b| b.is_ascii_digit())) else {
            out.push('%');
            rest = body;
            continue;
        };
        let width = body[..end].parse().unwrap_or(0);
        let mut number = numbers.next().copied().unwrap_or(0);
        if width == 4 {
            number = numbers.next().map_or(number, |second| number * 100 + second);
        }
        out.push_str(&format!("{number:0width$}"));
        rest = &body[end + 1..];
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_image_names() {
        assert_eq!(fill_image_name("sswd%02d%02dc.img", &[3, 12]), "sswd0312c.img");
        assert_eq!(fill_image_name("sm_body%04d.img", &[]), "sm_body0000.img");
        assert_eq!(fill_image_name("sm_body%04d.img", &[0, 2]), "sm_body0002.img");
        assert_eq!(fill_image_name("sm_body%04d.img", &[0, 13]), "sm_body0013.img");
        assert_eq!(fill_image_name("plain.img", &[1]), "plain.img");
        assert_eq!(fill_image_name("100%.img", &[1]), "100%.img");
    }
}

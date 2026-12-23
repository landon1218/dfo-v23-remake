//! Anything a player can carry, found by its number.

use crate::{Content, Equipment, List, Stackable, normalize_job};
use anyhow::{Context, Result};
use std::sync::Arc;

/// Which part of the bag something belongs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Equipment,
    Use,
    Material,
    Quest,
    Avatar,
    Creature,
}

#[derive(Debug, Clone)]
pub enum Goods {
    Equipment(Arc<Equipment>),
    Stackable(Arc<Stackable>),
}

macro_rules! either {
    ($($(#[$doc:meta])* $name:ident: $type:ty = $of:ident => $value:expr;)*) => {
        $($(#[$doc])* pub fn $name(&self) -> $type {
            match self {
                Self::Equipment($of) => $value,
                Self::Stackable($of) => $value,
            }
        })*
    };
}

impl Goods {
    either! {
        name: &str = i => &i.name;
        grade: u32 = i => i.grade;
        rarity: u32 = i => i.rarity;
        jobs: &[String] = i => &i.jobs;
        min_level: u32 = i => i.min_level;
        price: i64 = i => i.price;
        value: i64 = i => i.value;
        /// In grams.
        weight: f64 = i => i.weight;
        needs: &[(i32, u32)] = i => &i.needs;
        medals: u32 = i => i.medals;
        attach: &str = i => &i.attach;
        explain: &str = i => &i.explain;
        flavor: &str = i => &i.flavor;
        icon: Option<&(String, u32)> = i => i.icon.as_ref();
        field_image: Option<&(String, u32)> = i => i.field_image.as_ref();
        move_wav: Option<&str> = i => i.move_wav.as_deref();
    }

    /// How many lie in one place.
    pub fn stack_limit(&self) -> u32 {
        match self {
            Self::Equipment(_) => 1,
            Self::Stackable(i) => i.stack_limit,
        }
    }

    pub fn tab(&self) -> Tab {
        match self {
            Self::Equipment(e) if e.slot.contains("avatar") => Tab::Avatar,
            Self::Equipment(e) if e.slot.contains("creature") || e.slot.contains("artifact") => Tab::Creature,
            Self::Equipment(_) => Tab::Equipment,
            Self::Stackable(i) => match i.kind.as_str() {
                "material" => Tab::Material,
                "quest" | "quest receive" => Tab::Quest,
                _ => Tab::Use,
            },
        }
    }

    /// Whether a class, by its name in scripts, may use it.
    pub fn suits(&self, class: &str) -> bool {
        let class = normalize_job(class);
        self.jobs().is_empty() || self.jobs().iter().any(|j| j == "all" || normalize_job(j) == class)
    }
}

/// Where the files of all items are.
#[derive(Debug, Clone)]
pub struct GoodsList {
    pub equipment: List,
    pub stackables: List,
}

impl GoodsList {
    pub fn load(content: &Content) -> Result<Self> {
        let equipment = content.list("equipment/equipment.usa.lst")?;
        Ok(Self { equipment, stackables: content.list("stackable/stackable.usa.lst")? })
    }

    /// The list of all countries. Some of what the computer's fighters wear is missing in the one of the game's own.
    pub fn everywhere(content: &Content) -> Result<Self> {
        let equipment = content.list("equipment/equipment.lst")?;
        Ok(Self { equipment, stackables: content.list("stackable/stackable.lst")? })
    }

    pub fn read(&self, content: &Content, index: i32) -> Result<Goods> {
        if let Some(path) = self.equipment.get(&index) {
            return Ok(Goods::Equipment(Arc::new(Equipment::load(content, path)?)));
        }
        let path = self.stackables.get(&index).with_context(|| format!("There is no item {index}."))?;
        Ok(Goods::Stackable(Arc::new(Stackable::load(content, index, path)?)))
    }
}

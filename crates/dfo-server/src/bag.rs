//! What a character carries, and where it lies.

use anyhow::{Context, Result, bail, ensure};
use dfo_data::{Content, Equipment, Goods, GoodsList, Tab};
use dfo_protocol::{Item, QUICK, STORAGE, places};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
    sync::{Arc, Mutex},
};

/// Every item there is, read when it is first needed.
pub struct Store {
    content: Arc<Content>,
    pub list: GoodsList,
    read: Mutex<HashMap<i32, Goods>>,
}

impl Store {
    pub fn new(content: Arc<Content>) -> Result<Self> {
        Ok(Self { list: GoodsList::load(&content)?, content, read: Mutex::default() })
    }

    pub fn get(&self, index: i32) -> Result<Goods> {
        let mut read = self.read.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(goods) = read.get(&index) {
            return Ok(goods.clone());
        }
        let goods = self.list.read(&self.content, index)?;
        read.insert(index, goods.clone());
        Ok(goods)
    }

    pub fn equipment(&self, index: i32) -> Result<Arc<Equipment>> {
        match self.get(index)? {
            Goods::Equipment(e) => Ok(e),
            Goods::Stackable(s) => bail!("{} cannot be worn.", s.name),
        }
    }

    pub fn name(&self, index: i32) -> String {
        self.get(index).map_or_else(|_| format!("item {index}"), |g| g.name().to_owned())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "Written", into = "Written")]
pub struct Bag {
    pub items: BTreeMap<u16, Item>,
    /// What there was no room for. It comes in as soon as there is.
    pub waiting: Vec<Item>,
}

/// How a bag is stored, now and by the first versions.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Written {
    Places { items: Vec<(u16, Item)>, waiting: Vec<Item> },
    List(Vec<(i32, u32)>),
}

impl From<Written> for Bag {
    fn from(written: Written) -> Self {
        match written {
            Written::Places { items, waiting } => Self { items: items.into_iter().collect(), waiting },
            Written::List(list) => {
                Self { items: BTreeMap::new(), waiting: list.into_iter().map(|(i, n)| Item::new(i, n)).collect() }
            }
        }
    }
}

impl From<Bag> for Written {
    fn from(bag: Bag) -> Self {
        Self::Places { items: bag.items.into_iter().collect(), waiting: bag.waiting }
    }
}

const TABS: [Tab; 6] = [Tab::Equipment, Tab::Use, Tab::Material, Tab::Quest, Tab::Avatar, Tab::Creature];

fn tab_at(place: u16) -> Option<Range<u16>> {
    TABS.into_iter().map(places).find(|r| r.contains(&place))
}

fn may_lie(goods: &Goods, place: u16) -> bool {
    let tab = goods.tab();
    places(tab).contains(&place)
        || (QUICK.contains(&place) && tab == Tab::Use)
        || (STORAGE.contains(&place) && tab != Tab::Quest)
}

impl Bag {
    /// How many of this would still fit.
    pub fn room(&self, store: &Store, index: i32) -> Result<u32> {
        let goods = store.get(index)?;
        let (limit, tab) = (goods.stack_limit(), places(goods.tab()));
        let free = tab.clone().filter(|p| !self.items.contains_key(p)).count() as u32;
        let stacked = self.carried().filter(|(_, i)| i.index == index).map(|(_, i)| limit.saturating_sub(i.count));
        Ok(free.saturating_mul(limit).saturating_add(stacked.sum()))
    }

    /// Everything but what lies in storage.
    pub fn carried(&self) -> impl Iterator<Item = (u16, &Item)> {
        self.items.iter().filter(|(p, _)| !STORAGE.contains(p)).map(|(p, i)| (*p, i))
    }

    /// Put it away: first onto stacks of the same, then into empty places. What does not fit waits.
    pub fn add(&mut self, store: &Store, mut item: Item) -> Result<()> {
        let goods = store.get(item.index)?;
        let limit = goods.stack_limit();
        if limit > 1 {
            let kind = item;
            let same = self.items.iter_mut().filter(|(p, i)| i.stacks_with(&kind) && !STORAGE.contains(p));
            for (_, stack) in same {
                let more = limit.saturating_sub(stack.count).min(item.count);
                stack.count += more;
                item.count -= more;
            }
        }
        for place in places(goods.tab()) {
            if item.count == 0 {
                return Ok(());
            }
            if let std::collections::btree_map::Entry::Vacant(free) = self.items.entry(place) {
                let count = item.count.min(limit);
                free.insert(Item { count, ..item });
                item.count -= count;
            }
        }
        if item.count > 0 {
            self.waiting.push(item);
        }
        Ok(())
    }

    /// Let in what waits, as far as there is room. Things that no longer exist are kept but stay out.
    pub fn settle(&mut self, store: &Store) {
        for item in std::mem::take(&mut self.waiting) {
            if self.add(store, item).is_err() {
                self.waiting.push(item);
            }
        }
    }

    pub fn take(&mut self, place: u16, count: u32) -> Result<Item> {
        let there = self.items.get_mut(&place).context("There is nothing there.")?;
        ensure!(count > 0 && count <= there.count, "There are not that many.");
        let taken = Item { count, ..*there };
        there.count -= count;
        if there.count == 0 {
            self.items.remove(&place);
        }
        Ok(taken)
    }

    pub fn count(&self, index: i32) -> u32 {
        self.carried().filter(|(_, i)| i.index == index).map(|(_, i)| i.count).sum()
    }

    /// Use up this many, or none if there are not enough.
    pub fn spend(&mut self, index: i32, mut count: u32) -> bool {
        if self.count(index) < count {
            return false;
        }
        for (place, item) in &mut self.items {
            if item.index == index && !STORAGE.contains(place) {
                let part = item.count.min(count);
                item.count -= part;
                count -= part;
            }
        }
        self.items.retain(|_, i| i.count > 0);
        true
    }

    /// Move some of a stack, join stacks, or swap two things.
    pub fn shift(&mut self, store: &Store, from: u16, to: u16, count: u32) -> Result<()> {
        ensure!(from != to, "It is there already.");
        let moved = *self.items.get(&from).context("There is nothing there.")?;
        ensure!(count > 0 && count <= moved.count, "There are not that many.");
        let goods = store.get(moved.index)?;
        ensure!(may_lie(&goods, to), "It cannot lie there.");
        match self.items.get(&to).copied() {
            None => {
                self.take(from, count)?;
                self.items.insert(to, Item { count, ..moved });
            }
            Some(there) if there.stacks_with(&moved) && goods.stack_limit() > 1 => {
                let count = count.min(goods.stack_limit().saturating_sub(there.count));
                ensure!(count > 0, "That stack is full.");
                self.take(from, count)?;
                self.items.insert(to, Item { count: there.count + count, ..there });
            }
            Some(there) => {
                ensure!(count == moved.count, "Something else lies there.");
                ensure!(may_lie(&store.get(there.index)?, from), "What lies there cannot come here.");
                self.items.insert(to, moved);
                self.items.insert(from, there);
            }
        }
        Ok(())
    }

    /// What lies in the safe, in grams.
    pub fn stored_weight(&self, store: &Store) -> f64 {
        let stored = self.items.range(STORAGE).map(|(_, i)| i);
        stored.filter_map(|i| Some(store.get(i.index).ok()?.weight() * f64::from(i.count))).sum()
    }

    /// Bring all that lies at `place` into the safe, which has `size` places, or out of it.
    pub fn stow(&mut self, store: &Store, place: u16, size: u16) -> Result<()> {
        let item = *self.items.get(&place).context("There is nothing there.")?;
        let goods = store.get(item.index)?;
        if STORAGE.contains(&place) {
            ensure!(self.room(store, item.index)? >= item.count, "Your bag is full.");
            self.items.remove(&place);
            return self.add(store, item);
        }
        ensure!(goods.tab() != Tab::Quest, "Quest items cannot be stored in safes.");
        let (limit, shelf) = (goods.stack_limit(), STORAGE.start..STORAGE.start + size);
        let room = |p: u16| match self.items.get(&p) {
            None => limit,
            Some(there) if there.stacks_with(&item) => limit.saturating_sub(there.count),
            Some(_) => 0,
        };
        ensure!(shelf.clone().map(room).sum::<u32>() >= item.count, "Your safe is full.");
        self.items.remove(&place);
        // Onto stacks of the same first.
        let (stacks, free): (Vec<u16>, Vec<u16>) = shelf.partition(|p| self.items.contains_key(p));
        let mut left = item.count;
        for p in stacks.into_iter().chain(free) {
            let there = self.items.entry(p).or_insert(Item { count: 0, ..item });
            if there.stacks_with(&item) {
                let more = limit.saturating_sub(there.count).min(left);
                there.count += more;
                left -= more;
            }
        }
        self.items.retain(|_, i| i.count > 0);
        Ok(())
    }

    /// Join stacks and close gaps in one tab, best things first.
    pub fn sort(&mut self, store: &Store, first: u16) -> Result<()> {
        let tab = tab_at(first).or(STORAGE.contains(&first).then_some(STORAGE)).context("There is no such tab.")?;
        let mut all: Vec<Item> = tab.clone().filter_map(|p| self.items.remove(&p)).collect();
        let key = |i: &Item| {
            let goods = store.get(i.index).ok();
            let level = goods.as_ref().map_or(0, |g| g.min_level().max(g.grade()));
            let rarity = goods.as_ref().map_or(0, Goods::rarity);
            (std::cmp::Reverse((rarity, level)), i.index, i.until, std::cmp::Reverse(i.count))
        };
        all.sort_by_key(key);
        let mut sorted: Vec<Item> = Vec::new();
        for mut item in all {
            let limit = store.get(item.index).map_or(1, |g| g.stack_limit());
            if let Some(last) = sorted.last_mut().filter(|l| l.stacks_with(&item) && limit > 1) {
                let more = limit.saturating_sub(last.count).min(item.count);
                last.count += more;
                item.count -= more;
            }
            if item.count > 0 {
                sorted.push(item);
            }
        }
        self.items.extend(tab.zip(sorted));
        Ok(())
    }

    /// In grams.
    pub fn weight(&self, store: &Store) -> f64 {
        self.carried().filter_map(|(_, i)| Some(store.get(i.index).ok()?.weight() * f64::from(i.count))).sum()
    }
}

/// What is worn was once only the item's number.
pub fn read_worn<'de, D: serde::Deserializer<'de>>(from: D) -> Result<BTreeMap<String, Item>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Written {
        Number(i32),
        Item(Item),
    }
    let worn = BTreeMap::<String, Written>::deserialize(from)?;
    let item = |w| match w {
        Written::Number(index) => Item::new(index, 1),
        Written::Item(item) => item,
    };
    Ok(worn.into_iter().map(|(slot, w)| (slot, item(w))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::PathBuf, sync::LazyLock};

    static STORE: LazyLock<Store> = LazyLock::new(|| {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let client = std::env::var_os("DFO_CLIENT")
            .map_or_else(|| root.join("client/game"), PathBuf::from);
        Store::new(Arc::new(Content::open(client, vec![root.join("content")]).unwrap())).unwrap()
    });
    /// A potion, a cube fragment and a sword.
    const POTION: i32 = 1001;
    const CUBE: i32 = 3171;
    const SWORD: i32 = 27900;

    fn bag(items: &[(u16, i32, u32)]) -> Bag {
        Bag { items: items.iter().map(|&(p, i, n)| (p, Item::new(i, n))).collect(), waiting: Vec::new() }
    }

    fn lies(bag: &Bag) -> Vec<(u16, i32, u32)> {
        bag.items.iter().map(|(p, i)| (*p, i.index, i.count)).collect()
    }

    #[test]
    fn things_go_where_they_belong() {
        let mut b = bag(&[(3, POTION, 999)]);
        b.add(&STORE, Item::new(POTION, 5)).unwrap();
        b.add(&STORE, Item::new(CUBE, 2)).unwrap();
        b.add(&STORE, Item::new(SWORD, 1)).unwrap();
        assert_eq!(lies(&b), [(3, POTION, 1000), (9, SWORD, 1), (41, POTION, 4), (73, CUBE, 2)]);
        assert_eq!(b.count(POTION), 1004);
        assert!(!b.spend(POTION, 1005) && b.spend(POTION, 1002));
        assert_eq!(b.count(POTION), 2);
        assert!(b.weight(&STORE) > 0.0);
    }

    #[test]
    fn what_does_not_fit_waits() {
        let mut b = Bag::default();
        (0..34).for_each(|_| b.add(&STORE, Item::new(SWORD, 1)).unwrap());
        assert_eq!((b.items.len(), b.waiting.len(), b.room(&STORE, SWORD).unwrap()), (32, 2, 0));
        b.take(20, 1).unwrap();
        b.settle(&STORE);
        assert_eq!((b.items.len(), b.waiting.len()), (32, 1));
    }

    #[test]
    fn moving_splits_joins_and_swaps() {
        let mut b = bag(&[(9, SWORD, 1), (41, POTION, 10), (42, 1002, 3), (73, CUBE, 5)]);
        b.shift(&STORE, 41, 3, 4).unwrap();
        b.shift(&STORE, 3, 42, 2).expect_err("half a swap");
        b.shift(&STORE, 42, 41, 3).unwrap();
        b.shift(&STORE, 3, 42, 1).unwrap();
        assert_eq!(lies(&b), [(3, POTION, 3), (9, SWORD, 1), (41, 1002, 3), (42, POTION, 7), (73, CUBE, 5)]);
        for (from, to) in [(9, 41), (9, 3), (73, 41), (41, 9), (50, 51), (9, 9)] {
            assert!(b.shift(&STORE, from, to, 1).is_err(), "{from} to {to}");
        }
        b.shift(&STORE, 9, STORAGE.start, 1).unwrap();
        assert_eq!(b.carried().count(), 4);
    }

    #[test]
    fn the_safe_takes_and_gives_back() {
        let first = STORAGE.start;
        let mut b = bag(&[(9, SWORD, 1), (41, POTION, 600), (73, CUBE, 5), (first, POTION, 700), (first + 1, SWORD, 1)]);
        b.stow(&STORE, 41, 3).unwrap();
        assert_eq!(lies(&b)[2..], [(first, POTION, 1000), (first + 1, SWORD, 1), (first + 2, POTION, 300)]);
        assert!(b.stow(&STORE, 9, 3).is_err(), "there are only three places");
        b.stow(&STORE, 73, 8).unwrap();
        assert!(b.stored_weight(&STORE) > 0.0 && b.count(CUBE) == 0);
        b.stow(&STORE, first, 8).unwrap();
        b.stow(&STORE, first + 2, 8).unwrap();
        assert_eq!(b.count(POTION), 1300);
        assert_eq!(b.items.range(STORAGE).count(), 2);
    }

    #[test]
    fn sorting_joins_stacks() {
        let mut b = bag(&[(45, POTION, 600), (50, 1002, 3), (60, POTION, 700), (9, SWORD, 1)]);
        b.sort(&STORE, 41).unwrap();
        let sorted = lies(&b);
        assert_eq!(sorted.len(), 4, "{sorted:?}");
        assert_eq!(sorted[0], (9, SWORD, 1));
        assert_eq!(sorted.iter().map(|s| s.0).collect::<Vec<_>>(), [9, 41, 42, 43]);
        assert!(b.sort(&STORE, 137).is_err());
    }

    #[test]
    fn old_saves_still_load() {
        let old: Bag = serde_json::from_str("[[27900,1],[1001,3]]").unwrap();
        assert_eq!(old.waiting, [Item::new(SWORD, 1), Item::new(POTION, 3)]);
        let mut new = old;
        new.settle(&STORE);
        new.waiting.push(Item { wear: 3, ..Item::new(SWORD, 1) });
        let text = serde_json::to_string(&new).unwrap();
        assert_eq!(serde_json::from_str::<Bag>(&text).unwrap(), new, "{text}");
    }
}

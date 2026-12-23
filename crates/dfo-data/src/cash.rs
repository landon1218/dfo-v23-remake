//! What the cash shop sells besides clothing (`etc/newcashshop.etc`).

use crate::{Content, Goods, GoodsList, Service};
use anyhow::Result;
use dfo_formats::Token;

/// So many of a thing for one price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sale {
    pub item: i32,
    pub count: u32,
    pub price: u32,
}

/// Ours: the original counted in real money, and one earns far less here.
const RATE: u64 = 20;
/// The shop still lists the cube by a number this version no longer has an item for.
const OLD_CUBE: i32 = 21;
const CUBE: i32 = 216;

#[derive(Debug, Clone, Default)]
pub struct CashShop {
    pub sales: Vec<Sale>,
}

impl CashShop {
    pub fn load(content: &Content, goods: &GoodsList) -> Result<Self> {
        let s = content.script("etc/newcashshop.etc")?;
        let mut sales: Vec<Sale> = Vec::new();
        // An order number, the item and how many, then gold, medals and cash. Packages come one by one.
        for (tab, wide, single) in [("item", 9, false), ("premium", 9, false), ("package", 10, true)] {
            for row in s.get(tab).unwrap_or_default().chunks_exact(wide) {
                let number = |i: usize| row.get(i).and_then(Token::as_i64).unwrap_or(0).max(0);
                let (item, count, cash) =
                    if single { (number(1), 1, number(4)) } else { (number(1), number(2), number(5)) };
                let item = match item as i32 {
                    OLD_CUBE if !goods.stackables.contains_key(&OLD_CUBE) => CUBE,
                    other => other,
                };
                // Less than this stands for things that were only ever given away.
                if cash < 100 || !goods.stackables.contains_key(&item) {
                    continue;
                }
                // In steps of five.
                let price = ((cash as u64).div_ceil(RATE).div_ceil(5) * 5) as u32;
                let sale = Sale { item, count: count.max(1) as u32, price };
                if !sales.iter().any(|s| (s.item, s.count) == (sale.item, sale.count)) && sold_here(content, goods, item) {
                    sales.push(sale);
                }
            }
        }
        Ok(Self { sales })
    }

    pub fn price(&self, item: i32, count: u32) -> Option<u32> {
        self.sales.iter().find(|s| (s.item, s.count) == (item, count)).map(|s| s.price)
    }
}

/// Only what does something, and no money for money.
fn sold_here(content: &Content, goods: &GoodsList, item: i32) -> bool {
    match goods.read(content, item) {
        Ok(Goods::Stackable(s)) => match &s.service {
            Some(Service::Money(_)) => false,
            Some(_) => true,
            None => !s.effects.is_empty(),
        },
        _ => false,
    }
}

// Warlord's Leather Armor Mastery, the Battle Mage's. Fixed: 1 attack speed, 2 critical in 0.1%, 3-4 strength: at once
// and for every ten grades, 5-6 intelligence likewise, 7 faster mana recovery in percent.
fn passive(me) {
    let part = me.armor_share("leather");
    let grown = me.armor_grade("leather");
    me.gift(#{
        attack_speed: me.fixed(1) * part, physical_critical_hit: me.fixed(2) / 10 * part,
        strength: me.fixed(3) * part + me.fixed(4) * grown, intelligence: me.fixed(5) * part + me.fixed(6) * grown,
        mp_regen_speed: this.share(me.fixed(7) * part),
    });
}

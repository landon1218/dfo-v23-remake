// Mighty Light Armor Mastery, the Striker's.
fn passive(me) {
    let part = me.armor_share("light");
    let grown = me.armor_grade("light");
    me.gift(#{
        strength: me.fixed(0) * part + me.fixed(1) * grown,
        hit_recovery: me.fixed(2) * part,
        physical_critical_hit: me.fixed(3) / 10 * part,
    });
}

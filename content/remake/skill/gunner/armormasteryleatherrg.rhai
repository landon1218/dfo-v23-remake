// Marksman's Leather Armor Mastery (Ranger): attack speed, physical critical hit rate, and strength.
// Fixed: 0 atk speed, 1 phys crit (0.1%), 2 str base, 3 str/10g.
fn passive(me) {
    let part = me.armor_share("leather");
    let grown = me.armor_grade("leather");
    me.gift(#{
        attack_speed: me.fixed(0) * part,
        physical_critical_hit: me.fixed(1) * 0.1 * part,
        strength: me.fixed(2) * part + me.fixed(3) * grown,
    });
}

// Quester's Leather Armor Mastery (Witch): replaces common leather mastery, granting attack speed, int, MP regen, magic crit.
// Fixed: 0 atk speed, 1 phys crit, 2 str base, 3 str/10g, 4 int base, 5 int/10g, 6 mp regen %, 7 mag crit (0.1%).
fn passive(me) {
    let part = me.armor_share("leather");
    let grown = me.armor_grade("leather");
    me.gift(#{
        attack_speed: me.fixed(0) * part,
        intelligence: me.fixed(4) * part + me.fixed(5) * grown,
        mp_regen_speed: this.share(me.fixed(6) * part),
        magical_critical_hit: me.fixed(7) * 0.1 * part,
    });
}

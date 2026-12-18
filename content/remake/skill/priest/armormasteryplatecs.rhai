// Divine Plate Armor Mastery: Crusader's own plate mastery (replaces the common one).
// Fixed: 0 phys def/10 grades, 1 vit/10 grades, 2 mp regen %, 3 cast speed, 4 attack speed, 5 hp max base, 6 hp max/10 grades.
fn passive(me) {
    let part = me.armor_share("plate");
    let grown = me.armor_grade("plate");
    me.gift(#{
        equipment_physical_defense: me.fixed(0) * grown,
        vitality: me.fixed(1) * grown,
        mp_regen_speed: this.share(me.fixed(2) * part),
        cast_speed: me.fixed(3) * part,
        attack_speed: me.fixed(4) * part,
        hp_max: me.fixed(5) * part + me.fixed(6) * grown,
    });
}

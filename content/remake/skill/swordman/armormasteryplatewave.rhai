// Wave Plate Armor Mastery: none of plate's drawbacks, and cleverer in it.
fn passive(me) {
    let part = me.armor_share("plate");
    let grown = me.armor_grade("plate");
    me.gift(#{
        equipment_physical_defense: me.fixed(0) * grown,
        vitality: me.fixed(1) * grown,
        mp_regen_speed: this.share(me.fixed(2) * part),
        cast_speed: me.fixed(3) * part,
        attack_speed: me.fixed(4) * part,
        intelligence: me.fixed(5) * part + me.fixed(6) * grown,
        mp_max: me.fixed(7) * part + me.fixed(8) * grown,
    });
}

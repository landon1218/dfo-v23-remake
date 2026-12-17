// Forceful Heavy Armor Mastery.
fn passive(me) {
    let grown = me.armor_grade("heavy");
    me.gift(#{
        equipment_physical_defense: me.fixed(0) * grown,
        hp_max: me.fixed(1) * me.armor_share("heavy") + me.fixed(2) * grown,
    });
}

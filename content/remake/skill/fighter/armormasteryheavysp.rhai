// Detestable Heavy Armor Mastery, the Brawler's.
fn passive(me) {
    let part = me.armor_share("heavy");
    let grown = me.armor_grade("heavy");
    me.gift(#{
        equipment_physical_defense: me.fixed(0) * grown,
        strength: me.fixed(1) * part + me.fixed(2) * grown,
        intelligence: me.fixed(3) * part + me.fixed(4) * grown,
    });
}

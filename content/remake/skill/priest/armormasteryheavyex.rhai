// Exorcist's Heavy Armor Mastery: replaces common heavy armor mastery, granting physical defense and strength.
// Fixed: 0 phys def/10 grades, 1 strength base, 2 strength/10 grades.
fn passive(me) {
    let part = me.armor_share("heavy");
    let grown = me.armor_grade("heavy");
    me.gift(#{
        equipment_physical_defense: me.fixed(0) * grown,
        strength: me.fixed(1) * part + me.fixed(2) * grown,
    });
}

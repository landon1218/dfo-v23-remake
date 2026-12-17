// Light Armor Mastery. Fighters have better ones of their own.
fn passive(me) {
    if me.level_of("armormasterylightgp") + me.level_of("armormasterylightsk") > 0 { return; }
    let part = me.armor_share("light");
    me.gift(#{
        strength: me.fixed(0) * part + me.fixed(1) * me.armor_grade("light"),
        hit_recovery: me.fixed(2) * part,
    });
}

// Leather Armor Mastery. Two classes have better ones of their own.
fn passive(me) {
    if me.level_of("armormasteryleatherrg") + me.level_of("armormasteryleathersp") + me.level_of("armormasteryleatherwc") > 0 { return; }
    let part = me.armor_share("leather");
    me.gift(#{ attack_speed: me.fixed(0) * part, physical_critical_hit: me.fixed(1) / 10 * part });
}

// Heavy Armor Mastery: without it heavy armor makes slow. Some classes have better ones of their own.
const USE = ["even unlearned"];

fn passive(me) {
    if me.level_of("armormasteryheavybk") + me.level_of("armormasteryheavysp") + me.level_of("armormasteryheavyex") > 0 { return; }
    if me.level > 0 { return me.gift(#{ equipment_physical_defense: me.fixed(0) * me.armor_grade("heavy") }); }
    let part = me.armor_share("heavy");
    me.gift(#{ mp_regen_speed: this.share(me.fixed(1) * part), cast_speed: me.fixed(2) * part, attack_speed: me.fixed(3) * part });
}

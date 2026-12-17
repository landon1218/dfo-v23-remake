// Plate Armor Mastery: it stays a little slow even for those who have it.
const USE = ["even unlearned"];

fn passive(me) {
    if me.level_of("armormasteryplatewave") + me.level_of("armormasteryplatecs") > 0 { return; }
    let part = me.armor_share("plate");
    let first = if me.level > 0 { 2 } else { 5 };
    me.gift(#{ mp_regen_speed: this.share(me.fixed(first) * part), cast_speed: me.fixed(first + 1) * part, attack_speed: me.fixed(first + 2) * part });
    if me.level > 0 {
        let grown = me.armor_grade("plate");
        me.gift(#{ equipment_physical_defense: me.fixed(0) * grown, vitality: me.fixed(1) * grown });
    }
}

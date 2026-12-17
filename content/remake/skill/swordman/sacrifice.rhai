// Sacrifice: give blood to a friend, who gets stronger; without a friend near, the Berserker takes it.
fn start(me) {
    if !this.spell(me, me.fixed(2)) {
        me.effect("givebloodcharge1", 1);
        me.effect("givebloodcharge2", 2);
        return me.sound("SM_SACRIFICE_CAST");
    }
    me.effect("givebloodshoot1", 1);
    me.effect("givebloodshoot2", 2);
    me.sound("SACRIFICE_BEGIN");
    let blood = me.hp_max * me.fixed(0) / 100;
    me.bleed(blood);
    let friends = me.friends(me.fixed(1) / 2, me.fixed(1) / 2, 100).filter(|f| f.is_player);
    let who = if friends.is_empty() { me } else { friends[0] };
    if !friends.is_empty() { who.heal(blood * me.info(0) / 100); }
    who.sound("SACRIFICE_CURED");
    who.boost("sacrifice", me.info(2), #{
        strength: me.info(1), attack_speed: me.info(3), move_speed: me.info(4),
        equipment_physical_defense: this.share(-me.info(5)), equipment_magical_defense: this.share(-me.info(6)),
    });
}

fn over(me) { this.after_spell(me); }

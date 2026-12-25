// Lunar Curtain: friends stand the dark better, enemies worse.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("SM_MOON_CURTAIN"); }
    me.sound("BUFF_MOONCURTAIN");
    let size = me.fixed(1) / 2 * 0.0055;
    me.effect("mooncurtain_floor", -3, 0, 0, size);
    me.effect("mooncurtain_eff_under", -2, 0, 0, size);
    me.effect("mooncurtain_under", -1);
    me.effect("mooncurtain_eff_upper", 1, 0, 0, size);
    me.effect("mooncurtain_upper", 2);
    let gain = #{ dark_resistance: me.info(1) };
    me.boost("lunar curtain", me.info(0), gain);
    for friend in me.friends_round(me.fixed(1) / 2) { friend.boost("lunar curtain", me.info(0), gain); }
    for foe in me.foes_round(me.fixed(1) / 2) { foe.boost("lunar curtain", me.info(0), #{ dark_resistance: -me.info(2) }); }
}

fn over(me) { this.after_spell(me); }

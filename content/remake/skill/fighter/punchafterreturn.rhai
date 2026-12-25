// Neck Snap: twist a standing enemy round so that it cannot do anything for a while.
// Columns: 0 critical chance in 0.1%, 1 how long, 2 percent. Fixed: 0-2 the time against named, bosses and people.
fn start(me) {
    me.play("etc", 55);
    me.strike(25);
    me.percent(me.info(2));
    me.effect("punchafterreturn/back_01", 1);
    me.sound("FT_NECK_SNAP");
    me.sound("DSTRAIGHT");
}

fn hit(me, foe) {
    if foe.lies || foe.z > 0 || foe.held { return; }
    foe.effect("character/fighter/effect/animation/punchafterreturn/back_02", 1, 0, foe.height / 2);
    let share = switch foe.rank { 2 => me.fixed(0), 3 => me.fixed(1), _ => if foe.is_player { me.fixed(2) } else { 100 } };
    me.turn_away(foe);
    foe.glow("character/fighter/effect/animation/punchafterreturn/back_03", 1, me.info(1) * share / 100);
    me.afflict(foe, "hold", [100, me.char_level, me.info(1) * share / 100]);
}

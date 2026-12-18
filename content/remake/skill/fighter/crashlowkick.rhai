// Bone Crusher: a kick that breaks bones and may slow the enemy. Columns: 0 faster in percent, 1 percent, 2-6 slowing:
// chance in 0.1%, level, time, moving and striking slower in 0.1%. Fixed: 0 how long it stuns, per 1000.
fn start(me) {
    me.play("etc", 1);
    me.haste(1 + me.info(0) / 100);
    me.strike(0);
    me.percent(me.info(1));
    me.stun(me.fixed(0) / 1000);
    me.status("slow", [me.info(2) / 10, me.info(3), me.info(4), me.info(5) / 10, me.info(6) / 10]);
    me.effect("crashlowkick/kick", 1);
    me.sound("G_BONECRUSHER");
    me.sound("R_FT_KICK_LOW");
    if me.came_from("attack") { me.slide(600, 10000); }
}

fn hit(me, foe) {
    foe.effect("character/fighter/effect/animation/crashlowkick/bonenormal", 1);
    foe.effect("character/fighter/effect/animation/crashlowkick/bonedodge", 2);
}

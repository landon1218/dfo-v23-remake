// Crushing Fist: a straight punch with a step forward. Columns: 0 percent, 1-4 slide ahead and aside with keys held,
// 5 how long it stuns per 1000, 6 faster in percent. Fixed: 0 and 1 slide without keys.
fn start(me) {
    me.play("etc", 54);
    me.haste(1 + me.info(6) / 100);
    me.strike(24);
    me.percent(me.info(0));
    me.stun(me.info(5) / 1000);
    me.effect("dashpunch", 1);
    me.effect("dashpunchdust", 2);
    me.sound("FT_BOONG");
    me.sound("DDASH");
}

fn frame(me, n) {
    if n != 1 { return; }
    this.lunge(me, me.fixed(0), me.fixed(1), me.info(1), me.info(2));
    if me.way_y != 0 { me.steer(0, me.info(3) * 0.5); }
}

fn hit(me, foe) { me.effect("dashpunchsub", 3); }

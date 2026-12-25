// Shururu on its way (23017): as a clown, or as the pumpkin that Jackyl makes of it (`[etc motion]` 0-1, 2-3, 4-5 for a
// failure, a success and a great one). Then the monster takes its place.
fn start(me) {
    if this.roll >= 0 {
        me.play("etc", this.roll * 2);
        me.effect(this.roll * 2 + 1, 1);
    }
    me.sound("SHU_APPEAR");
}

fn over(me) {
    let m = me.master;
    if m == () || m == me { return me.done(); }
    // The doll looks these up.
    m.remember("doll life", this.life);
    m.remember("doll wide", this.wide);
    m.remember("doll less", this.less);
    m.remember("doll roll", this.roll);
    m.summon(60010, this.lv, (me.x - m.x) * m.ahead, me.y - m.y, 0);
    me.done();
}

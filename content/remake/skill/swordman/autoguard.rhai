// Auto Guard: for a while, guards by itself from time to time.
fn start(me) {
    if !this.spell(me, 300) { return; }
    me.sound("AUTO_GUARD");
    me.linger(me.info(1));
}
fn over(me) { this.after_spell(me); }

fn buff_threat(me, foe) {
    if me.doing("stand") && me.chance(me.info(0)) {
        me.face(foe);
        me.perform("guard");
    }
}

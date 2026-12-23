// The Bronze Golem (34). Attack 1 fires a bullet (30009).
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number == 1 && this.at(me, 1) {
        me.effect(0, 1);
        me.fling("monster/new_golem/particle/brgolembullet.ptl", 30009, 60, 1, 90);
    }
}

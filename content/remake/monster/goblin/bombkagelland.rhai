// The Kagel with the bombs who has come down (64) throws them in an arc (30006).
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number == 0 && this.at(me, 3) { me.fling("monster/goblin/particle/aimingbomb.ptl", 30006, 20, 1, 50); }
}

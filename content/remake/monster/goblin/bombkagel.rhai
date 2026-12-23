// The Kagel with the bombs (60) throws one from above (30006).
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number == 0 && this.at(me, 3) { me.fling("monster/goblin/particle/bomb.ptl", 30006, 20, 1, 40); }
}

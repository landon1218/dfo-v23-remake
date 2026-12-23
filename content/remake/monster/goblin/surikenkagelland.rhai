// The Kagel with the shurikens (65) throws one aslant to the ground (30007).
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number == 0 && this.at(me, 2) { me.fling("monster/goblin/particle/suriken.ptl", 30007, 20, 1, 50); }
}

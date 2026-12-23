// Morgan (402) throws a skull that bursts (30090), or one with each hand.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 2 { return; }
    if this.at(me, 0) { me.effect(n + 2, 1); }
    if this.at(me, 2) || n == 3 && this.at(me, 7) {
        me.fling("monster/ghoul/particle/ghoulmorganskullbomb.ptl", 30090, 30, 1, 90);
    }
}

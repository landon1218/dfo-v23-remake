// The GBL cleric (263) throws daggers: plain ones (30014), or those of water and of shadow (30041, 30042).
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 1 || !this.at(me, 2) { return; }
    let which = if n == 1 { 30014 } else if me.chance(50) { 30041 } else { 30042 };
    me.fling("monster/zealot/particle/dagger.ptl", which, 25, 1, 50);
}

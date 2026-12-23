// What Alex spits (30003) stays on the ground as a pool. That the pool strikes again each second is a guess.
fn tick(me) {
    if this.pool == true { if me.every(1000) { me.again(); } return; }
    if !this.is_down(me) { return; }
    this.pool = true;
    me.stop();
    me.play("etc", 0);
    me.again();
}
fn over(me) { me.done(); }

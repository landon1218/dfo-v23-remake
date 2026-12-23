// What Alex and Master spit (30003), each with a blow of their own, stays on the ground as a pool. That the pool strikes again each second is a guess.
fn start(me) { if this.blow != () { me.strike(this.blow); } }
fn tick(me) {
    if this.pool == true { if me.every(1000) { me.again(); } return; }
    if !this.is_down(me) { return; }
    this.pool = true;
    me.stop();
    me.play("etc", 0);
    me.again();
}
fn over(me) { me.done(); }

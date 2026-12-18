// Black Rose rifle round (22235).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    me.move_at(920, 0, 0);
    me.last(650);
}
fn hit(me, foe) { me.done(); }
fn over(me) { me.done(); }

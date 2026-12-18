// Black Rose grenade round (22236).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    me.move_at(420, 0, 140);
    me.gravity(-1200);
    me.last(750);
}
fn land(me) { me.done(); }
fn over(me) { me.done(); }

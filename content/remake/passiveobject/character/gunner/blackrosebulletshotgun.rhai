// Black Rose shotgun blast (22234).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    if this.stun != () { me.status("stun", this.stun); }
    me.move_at(820, 0, 0);
    me.last(500);
}
fn over(me) { me.done(); }

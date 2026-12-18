// G-1 Corona plasma shot (22248).
fn start(me) {
    me.strike(0);
    me.percent(this.percent);
    me.move_at(640, 0, 0);
    me.last(900);
}
fn hit(me, foe) { me.done(); }
fn over(me) { me.done(); }

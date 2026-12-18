// BBQ upward gatling shell (22217).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    me.percent(this.percent);
    me.move_at(240, 0, 620);
    me.last(500);
}

fn hit(me, foe) { me.done(); }
fn over(me) { me.done(); }

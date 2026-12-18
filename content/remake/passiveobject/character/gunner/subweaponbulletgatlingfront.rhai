// Gatling Gun shell (22200).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    me.percent(this.percent);
    me.move_at(950, 0, 0);
    me.last(700);
}

fn hit(me, foe) { me.done(); }
fn over(me) { me.done(); }

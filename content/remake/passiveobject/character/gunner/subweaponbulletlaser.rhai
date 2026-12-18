// Laser Rifle beam (22017).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    me.percent(this.percent);
    me.move_at(1100, 0, 0);
    me.last(650);
}

fn over(me) { me.done(); }

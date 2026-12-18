// FM-92 Stinger sub bomblet (22241): plunges to the ground and explodes.
fn start(me) {
    me.strike(0);
    me.percent(this.percent);
    me.plus(this.power);
    me.raise(this.lift);
    me.move_at(160, 0, -540);
}

fn land(me) { me.shake(6, 200); me.done(); }

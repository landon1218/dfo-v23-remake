// Death Hawk spinning guns (22254): fly forward, hover spinning, then return to the Ranger.
fn start(me) {
    if me.stage == 0 {
        me.strike(0);
        me.percent(this.percent);
        me.move_at(this.speed, 0, 0);
        me.last(this.fly_ms);
        return;
    }
    if me.stage == 1 {
        me.stop();
        me.last(this.hover_ms);
        return;
    }
    me.move_at(-this.speed * 0.75, 0, 0);
    me.last(this.ret_ms);
}

fn tick(me) {
    if me.every(this.gap) { me.again(); }
}

fn over(me) {
    if me.stage < 2 { me.enter(me.stage + 1); } else { me.done(); }
}

// The ball of Energy Shield: it strikes so many times between its frames 2 and 13, and bursts when its maker is hit.
fn start(me) {
    me.status("lightning", this.shock);
    me.effect(0, 2);
    me.effect(1, 1);
    me.effect(2, -1);
    me.effect(3, -2);
    this.every = if this.hits < 2 { 0 } else { (me.ms_until(13) - me.ms_until(2)) / this.hits };
}

fn tick(me) {
    let master = me.master;
    if master != () && master.flinching { return me.done(); }
    if this.every > 0 && me.frame >= 2 && me.frame < 13 && me.every(this.every) { me.again(); }
}

fn frame(me, n) { if n == 10 { me.shake(5, 200); } }

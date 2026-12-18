// G-18C Freeze Grenade (22221): arcs forward and explodes with water damage and Freeze.
fn start(me) {
    me.move_at(260, 0, 180);
    me.gravity(-1300);
    me.last(this.fuse);
    this.blown = false;
}

fn detonate(me) {
    if this.blown { return; }
    this.blown = true;
    me.stop();
    me.strike(0);
    me.power(this.power);
    me.status("freeze", this.freeze);
    me.last(150);
}

fn land(me) { this.detonate(me); }
fn over(me) { if !this.blown { this.detonate(me); } else { me.done(); } }

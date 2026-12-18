// G-35L Flash Bang grenade (22220): arcs forward and explodes with light damage and Electrocution.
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
    me.status("lightning", this.lightning);
    me.flash([40, 60, 160, 45, 255, 255, 220]);
    me.last(150);
}

fn land(me) { this.detonate(me); }
fn over(me) { if !this.blown { this.detonate(me); } else { me.done(); } }

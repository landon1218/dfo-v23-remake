// Cannon Ball projectile (22238): flies forward and explodes into 22239 on hit or end of flight.
fn start(me) {
    me.strike(0);
    me.percent(this.percent);
    me.move_at(this.speed, 0, 0);
    me.last(this.fly_ms);
    this.blown = false;
}

fn boom(me) {
    if this.blown { return; }
    this.blown = true;
    me.make(22239, 0, 0, 0, #{ percent: this.percent, size: this.blast_size });
    me.done();
}

fn hit(me, foe) { this.boom(me); }
fn over(me) { this.boom(me); }

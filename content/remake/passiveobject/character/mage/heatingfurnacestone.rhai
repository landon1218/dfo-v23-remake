// Raging Flame Furnace coal projectile (23058): arcs out and explodes into 23060 (fire) or 23059 (fail) on landing.
fn start(me) {
    me.strike(0);
    me.power(this.power);
    me.move_at(this.vx, this.vy, this.vz);
    me.gravity(-1400);
    this.landed = false;
}

fn land(me) {
    if this.landed { return; }
    this.landed = true;
    me.make(if this.roll == 0 { 23059 } else { 23060 }, 0, 0, 0, #{ power: this.power, size: this.size });
    me.done();
}

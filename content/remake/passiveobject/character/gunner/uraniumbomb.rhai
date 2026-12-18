// Quantum Bomb falling warhead (22206): drops straight down and detonates into LightExplosion (22208).
fn start(me) {
    me.strike(0);
    me.power(this.body_power);
    me.move_at(0, 0, -680);
    this.blown = false;
}

fn land(me) {
    if this.blown { return; }
    this.blown = true;
    me.shake(12, 400);
    me.flash([80, 120, 300, 70, 255, 255, 220]);
    me.make(22208, 0, 0, 0, #{ power: this.blast_power, lightning: this.lightning });
    me.done();
}

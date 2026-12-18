// Raging Flame Furnace machine (23056): erupts flaming coals (23058) and ends in a huge explosion (23057 / 23061).
fn start(me) {
    me.last(this.life);
    this.blown = false;
}

fn tick(me) {
    if !me.every(550) { return; }
    let count = if this.roll == 2 { 3 } else if this.roll == 1 { 2 } else { 1 };
    for i in 0..count {
        me.make(23058, 0, 0, 70, #{
            roll: this.roll,
            power: this.coal,
            size: this.coal_size,
            vx: me.random(-260, 260),
            vy: me.random(-80, 80),
            vz: me.random(360, 520),
        });
    }
}

fn over(me) {
    if !this.blown {
        this.blown = true;
        me.make(if this.roll == 2 { 23061 } else { 23057 }, 0, 0, 10, #{ power: this.blast, size: this.blast_size });
        me.shake(10, 350);
    }
    me.done();
}

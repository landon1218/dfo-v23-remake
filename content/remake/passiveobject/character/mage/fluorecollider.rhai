// Florae Collider machine (23054): zaps enemies in range every gap ms, electrocuting on great success, then explodes (23055).
fn start(me) {
    me.strike(0);
    me.power(this.power);
    if this.lightning != () { me.status("lightning", this.lightning); }
    me.last(this.life);
    this.blown = false;
}

fn tick(me) {
    if !me.every(this.gap) { return; }
    me.again();
    for foe in me.foes_round(this.radius) {
        me.hit_once(foe);
    }
}

fn over(me) {
    if !this.blown {
        this.blown = true;
        for i in 0..3 {
            me.make(23055, (i - 1) * 50, 0, 10, #{ power: this.blast });
        }
        me.shake(9, 300);
    }
    me.done();
}

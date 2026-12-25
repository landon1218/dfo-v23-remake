// Flash Sphere object (24005): floats forward pulsing light damage, then explodes and stuns enemies in range.
fn start(me) {
    if me.stage == 0 {
        me.strike(0);
        me.power(this.pulse);
        me.move_at(60, 0, 0);
        me.last(this.life);
        return;
    }
    me.stop();
    me.play("etc", 2);
    me.sound("FG_EXPLOSION");
    me.strike(0);
    me.power(this.blast);
    me.again();
    me.flash([80, 100, 300, 60, 255, 255, 220]);
    for foe in me.foes_round(this.radius) {
        me.afflict(foe, "stun", this.stun);
    }
}

fn tick(me) {
    if me.stage == 0 && me.every(this.gap) { me.again(); }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}

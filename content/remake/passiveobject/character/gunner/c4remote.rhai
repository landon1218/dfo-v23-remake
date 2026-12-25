// A charge of C4 Remote Control (22244), which stays on whom it was thrown at. `[etc motion]`: 0 and 1 are the charge, 2 to 5
// its light right before, 6 and 7 the burst.
fn start(me) {
    me.play("etc", 0);
    me.disarm();
    me.wear(1, 1);
    me.sound("C4_LOOP");
    this.off = me.x - this.on.x;
    this.high = me.z - this.on.z;
    me.remember("on", this.on.id);
    this.part = 0;
    me.last(this.life);
}

fn tick(me) {
    if this.part < 2 && this.on.alive {
        me.shift_to(this.on.x + this.off * 0.3, this.on.y + 1);
        me.set_height(this.on.z + this.high);
        if me.every(300) {
            this.on.boost("c4remote", 500, #{ move_speed: -this.slower * this.less, attack_speed: -this.weaker * this.less });
        }
    }
    if this.part == 0 && me.recall("boom") > 0 { this.lights_up(me); }
}

fn lights_up(me) {
    this.part = 1;
    for n in 2..=5 { me.effect(n, 1); }
    me.last(me.age + 200);
}

fn over(me) {
    if this.part == 0 { return this.lights_up(me); }
    if this.part == 2 { return me.done(); }
    this.part = 2;
    me.drop(1);
    me.play("etc", 6);
    me.effect(7, 1);
    me.strike(0);
    me.power(this.power);
    me.size(this.size);
    me.sound("FIRE_EXPLOSION_CREATE");
    me.shake(7, 220);
}

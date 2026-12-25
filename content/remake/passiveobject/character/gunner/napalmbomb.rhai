// Napalm (22209): it flies, bursts where it comes down (22210) and leaves the ground burning, which slows and hurts whoever
// stands on it. `[etc motion]`: 0 and 1 are the ground.
fn start(me) { me.disarm(); }

fn land(me) {
    if this.lies == true { return; }
    this.lies = true;
    me.make(this.burst, 0, 0, 0, #{ percent: this.percent, size: this.burst_wide / 1.8 });
    me.shake(9, 300);
    me.size(this.wide / 4.5);
    me.play("etc", 0);
    me.wear(1, -1);
    this.ends = me.age + this.life;
    me.last(this.ends);
}

fn tick(me) {
    if this.lies != true { return; }
    if me.every(200) {
        me.burst("passiveobject/character/gunner/particle/napalmbombareafirelight.ptl", me.random(-0.4, 0.4) * this.wide, me.random(-0.12, 0.12) * this.wide, 0);
        me.scene("napalmbomb/areafire" + (1 + me.pick(2)), me.random(-0.4, 0.4) * this.wide, me.random(-0.12, 0.12) * this.wide, 0);
    }
    let hurts = me.every(this.gap);
    if !hurts && !me.every(200) { return; }
    if hurts {
        me.strike(0);
        me.power(this.strength);
    }
    for foe in me.foes(this.wide / 2, this.wide / 2, this.wide / 6) {
        if foe.z > 40 { continue; }
        foe.boost("napalm", 300, #{ move_speed: -this.slower, jump_power: -this.lower });
        if hurts { me.hit(foe); }
    }
    me.disarm();
}

fn over(me) {
    if this.lies != true { return; }
    if me.age >= this.ends { me.done(); }
}

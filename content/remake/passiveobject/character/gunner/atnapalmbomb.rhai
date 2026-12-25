// Photon Bomb (22258): it flies, bursts where it comes down (22259) and leaves the ground crackling, which slows and hurts whoever
// stands on it. `[etc motion]`: 0 and 1 are the ground, 2 and 3 how it comes, 4 and 5 how it goes.
fn start(me) { me.disarm(); }

fn land(me) {
    if this.lies == true { return; }
    this.lies = true;
    me.make(this.burst, 0, 0, 0, #{ percent: this.percent, size: this.burst_wide / 1.8 });
    me.shake(9, 300);
    me.size(this.wide / 4.5);
    me.play("etc", 2);
    me.wear(1, -1);
    this.ends = me.age + this.life;
    me.last(this.ends);
}

fn tick(me) {
    if this.lies != true { return; }
    if me.every(200) {
        me.burst("passiveobject/character/gunner/particle/atnapalmbombareafirelight.ptl", me.random(-0.4, 0.4) * this.wide, me.random(-0.12, 0.12) * this.wide, 0);
        me.scene("atnapalmbomb/spark" + (1 + me.pick(2)), me.random(-0.4, 0.4) * this.wide, me.random(-0.12, 0.12) * this.wide, 0);
    }
    let hurts = me.every(this.gap);
    if !hurts && !me.every(200) { return; }
    if hurts {
        me.strike(0);
        me.power(this.strength);
    }
    for foe in me.foes(this.wide / 2, this.wide / 2, this.wide / 6) {
        if foe.z > 40 { continue; }
        foe.boost("photonbomb", 300, #{ move_speed: -this.slower, jump_power: -this.lower });
        if hurts { me.hit(foe); }
    }
    me.disarm();
}

fn over(me) {
    if this.lies != true { return; }
    if me.age >= this.ends { if this.goes == true { me.done(); } else { this.goes = true; this.ends = me.age + 400; me.drop(1); me.play("etc", 4); me.effect(5, -1); me.last(this.ends); } }
    else { me.play("etc", 0); }
}

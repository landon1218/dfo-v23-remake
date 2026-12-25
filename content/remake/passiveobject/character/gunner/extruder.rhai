// The ball of the X-1 Extruder (22237). It grows before the muzzle while it is charged and draws enemies near, flies, is
// lit up and goes off. `[etc motion]`: 0 to 4 are its layers, 5 to 9 play about it while it grows and 10 and 11 when it
// is full, 12 and 13 come right before the burst of 14 to 18.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 0);
        me.disarm();
        me.size(this.small);
        for n in 1..=4 { this.put_on(me, n); }
        for n in 5..=9 { this.put_on(me, n); }
        return;
    }
    if me.stage == 1 {
        for n in 5..=9 { me.drop(n); }
        let part = me.recall("go") - 1;
        me.size(lerp(this.small, this.large, part, 1));
        this.part = part;
        let up = if me.master == () { 0 } else { me.master.way_y };
        let speed = lerp(this.slow, this.fast, part, 1);
        me.move_at(speed, speed * up * (this.bend * PI() / 180).tan(), 0);
        me.last(this.fly_ms);
        return;
    }
    if me.stage == 2 {
        me.stop();
        for n in [1, 2, 3, 4, 10, 11] { me.drop(n); }
        me.play("etc", 12);
        me.effect(13, 1);
        return;
    }
    me.play("etc", 14);
    me.strike(0);
    me.power(this.power * lerp(1, this.more, this.part, 1));
    me.size(lerp(this.burst_small, this.burst_large, this.part, 1));
    me.effect(15, -1);
    for n in 16..=18 { me.effect(n, 1); }
    me.burst("passiveobject/character/gunner/particle/extruderstone.ptl", 0, 0, 0);
    me.shake(9, 300);
}

fn put_on(me, n) { me.wear(n, if n == 1 || n == 3 { -1 } else { 1 }); }

fn tick(me) {
    if me.stage == 0 {
        if me.master == () || !me.master.alive || !me.master.using("extruder") { return me.done(); }
        let part = min(1.0, me.recall("charged"));
        me.size(lerp(this.small, this.large, part, 1));
        if part >= 1 && this.full != true {
            this.full = true;
            for n in 10..=11 { this.put_on(me, n); }
        }
        if me.recall("go") > 0 { return me.enter(1); }
    }
    if me.stage > 1 || !me.every(100) { return; }
    for foe in me.foes(this.pull / 2, this.pull / 2, this.pull / 4) {
        if foe.z > this.pull_high { continue; }
        let near = |far, most| max(-most, min(most, far));
        me.pull(foe, near.call((me.x - foe.x) * me.ahead, this.pull_x * 0.1), near.call(me.y - foe.y, this.pull_y * 0.1), 100);
    }
}

fn over(me) { if me.stage == 3 { me.done(); } else if me.stage > 0 { me.enter(me.stage + 1); } }

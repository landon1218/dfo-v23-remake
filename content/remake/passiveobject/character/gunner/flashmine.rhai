// Flash Mine (22242): it digs itself in, and whoever touches it from then on sets it off (22243) a moment later.
// `[etc motion]`: 0 to 2 play while it digs, 3 is its lamp, 4 the mine as it jumps up with 6 and 7. Its own motions have
// its sounds.
fn start(me) {
    if me.stage == 0 {
        for n in 0..=2 { me.effect(n, 1); }
        me.wear(3, 1);
        me.last(this.life);
        return;
    }
    me.drop(3);
    me.disarm();
    me.play("etc", 4);
    me.effect(6, 1);
    me.effect(7, 1);
    me.last(this.wait);
}

fn hit(me, foe) { if me.stage == 0 { me.enter(1); } }

fn over(me) {
    if me.stage == 0 {
        if me.age >= this.life { me.enter(1); }
        return;
    }
    me.burst("passiveobject/character/gunner/particle/flashminedestroy.ptl", 0, 0, 10);
    me.make(22243, 0, 0, 20, #{ percent: this.percent, radius: this.radius, stun: this.stun, size: this.size });
    me.done();
}

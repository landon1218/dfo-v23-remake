// Holds one enemy in the quake, then bursts and hurts those around.
fn start(me) {
    if me.stage == 0 {
        me.effect(0, 1);
        me.hold(this.foe, 0, 0, 0);
        return;
    }
    me.play("etc", 1);
    // The held one gets its share of the sword, the others that of the ground.
    me.strike_as("stand", 0);
    me.percent(this.last);
    if this.foe.alive {
        me.release(this.foe);
        me.hit(this.foe);
    }
    me.strike(0);
    me.power(this.power);
    me.sound("R_GHOSTRUN_HIT");
}

fn tick(me) {
    if me.stage != 0 { return; }
    if me.every(this.ms / this.hits) && this.foe.alive {
        me.strike_as("stand", 0);
        me.percent(this.percent);
        me.reaction("none");
        me.hit(this.foe);
    }
    if me.age >= this.ms || !this.foe.alive { me.enter(1); }
}

fn over(me) { if me.stage > 0 { me.done(); } }

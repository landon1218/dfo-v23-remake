// Her circle: lets a ghost go from time to time.
fn start(me) {
    if me.stage == 0 {
        me.effect(0, 1);
        me.wear(3, 1);
        me.wear(4, 2);
    } else if me.stage == 1 {
        me.play("etc", 1);
        me.last(this.ms - 1040);
    } else {
        me.play("etc", 2);
        me.drop(3);
        me.drop(4);
    }
}

fn tick(me) {
    if me.stage == 1 && me.every(this.every) {
        let given = this;
        given.life = this.ghost_ms;
        me.make(20042, me.random(-this.reach, this.reach), me.random(-this.reach, this.reach) * 0.4, 40, given);
    }
}

fn over(me) { if me.stage < 2 { me.enter(me.stage + 1); } else { me.done(); } }

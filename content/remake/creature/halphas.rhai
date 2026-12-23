// Stone Gazer: a fist of stone out of the ground.
fn start(me) {
    me.last(this.numbers[0]);
    me.effect(6, -1);
    me.make(60013, 0, 0, 0 - me.z);
}

fn over(me) { me.done(); }

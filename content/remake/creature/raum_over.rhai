// Ground Ripple: a light earthquake ahead, which slows whom it reaches.
fn start(me) {
    me.disarm();
    me.effect(2, 1);
    me.last(this.numbers[1] + 200);
}

fn tick(me) {
    if me.after(this.numbers[1]) {
        let v = this.values;
        me.make(60012, this.numbers[2], 0, 0 - me.z, #{ slow: [100, v[3], v[0] * 1000, v[1], v[2]] });
    }
}

fn over(me) { me.done(); }

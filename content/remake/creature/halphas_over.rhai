// Binding Rope: slows everyone within `[int data]` 3 after `[int data]` 2.
fn start(me) {
    me.effect(3, 1); me.effect(4, 1); me.effect(5, -1);
    me.last(this.numbers[2] + 100);
}

fn tick(me) {
    if me.after(this.numbers[2]) {
        let v = this.values;
        for foe in me.foes_round(this.numbers[3]) { me.afflict(foe, "slow", [100, v[3], v[0] * 1000, v[1], v[2]]); }
    }
}

fn over(me) { me.done(); }

// Dark Cloud: blinds everyone within `[int data]` 4.
fn start(me) { me.effect(4, -1); me.effect(5, 1); }

fn tick(me) {
    if this.now(me, 400) {
        let v = this.values;
        for foe in me.foes_round(this.numbers[4]) { me.afflict(foe, "blind", [100, v[3], v[0] * 1000, 100 - v[1], v[2]]); }
    }
}

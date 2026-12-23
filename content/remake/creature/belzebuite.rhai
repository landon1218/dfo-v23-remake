// Hell Breath: `[int data]` has the chance to poison with each of its three blows, what it breathes and how high.
fn tick(me) {
    if this.now(me, 200) {
        let v = this.values;
        me.disarm();
        me.make(this.numbers[2], 40, 0, this.numbers[4] - me.z, #{ poison: [this.numbers[0], v[2], v[0] * 1000, v[1]] });
    }
}

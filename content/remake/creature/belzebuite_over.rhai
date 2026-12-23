// Hell Raid: `[int data]` 1 is the chance to poison with each of its three blows, and 3 what explodes.
fn tick(me) {
    if this.now(me, 200) {
        let v = this.values;
        me.disarm();
        me.make(this.numbers[3], 0, 0, 0 - me.z, #{ poison: [this.numbers[1], v[2], v[0] * 1000, v[1]] });
    }
}

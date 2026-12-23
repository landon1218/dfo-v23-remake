// Black Cough: `[int data]` 2 is the chance to poison, 4 how high it is.
fn tick(me) {
    if this.now(me, 300) {
        let v = this.values;
        me.make(60021, 40, 0, this.numbers[4] - me.z, #{ poison: [this.numbers[2], v[2], v[0] * 1000, v[1]] });
    }
}

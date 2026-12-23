// Dash Attack: `[int data]` has its speeds along x and z, and for how long.
fn start(me) {
    me.wear(1, -1);
    me.wear(2, -1);
    me.wear(0, 1);
    this.dash(me, this.numbers[0], this.numbers[1], this.numbers[2]);
}

fn hit(me, foe) { this.pierce(me); }

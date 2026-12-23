// Dash Attack over a wide area.
fn start(me) {
    me.wear(0, 1);
    me.wear(1, 1);
    this.dash(me, this.numbers[0], this.numbers[1], this.numbers[2]);
}

fn hit(me, foe) { this.pierce(me); }

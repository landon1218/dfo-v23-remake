// Dash Attack.
fn start(me) {
    me.effect(3, -1);
    me.wear(0, -1);
    me.wear(1, 1);
    me.wear(2, 1);
    this.dash(me, this.numbers[0], this.numbers[1], this.numbers[2]);
}

fn hit(me, foe) { this.pierce(me); }

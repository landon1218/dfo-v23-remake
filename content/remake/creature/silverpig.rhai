// Dash Attack: `[int data]` has the chance to stun, its speed and for how long it runs.
fn start(me) {
    me.strike_as("own", 0);
    me.status("stun", this.dose(this.numbers[0], 0));
    this.dash(me, this.numbers[1], 0, this.numbers[2]);
}

fn hit(me, foe) { this.pierce(me); }

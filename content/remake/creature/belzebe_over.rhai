// Dash Attack: `[int data]` has its speeds along x and z, and for how long. What strikes goes along with it.
fn start(me) {
    me.disarm();
    me.wear(0, 1);
    me.make(60023, 0, 0, 0, #{ speed: this.numbers[0] });
    this.dash(me, this.numbers[0], this.numbers[1], this.numbers[2]);
}

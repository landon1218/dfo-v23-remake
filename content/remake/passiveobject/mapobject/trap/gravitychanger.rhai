// Where the Behemoth's gravity changes (1027). `[int data]`: see `lift`, and how likely it is. How often it tries is a guess.
fn tick(me) {
    if !me.every(this.soon(me, 1000)) { return; }
    for f in this.upon(me, 20, 10) { if !f.boosted("weak gravity") && me.chance(me.number(4)) { this.lift(me, f, 0); } }
}
fn over(me) { }

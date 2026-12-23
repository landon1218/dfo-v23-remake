// An arm of the Exodus Golem (76, 78). `[int data]`: how often its body strikes anew while it comes down, and the frame
// (of the arm, whose first five take 1900 ms) at which the ground shakes, how hard and for how long.
fn buff_tick(me) {
    if this.begins(me) { this.ms = 0.0; this.shaken = false; }
    if me.attack_number < 0 { return; }
    let before = this.ms;
    this.ms += 1000.0 / 60 * me.rate;
    if this.ms > 1900 && !this.shaken { this.shaken = true; me.shake(me.number(5), me.number(6)); }
    if (this.ms / me.number(0)).floor() > (before / me.number(0)).floor() { me.again(); }
}

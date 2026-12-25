// Neutral Chaser (23002): she walks faster once it has struck.
fn start(me) {
    this.kin = "default";
    this.chaser_start(me, 1);
}
fn tick(me) { this.chaser_tick(me); }
fn hit(me, foe) { this.chaser_hit(me, foe); }
fn over(me) { this.chaser_over(me); }

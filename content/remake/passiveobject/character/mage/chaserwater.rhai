// Water Chaser (23004): defence, and it slows whom it strikes.
fn start(me) {
    this.kin = "water";
    this.chaser_start(me, 1);
}
fn tick(me) { this.chaser_tick(me); }
fn hit(me, foe) { this.chaser_hit(me, foe); }
fn over(me) { this.chaser_over(me); }

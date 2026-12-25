// Fire Chaser (23003): strength.
fn start(me) {
    this.kin = "fire";
    this.chaser_start(me, 1);
}
fn tick(me) { this.chaser_tick(me); }
fn hit(me, foe) { this.chaser_hit(me, foe); }
fn over(me) { this.chaser_over(me); }

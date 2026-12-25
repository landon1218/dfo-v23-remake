// Shadow Chaser (23005): critical hits. It pulls whom it strikes towards her.
fn start(me) {
    this.kin = "dark";
    this.chaser_start(me, 2);
}
fn tick(me) { this.chaser_tick(me); }
fn hit(me, foe) { this.chaser_hit(me, foe); }
fn over(me) { this.chaser_over(me); }

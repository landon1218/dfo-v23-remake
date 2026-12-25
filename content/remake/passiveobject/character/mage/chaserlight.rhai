// Light Chaser (23006): attack speed.
fn start(me) {
    this.kin = "light";
    this.chaser_start(me, 1);
}
fn tick(me) { this.chaser_tick(me); }
fn hit(me, foe) { this.chaser_hit(me, foe); }
fn over(me) { this.chaser_over(me); }

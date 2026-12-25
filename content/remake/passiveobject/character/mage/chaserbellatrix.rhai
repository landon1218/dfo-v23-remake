// Teana's Chaser (23037): its burst is much larger.
fn start(me) {
    this.kin = "teana";
    this.chaser_start(me, 2);
}
fn tick(me) { this.chaser_tick(me); }
fn hit(me, foe) { this.chaser_hit(me, foe); }
fn over(me) { this.chaser_over(me); }

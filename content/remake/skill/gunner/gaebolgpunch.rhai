// Gaebolg Punch (Mechanic Awakening): opens a warp gate and launches a colossal mechanized fist (22228).
// Columns: 0 damage power. Fixed: 0 lift (120), 1 push speed (700), 2 multi-hits (8). Gunner etc motion 59.
fn start(me) {
    me.play("etc", 59);
    me.stop();
    me.invincible(1500);
    this.punched = false;
}

fn frame(me, n) {
    if this.punched || n < 3 { return; }
    this.punched = true;
    me.shake(14, 500);
    me.make(22228, 60, 0, 20, #{ power: me.info(0), hits: max(1, me.fixed(2).to_int()) });
}

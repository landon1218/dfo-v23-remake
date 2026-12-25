// G-14 Buster (22219). What the three have in common is in the Gunner's `common.rhai`.
fn go_off(me) {
    if !this.grenade_bursts(me) { return; }
    me.sound("FIRE_EXPLOSION_CREATE");
    me.shake(6, 180);
}

fn hit(me, foe) { this.go_off(me); }
fn land(me) { this.grenade_lands(me); }
fn tick(me) { if me.age >= this.wait { this.go_off(me); } }
fn over(me) { if this.burst == true { me.done(); } }

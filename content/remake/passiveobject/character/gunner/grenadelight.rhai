// G-35L Flash Bang (22220). What the three have in common is in the Gunner's `common.rhai`.
fn go_off(me) {
    if !this.grenade_bursts(me) { return; }
    me.sound("FLASH_GRENADE_BOMB");
    me.status("lightning", this.lightning);
    me.flash([40, 60, 160, 45, 255, 255, 220]);
}

fn hit(me, foe) { this.go_off(me); }
fn land(me) { this.grenade_lands(me); }
fn tick(me) { if me.age >= this.wait { this.go_off(me); } }
fn over(me) { if this.burst == true { me.done(); } }

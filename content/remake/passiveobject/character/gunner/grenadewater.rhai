// G-18C Freeze Grenade (22221). What the three have in common is in the Gunner's `common.rhai`.
fn go_off(me) {
    if !this.grenade_bursts(me) { return; }
    me.sound("FREEZE_GRENADE_BOMB");
    me.status("freeze", this.freeze);
}

fn hit(me, foe) { this.go_off(me); }
fn land(me) { this.grenade_lands(me); }
fn tick(me) { if me.age >= this.wait { this.go_off(me); } }
fn over(me) { if this.burst == true { me.done(); } }

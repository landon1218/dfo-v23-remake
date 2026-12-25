// A grenade of the Black Rose (22236), which bursts (`[etc motion]` 0 and 1) at whom it touches or on the ground.
fn hit(me, foe) { this.bursts(me); }
fn land(me) { this.bursts(me); }

fn bursts(me) {
    if this.burst == true { return; }
    this.burst = true;
    me.move_at(0, 0, 0);
    me.gravity(0);
    me.play("etc", 0);
    me.effect(1, 1);
    me.strike(0);
    me.power(this.power);
    me.size(this.wide / 2.5);
    me.sound("BL_SHELL_CRASH");
}

fn over(me) { if this.burst == true { me.done(); } }

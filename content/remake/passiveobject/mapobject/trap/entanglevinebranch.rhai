// What the vines tie somebody up with (1030). `[int data]`: how often one must shake to get free.
fn start(me) { if me.stage == 1 { me.disarm(); me.play("etc", 0); } }

fn hit(me, foe) {
    if this.prey != () || !foe.holdable || !me.hold(foe, foe.x - me.x, 1, 0) { return; }
    this.prey = foe;
    this.shakes = 0;
    me.disarm();
}

fn tick(me) {
    if this.prey == () { if me.age > 1700 && me.stage == 0 { me.enter(1); } return; }
    if this.prey.alive && this.prey.pressed("any") { this.shakes += 1; }
    if !this.prey.alive || this.shakes > me.number(0) * 3 { this.free(me); }
}

fn free(me) {
    if this.prey != () { me.release(this.prey); this.prey = (); }
    if me.stage == 0 { me.enter(1); }
}

fn over(me) { if me.stage == 0 { this.free(me); } else { me.done(); } }

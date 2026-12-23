// A leg of Lotus that grabs somebody (30028) and squeezes as often as `[int data]` says. Its speed and how long each squeeze
// takes (its picture) are guesses, as is that one can shake it off.
fn start(me) {
    if me.stage == 0 { me.move_at(-600 * me.ahead, 0, 0); return; }
    me.stop();
    if me.stage == 2 { me.disarm(); me.drop(2); me.play("etc", 0); me.last(400); return; }
    me.sound("TRAP_OCTOPUS_CATCH");
    me.wear(2, -1);
    me.play("etc", 1);
}

fn hit(me, foe) {
    if me.stage != 0 || this.prey != () || !foe.holdable || !me.hold(foe, 0, 1, 0) { return; }
    this.prey = foe;
    this.times = 0;
    this.shakes = 0;
    me.shift_to(foe.x, foe.y);
    me.enter(1);
}

fn tick(me) {
    if me.stage == 0 && me.age > 1000 { me.enter(2); }
    if me.stage != 1 { return; }
    if this.prey.pressed("any") { this.shakes += 1; }
    if !this.prey.alive || this.shakes > 20 { this.free(me); }
}

fn free(me) { if this.prey != () { me.release(this.prey); this.prey = (); } me.enter(2); }

fn over(me) {
    if me.stage == 0 { return; }
    if me.stage == 2 { me.done(); return; }
    this.times += 1;
    me.sound("TRAP_OCTOPUS_TIGHTEN");
    me.strike(0);
    me.hit(this.prey);
    me.disarm();
    if this.times >= me.number(0) { this.free(me); } else { me.play("etc", 1); }
}

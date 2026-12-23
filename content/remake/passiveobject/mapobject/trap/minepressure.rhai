// A mine (340): stepped on, it warns and goes off. `[int data]`: what it turns into and how strong that is, unless whoever laid it says so.
fn start(me) {
    me.disarm();
    if me.stage > 0 { me.play("etc", me.stage - 1); }
    if me.stage == 1 { me.last(800); }
}
fn tick(me) { if me.stage == 0 && !this.upon(me, 16, 10).is_empty() { me.enter(1); } }
fn over(me) {
    if me.stage == 1 { me.enter(2); }
    else if me.stage == 2 { me.make(me.number(0), 0, 0, 0, #{ power: this.power ?? me.number(1) }); me.done(); }
}

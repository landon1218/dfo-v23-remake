// A small eye on the ground (30303): it opens, flashes, sends out its beam (30304, `[int data]`) and closes again.
fn start(me) { if me.stage > 0 { me.play("etc", 0); } }
fn tick(me) {
    if me.stage > 0 { return; }
    if me.after(500) { me.effect(1, 1); }
    if me.after(1300) { me.make(me.number(0), 0, 1, 20); }
}
fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }

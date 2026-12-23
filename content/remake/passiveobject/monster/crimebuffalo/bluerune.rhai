// A staff with blue runes (51325). `[int data]` from the seventh on: its health, the level of the ghost in it, how long it
// stands and how far around and how often it freezes. That the ghost (51327) slows those around it is not here.
fn start(me) { me.toughen(me.number(6)); me.wear(0, 1); me.wear(1, -1); me.last(me.number(8)); }
fn over(me) { me.done(); }
fn tick(me) {
    if !me.every(me.number(10)) { return; }
    for foe in me.foes_round(me.number(9)) { me.afflict(foe, "freeze", [100, 0, 2000]); }
}

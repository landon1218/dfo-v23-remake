// A staff with blue runes (51325). `[int data]` from the seventh on: its health, the level of the ghost in it, how long it
// stands and how far around and how often it freezes. The ghost (1089) comes out at once.
fn start(me) { me.toughen(me.number(6)); me.wear(0, 1); me.wear(1, -1); me.last(me.number(8)); me.summon(1089, me.number(7), 25, 4, 0); }
fn over(me) { me.done(); }
fn tick(me) {
    if !me.every(me.number(10)) { return; }
    for foe in me.foes_round(me.number(9)) { me.afflict(foe, "freeze", [100, 0, 2000]); }
}

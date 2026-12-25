// A staff with gold runes (51326). `[int data]` from the seventh on: its health, the level of the ghost in it, how long it
// stands and how often and how long it holds everyone. The ghost (1089) comes out at once.
fn start(me) { me.toughen(me.number(6)); me.wear(0, 1); me.wear(1, -1); me.last(me.number(8)); me.summon(1089, me.number(7), 25, 4, 0); }
fn over(me) { me.done(); }
fn tick(me) {
    if !me.every(me.number(9)) { return; }
    for foe in me.foes_round(1000) { me.afflict(foe, "hold", [100, 0, me.number(10)]); }
}

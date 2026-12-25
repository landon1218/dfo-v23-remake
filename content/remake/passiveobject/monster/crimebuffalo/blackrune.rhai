// A staff with black runes (51324). `[int data]` from the seventh on: its health, the level of the ghost in it, how long it
// stands and how often it calls a skeleton, of which level, and how many there can be. The ghost (1089) comes out at once.
fn start(me) { me.toughen(me.number(6)); me.wear(0, 1); me.wear(1, -1); me.last(me.number(8)); me.summon(1089, me.number(7), 25, 4, 0); }
fn over(me) { me.done(); }
fn tick(me) {
    if !me.every(me.number(9)) { return; }
    if me.made(1000).len < me.number(11) { me.summon(1000, me.number(10), me.random(-60, 60), me.random(-20, 20), 0); }
}

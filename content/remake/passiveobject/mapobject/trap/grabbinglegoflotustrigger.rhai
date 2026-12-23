// Where Lotus grabs people with a leg (1034). `[int data]`: so many percent every three seconds while somebody is there, and
// the leg (30028).
fn start(me) { me.disarm(); }

fn tick(me) {
    if !me.every(this.soon(me, 3000)) { return; }
    let there = me.foes(68, 70, 50).filter(|f| f.is_player && !f.held);
    if there.is_empty() || !me.chance(me.number(0)) { return; }
    let f = there[0];
    me.sound("TRAP_OCTOPUS_READY");
    me.make(me.number(1), f.x - me.x + 300, f.y - me.y, 0);
}
fn over(me) { }

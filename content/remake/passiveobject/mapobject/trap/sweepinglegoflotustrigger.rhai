// Where Lotus sweeps with a leg (1032). `[int data]`: so many percent every three seconds while somebody is there, and the leg.
fn start(me) { me.disarm(); }

fn tick(me) {
    if !me.every(this.soon(me, 3000)) { return; }
    let there = me.foes(68, 70, 50).filter(|f| f.is_player);
    if there.is_empty() || !me.chance(me.number(0)) { return; }
    let from = if me.number(1) == 1072 { 600 } else { -600 };
    me.make(me.number(1), there[0].x - me.x + from, there[0].y - me.y, 0);
}
fn over(me) { }

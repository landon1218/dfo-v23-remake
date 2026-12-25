// The ghost of a rune staff (1089). It clings to whom it bites and is gone; what it leaves (51327) slows them. `[int data]`:
// nobody whose full health is that little or less is worth it.
fn buff_hit(me, foe) {
    if this.clung == true || foe.hp_max <= me.number(0) { return; }
    this.clung = true;
    me.make(51327, (foe.x - me.x) * me.ahead, foe.y - me.y, 0);
}

fn buff_tick(me) { if this.clung == true { me.perish(); } }

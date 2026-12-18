// Lightning Amulet object (24011): drops up to max_bolts thunderbolts (24013) on foes in range each interval.
fn start(me) {
    me.last(this.life);
}

fn tick(me) {
    if !me.every(this.gap) { return; }
    let n = 0;
    for foe in me.foes_round(this.radius) {
        if n >= this.max_bolts { break; }
        let dx = (foe.x - me.x) * me.ahead;
        let dy = foe.y - me.y;
        me.make(24013, dx, dy, 0, #{ percent: this.percent });
        n += 1;
    }
}

// The shot of Crossmore (22253): `[etc motion]` 0 and 1 are its other two layers.
fn start(me) {
    me.effect(0, -1);
    me.effect(1, 1);
    me.percent(this.part);
    me.stun(this.stun);
}

// Whoever is about to be hit gets more of it the nearer they stand.
fn tick(me) {
    if me.age > 80 { return; }
    let nearest = 1000.0;
    for foe in me.foes(20, this.near * 3, 50) {
        nearest = min(nearest, max(0.0, (foe.x - me.x) * me.ahead));
    }
    me.percent(this.part * (1 + this.more / 100.0 * max(0.0, 1 - nearest / this.near)));
}

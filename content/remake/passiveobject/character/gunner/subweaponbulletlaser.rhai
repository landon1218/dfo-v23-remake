// Laser Rifle beam (22017): a beginning, as many pieces as its range needs, and an end. The beginning is 150 long and
// lies behind its place, a piece is 100 long. Its box goes on for ever, so it is cut off where the end is.
fn start(me) {
    let n = if this.charged { 3 } else { 1 };
    let first = if this.charged { 3 } else { 0 };
    let far = this.range - 150;
    this.beside_barrel(me, 150 + this.near, true);
    let whole = max(0, ((far - 80) / 100.0).round().to_int());
    me.play("etc", first);
    me.reach(far);
    for i in 0..n {
        // The middle one of the charged beam is the solid one.
        let layer = if i == 1 { -1 } else { 1 };
        if i > 0 { me.effect(first + i, layer); }
        for k in 0..whole { me.effect(first + n + i, layer, k * 100, 0); }
        me.effect(first + 2 * n + i, layer, whole * 100, 0);
    }
}

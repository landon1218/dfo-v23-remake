// Cannon Ball: fires a short-range explosive energy orb (22238 -> 22239); holding charges speed, size, and damage.
// Columns: 0 base %, 1 charged %. Fixed: 0 max charge (250), 2 fly ms (250), 3-4 speeds (500/700), 6 charged blast size (150).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 17);
        me.stop();
        this.charged = 0.0;
        return;
    }
    me.play("etc", 18);
    let r = min(1.0, this.charged / max(1, me.fixed(0)));
    me.make(22238, 65, 0, 62, #{
        percent: lerp(me.info(0), me.info(1), r, 1),
        speed: lerp(me.fixed(3), me.fixed(4), r, 1),
        fly_ms: me.fixed(2),
        blast_size: if r >= 0.95 { me.fixed(6) } else { 100 },
    });
}

fn tick(me) {
    if me.stage != 0 { return; }
    this.charged += 1000.0 / 60;
    if !me.holds("skill") || this.charged >= me.fixed(0) { me.enter(1); }
}

fn over(me) { if me.stage == 1 { me.done(); } }

// X-1 Extruder: charges an energy cannon pulling enemies in, then fires a massive black energy orb (22237).
// Columns: 0 base power, 1 charged power. Fixed: 0 max charge (1000), 2 fly ms (500), 3-4 speeds (400/600), 6-7 size, 10 pull dia.
// Gunner etc motions 37 (ready), 38 (charge), 39 (shoot).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 37);
        me.stop();
        this.charged = 0.0;
        return;
    }
    if me.stage == 1 {
        me.play("etc", 38);
        me.armor("super");
        return;
    }
    me.play("etc", 39);
    let r = min(1.0, this.charged / max(1, me.fixed(0)));
    let rate = this.heavy_rate(me);
    me.make(22237, 80, 0, 55, #{
        power: lerp(me.info(0), me.info(1), r, 1) * rate,
        speed: lerp(me.fixed(3), me.fixed(4), r, 1),
        fly_ms: me.fixed(2),
        size: lerp(me.fixed(6), me.fixed(7), r, 1),
    });
    me.slide(-180, 400);
}

fn tick(me) {
    if me.stage != 1 { return; }
    this.charged += 1000.0 / 60;
    if me.every(150) {
        let pull_x = me.x + 150 * me.ahead;
        for foe in me.foes_round(me.fixed(10) / 2) {
            me.pull(foe, (pull_x - foe.x) * me.ahead * 0.35, (me.y - foe.y) * 0.35, 160);
        }
    }
    if !me.holds("skill") || this.charged >= me.fixed(0) { me.enter(2); }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); }
    else if me.stage == 1 { me.set_frame(0); }
    else { me.done(); }
}

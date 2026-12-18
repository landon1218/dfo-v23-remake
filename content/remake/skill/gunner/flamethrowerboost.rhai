// Fire Pillar (Flamethrower Boost): concentrated moving flame jet (22204) allowing slow movement while firing.
// Columns: 0 power, 1 max fire ms, 2 hit interval, 3 move speed (0.1% of walk), 4 percent. Fixed: 1 pre delay (300).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 19);
        me.stop();
        this.crusher_hit(me);
        me.last(max(120, me.fixed(1)));
        return;
    }
    me.disarm();
    me.play("etc", 20);
    let move_s = me.info(3) / 1000.0;
    me.steer(143 * move_s, 114 * move_s);
    let rate = this.heavy_rate(me);
    let dur = min(me.info(1), 2800);
    me.make(22204, 80, 0, 60, #{
        power: me.info(0) * rate,
        percent: me.info(4) * rate,
        life: dur,
        gap: max(120, me.info(2)),
    });
    me.last(dur);
}

fn tick(me) {
    if me.stage != 1 { return; }
    for f in me.made(22204) { f.shift_to(me.x + 80 * me.ahead, me.y); }
    if me.age > 450 && !me.holds("skill") {
        for f in me.made(22204) { f.fade(0); }
        me.done();
    }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}

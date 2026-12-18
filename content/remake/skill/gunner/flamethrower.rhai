// M-3 Flamethrower: sprays a torrent of fire (22201) ahead while the skill key is held.
// Columns: 0 flat power, 1 max duration, 2 hit interval, 3 hit delay %, 4 percent. Fixed: 1 pre delay (400).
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
    let rate = this.heavy_rate(me);
    me.make(22201, 75, 0, 60, #{
        power: me.info(0) * rate,
        percent: me.info(4) * rate,
        life: min(me.info(1), 2200),
        gap: max(120, me.info(2)),
    });
    me.last(min(me.info(1), 2200));
}

fn tick(me) {
    if me.stage == 1 && me.age > 450 && !me.holds("skill") {
        for f in me.made(22201) { f.fade(0); }
        me.done();
    }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}

// Satellite Beam (Launcher Awakening): summons an orbital laser array (22211) that tracks enemies and rains light beams.
// Columns: 0 initial power, 1 multi-hit power, 2 duration ms. Fixed: 0 pre delay, 1 post delay, 2 hit interval (300).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 34);
        me.stop();
        me.last(max(200, me.fixed(0)));
        return;
    }
    let rate = this.heavy_rate(me);
    me.make(22211, 200, 0, 0, #{
        init_power: me.info(0) * rate,
        tick_power: me.info(1) * rate,
        life: me.info(2),
        gap: max(150, me.fixed(2)),
    });
    me.last(me.fixed(1));
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}

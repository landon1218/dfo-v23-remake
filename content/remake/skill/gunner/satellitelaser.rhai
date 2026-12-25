// Satellite Beam (Launcher Awakening): summons an orbital laser array (22211) that tracks enemies and rains light beams.
// Columns: 0 power when it comes down, 1 of each blow after that, 2 how long it stays. Fixed: 0 and 1 rest before and
// after, 2 ms between blows, 3 how many beams, 4 how long the warning shows before, 5 and 6 how fast it goes after enemies, 7
// and 8 how fast the keys move the place while it is only a warning.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 34);
        me.sound("GN_SATELLITE_BEAM");
        me.sound("SATELLITE_CALL");
        me.stop();
        me.effect("satelaser/cast1", 1);
        me.effect("satelaser/cast2", 1);
        me.last(max(200, me.fixed(0)));
        return;
    }
    let rate = this.heavy_rate(me);
    me.make(22211, 200, 0, 0, #{
        init_power: me.info(0) * rate,
        tick_power: me.info(1) * rate,
        life: me.info(2),
        gap: max(150, me.fixed(2)),
        beams: me.fixed(3), warning: me.fixed(4), vx: me.fixed(5), vy: me.fixed(6), aim_x: me.fixed(7), aim_y: me.fixed(8),
    });
    me.last(me.fixed(1));
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}

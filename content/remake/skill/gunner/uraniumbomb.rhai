// Quantum Bomb (Uranium Bomb): calls down a heavy bomb (22206) from the sky that triggers a huge light shock blast (22208).
// Columns: 0 blast power, 1-4 lightning (chance 0.1%, lv, ms, dmg), 5 blast range, 6 missile body power.
// Fixed: 0 post delay (600), 1 drop height (400), 2 pre delay (600).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 34);
        me.stop();
        me.last(max(150, me.fixed(2) * 0.5));
        return;
    }
    let rate = this.heavy_rate(me);
    let x = 180 + me.way_x * me.ahead * 120;
    me.make(22206, x, me.way_y * 60, me.fixed(1), #{
        body_power: me.info(6) * rate,
        blast_power: me.info(0) * rate,
        lightning: [me.info(1) / 10, me.info(2), me.info(3), me.info(4)],
    });
    me.last(me.fixed(0));
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}

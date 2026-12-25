// Quantum Bomb: a bomb falls from the sky (22206) where he says with the keys, and bursts.
// Columns: 0 power of the burst, 1 to 4 lightning (chance 0.1%, level, ms, damage), 5 how wide, 6 power of the bomb itself.
// Fixed: 0 rest after, 1 from how high it comes, 2 rest before, 3 how far ahead its place is at first, 4 and 5 how fast the
// keys move that.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 34);
        this.voice(me, "R_GN_URANIUM", "R_FG_BIGBOMB");
        me.stop();
        this.at = [me.fixed(3) * 1.0, 0.0];
        me.last(max(150, me.fixed(2)));
        return;
    }
    let rate = this.heavy_rate(me);
    // It comes down at a slant of 45 degrees.
    me.make(22206, this.at[0] - me.fixed(1), this.at[1], me.fixed(1), #{
        power: me.info(6) * rate,
        blast_power: me.info(0) * rate,
        wide: me.info(5),
        lightning: [me.info(1) / 10, me.info(2), me.info(3), me.info(4)],
    });
    me.last(me.fixed(0));
}

fn tick(me) {
    if me.stage != 0 { return; }
    this.at[0] += me.way_x * me.ahead * me.fixed(4) / 60.0;
    this.at[1] += me.way_y * me.fixed(5) / 60.0;
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}

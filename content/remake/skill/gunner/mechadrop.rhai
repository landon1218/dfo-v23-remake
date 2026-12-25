// Mech Drop: a ship passes (22223) and rains Land Runners that go off where they come down (22227); a few of them are of a
// rarer kind and run about first (60014 to 60017).
// Columns: 0 and 1 how wide and deep, 2 how many in all, 3 how many of them rare, 4 level of the robots, 5 and 6 percent and
// size of an ordinary burst, 7 and 8 of a red one, 9 to 12 butting (percent, stun), 13 and 14 health and mana. Fixed: 0 to 3
// weights of the rare kinds, 4 for how long a red one runs, 5 how often one butts, 6 and 7 how they fall, 8 ms between two
// rows, 9 how many are in a row, 10 rest after.
fn start(me) {
    if !this.spell(me, me.fixed(10)) { return me.sound("R_DROPSHIP_RADIO"); }
    let rows = max(1, (me.info(2) / max(1, me.fixed(9))).ceiling().to_int());
    // The ship begins before the place, as they fall ahead.
    me.make(22223, -140, 0, 0, #{
        wide: me.info(0), deep: me.info(1),
        count: me.info(2), rare: me.info(3), lv: me.info(4),
        part: me.info(5), blast_size: me.info(6),
        weights: [me.fixed(0), me.fixed(1), me.fixed(2), me.fixed(3)],
        vx: me.fixed(6), vz: me.fixed(7), gap: me.fixed(8), abreast: me.fixed(9), rows: rows,
    });
}

fn over(me) { this.after_spell(me); }

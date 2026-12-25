// Enhanced Magic Missile: a missile (23043) that finds its way to an enemy and leaps on from one to the next, weaker each
// time: once if the brew fails, 7 times if it is a success, 10 if it is a great one, which also electrifies.
// Columns: 0-1 percent and flat damage, 2-3 the same of a great success, 4-7 its electrocution: chance in 0.1%, level, ms,
// damage. Fixed: 6 rest after, 7-9 how many blows, 10-12 where the first enemy is looked for: across, from, to, 13 how
// far the next one may be, 14 how high an enemy may be, 15 how far one that moves is followed, 16-25 percent of each blow.
fn start(me) {
    if !this.cast(me, 0, 3, 0, 0, me.fixed(6)) { return me.sound("WZ_ENHANCED_MISSILE"); }
    me.sound("MAGIC_MISSILE");
    let roll = this.witch_roll(me, "friendlyfluorescent");
    this.outcome(me, roll);
    let chain = me.fixed(13);
    if me.level_of("friendlyfluorescent") > 0 { chain += me.info_of("friendlyfluorescent", 3); }
    let shares = [];
    for n in 0..me.fixed(7 + roll).to_int() { shares.push(me.fixed(16 + min(n, 9))); }
    me.make(23043, 44, 0, 60, #{
        shares: shares, chain: chain, wide: me.fixed(10) / 2, far: me.fixed(12) - 44, high: me.fixed(14),
        worth: me.info(if roll == 2 { 2 } else { 0 }), more: me.info(if roll == 2 { 3 } else { 1 }),
        lightning: if roll == 2 { [me.info(4) / 10, me.info(5), me.info(6), me.info(7)] } else { () },
    });
}

fn over(me) { this.after_cast(me); }

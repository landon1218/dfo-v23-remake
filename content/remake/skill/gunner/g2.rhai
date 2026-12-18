// G-2 Rolling Thunder: transforms G-1/G-3 into 3 revolving electric orbs (22250); pressing again fires electromagnetic blast!
// Columns: 0 contact %, 1 blast %. Fixed: 0 rest, 3 orbit ms (1000), 4 orbit diameter (100).
const USE = ["again"];

fn start(me) {
    let existing = me.made(22250);
    if existing.len > 0 {
        for orb in existing { orb.remember("fire", 1); }
        return me.done();
    }
    if !this.spell(me, me.fixed(0)) { return; }
    let bonus = 1.0;
    if me.level_of("g1") > 0 { bonus += me.info_of("g1", 3) / 100.0; }
    if me.level_of("g3") > 0 { bonus += me.info_of("g3", 3) / 100.0; }
    for id in [22247, 22252] {
        for old in me.made(id) { old.fade(0); }
    }
    let life = if me.level_of("g1") > 0 { me.info_of("g1", 1) + me.fixed(2) } else { 30000 };
    for i in 0..3 {
        me.make(22250, 35, 0, 65, #{
            percent: me.info(0) * bonus,
            blast: me.info(1) * bonus,
            life: life,
            phase: i * 120.0,
        });
    }
}

fn over(me) { this.after_spell(me); }

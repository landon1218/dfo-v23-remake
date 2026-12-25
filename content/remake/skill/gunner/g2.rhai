// G-2 Rolling Thunder: the machine of G-1 comes apart into three that circle him (22250). Once charged they hurt whoever
// they touch, and using the skill again sends off a spark, after which they charge anew.
// Columns: 0 percent of a touch, 1 of the spark, 2 and 3 how much stronger G-1 and G-3 are. Fixed: 0 rest after, 1 time to
// charge, 2 how much longer for turning, 3 ms for one round, 4 how wide it is.
const USE = ["again"];

fn start(me) {
    let there = me.made(22250);
    if me.stage == 0 && !there.is_empty() {
        let ready = false;
        for one in there {
            if one.recall("charged") > 0 { one.remember("fire", 1); ready = true; }
        }
        if ready { this.voice(me, "GN_G2", "FG_G2"); }
        return me.done();
    }
    if !this.spell(me, me.fixed(0)) { return this.voice(me, "GN_G2", "FG_G2"); }
    me.sound("GN_GTRANSFORM");
    let stronger = (100 + me.info_of("g1", 3) + me.info_of("g3", 3)) / 100.0;
    let life = this.machine_left(me);
    // Whether it can be had without a G-1 is not known; here it then lasts as long as one.
    life = if life > 0 { life + me.fixed(2) } else if me.level_of("g1") > 0 { me.info_of("g1", 1) } else { 30000 };
    for i in 0..3 {
        me.make(22250, 0, 0, 65, #{
            part: me.info(0) * stronger,
            blast: me.info(1) * stronger,
            life: life, charge: me.fixed(1), round: me.fixed(3), wide: me.fixed(4),
            phase: i * 120.0,
        });
    }
}

fn over(me) { this.after_spell(me); }

// Acid Rain (Acid Cloud): summons a rain cloud (23041) that pours acid rain (weakening physical atk/def & water res)
// and drops lightning bolts (23042) on great success!
// Columns: 0 duration, 1 thunder power, 2/3/4 fail/ok/great rain power, 5 debuff ms, 6 patk-, 7 pdef-, 8 water res-.
// Fixed: 6 rest, 7-9 cloud x/y/z (100,0,200), 12 thunder interval (1000), 13 rain interval (500).
fn start(me) {
    if !this.cast(me, 1, 1, 0, 0, me.fixed(6)) { return; }
    let roll = this.witch_roll(me, "friendlyjackfrost");
    let life = me.info(0) + if me.level_of("friendlyjackfrost") > 0 { me.info_of("friendlyjackfrost", 4) } else { 0 };
    me.make(23041, me.fixed(7), me.fixed(8), me.fixed(9), #{
        roll: roll,
        life: life,
        rain: me.info(2 + roll),
        bolt: me.info(1),
        rain_gap: me.fixed(13),
        bolt_gap: me.fixed(12),
        debuff_ms: me.info(5),
        patk_down: me.info(6),
        pdef_down: me.info(7),
        wres_down: me.info(8),
    });
}

fn over(me) { this.after_cast(me); }

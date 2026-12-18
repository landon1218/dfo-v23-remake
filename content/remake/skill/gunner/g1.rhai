// G-1 Corona: activates a floating plasma drone (22247) following the Mechanic and firing plasma shots (22248).
// Transforming from G-2 or G-3 extends duration and benefits from G-2/G-3 synergy bonuses.
// Columns: 0 bullet %, 1 duration ms, 2 hit stun %. Fixed: 0 rest, 2 transform bonus ms, 4 fire cd (600).
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return; }
    let bonus = 1.0;
    if me.level_of("g2") > 0 { bonus += me.info_of("g2", 2) / 100.0; }
    if me.level_of("g3") > 0 { bonus += me.info_of("g3", 2) / 100.0; }
    for id in [22247, 22250, 22252] {
        for old in me.made(id) { old.fade(0); }
    }
    me.make(22247, -25, 0, 95, #{
        percent: me.info(0) * bonus,
        life: me.info(1),
        gap: max(300, me.fixed(4)),
    });
}

fn over(me) { this.after_spell(me); }

// G-3 Raptor: transforms G-1/G-2 into hovering Raptor drones (22252) that lock onto enemies and fire continuous laser beams.
// Columns: 0 beam %, 1 HP. Fixed: 0 rest, 1 hit gap (500), 2 transform bonus ms, 4 range (800).
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return; }
    let bonus = 1.0;
    if me.level_of("g1") > 0 { bonus += me.info_of("g1", 4) / 100.0; }
    if me.level_of("g2") > 0 { bonus += me.info_of("g2", 3) / 100.0; }
    for id in [22247, 22250, 22252] {
        for old in me.made(id) { old.fade(0); }
    }
    let life = if me.level_of("g1") > 0 { me.info_of("g1", 1) + me.fixed(2) } else { 30000 };
    for i in 0..2 {
        me.make(22252, (i - 0.5) * 35, 0, 110, #{
            percent: me.info(0) * bonus,
            life: life,
            gap: max(250, me.fixed(1)),
            range: me.fixed(4) / 2,
            slot: i,
        });
    }
}

fn over(me) { this.after_spell(me); }

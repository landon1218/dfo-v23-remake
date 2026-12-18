// Spiral Nen: a ball of Nen that circles the fighter, striking whoever comes near and hardening her body. Up to four of
// them; each makes Suplex Thunder and Energy Shield stronger. Columns: 0 percent, 1 how long, 2 most hits, 3 physical
// defense. Fixed: 0 time between hits, 1 rest after, 2 most balls.
fn start(me) {
    if !this.spell(me, me.fixed(1)) { return; }
    let balls = me.made(21007);
    if balls.len >= me.fixed(2) { balls[0].done(); }
    this.side = me.recall("spiral side") == 0;
    me.remember("spiral side", if this.side { 1 } else { 0 });
    me.make(21007, 0, 0, 50, #{
        percent: me.info(0), hits: me.info(2), every: me.fixed(0), side: this.side, life: me.info(1),
    });
    me.boost("spiral nen", me.info(1), #{ equipment_physical_defense: me.info(3) });
    me.sound("FT_SPIRAL_NEN");
    me.sound("BUFF_SPIRAL_NEN");
}

fn over(me) { this.after_spell(me); }

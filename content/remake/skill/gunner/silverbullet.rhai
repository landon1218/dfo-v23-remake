// Silver Bullet: loads light bullets dealing bonus damage (especially against undead).
// Columns: 0 bullet count, 1 bonus %, 2 undead bonus %.
fn start(me) {
    if !this.spell(me, max(100, me.fixed(0))) { return; }
    let extra = if me.level_of("increasebulletbuffcount") > 0 { me.info_of("increasebulletbuffcount", 0) } else { 0 };
    me.remember("bullet_kind", 3);
    me.remember("bullet_left", me.info(0) + extra);
}

fn over(me) { this.after_spell(me); }

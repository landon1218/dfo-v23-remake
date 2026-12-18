// Freezing Bullet: loads water bullets with a chance to freeze on hit. Cartridge Expansion adds extra shots.
// Columns: 0 bullet count, 1 freeze lv, 2 freeze chance (0.1%), 3 bonus %, 4 freeze ms.
fn start(me) {
    if !this.spell(me, max(100, me.fixed(0))) { return; }
    let extra = if me.level_of("increasebulletbuffcount") > 0 { me.info_of("increasebulletbuffcount", 0) } else { 0 };
    me.remember("bullet_kind", 2);
    me.remember("bullet_left", me.info(0) + extra);
}

fn over(me) { this.after_spell(me); }

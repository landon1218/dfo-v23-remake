// Blazing Bullet: loads fire bullets (exploding into 22213 on hit). Cartridge Expansion adds extra shots.
// Columns: 0 bullet count, 1 explosion %, 2 bonus vs plant/insect/building %. Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, max(100, me.fixed(0))) { return; }
    let extra = if me.level_of("increasebulletbuffcount") > 0 { me.info_of("increasebulletbuffcount", 0) } else { 0 };
    me.remember("bullet_kind", 1);
    me.remember("bullet_left", me.info(0) + extra);
}

fn over(me) { this.after_spell(me); }

// Immobility Booster: whom bullets strike reels for longer (`bullet` in common.rhai).
// Columns: 0 by how many percent, 1 for how long. Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, max(100, me.fixed(0))) { return this.voice(me, "GN_NSHOT", "FG_NSHOT"); }
    me.sound("BUFF_TAKE");
    for one in this.comrades(me) {
        one.remember("bullet_stun", me.info(0));
        one.boost("improvehitdelay", me.info(1), #{});
    }
    me.linger(me.info(1));
}

fn over(me) { this.after_spell(me); }

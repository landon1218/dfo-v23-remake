// Pierce Booster: bullets go through enemies more easily for a while (`bullet` in common.rhai).
// Columns: 0 by how much, 1 for how long. Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, max(100, me.fixed(0))) { return this.voice(me, "GN_METALJACKET", "FG_METALJACKET"); }
    me.sound("BUFF_TAKE");
    for one in this.comrades(me) {
        one.remember("bullet_pierce", me.info(0));
        one.boost("improvepiercing", me.info(1), #{});
    }
    me.linger(me.info(1));
}

fn over(me) { this.after_spell(me); }

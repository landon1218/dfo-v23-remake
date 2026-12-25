// Steep Slide: empowers dash attacks (slide) to launch enemies upward for its duration.
// Columns: 0 duration ms, 1 lift power.
fn start(me) {
    if !this.spell(me, 200) { return this.voice(me, "R_GN_SLIDING", "FG_HIGH_SLIDING"); }
    me.sound("BUFF_TAKE");
    me.linger(me.info(0));
}

fn buff_hit(me, foe) {
    if me.doing("dash attack") {
        me.throw_off(foe, 120, me.info(1));
    }
}

fn over(me) { this.after_spell(me); }

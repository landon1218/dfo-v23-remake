// Doppelganger: images of her in a ring about her that draw enemies off and knock down those who touch them.
// Columns: 0 how many, 1 how long, 2 how far. Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("FT_KENSIN"); }
    this.images(me, 60001, me.info(0), me.info(1), me.info(2));
    me.linger(me.info(1) + 500);
}

fn over(me) { this.after_spell(me); }
fn buff_tick(me) { this.tend_images(me, 60001, me.info(1), false); }

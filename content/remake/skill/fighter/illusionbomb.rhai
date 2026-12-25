// Doppelganger Blast: images like Doppelganger's that burst of Light when they touch an enemy. Columns: 0 the burst's
// damage. Fixed: 0 the burst's size in percent, 1 rest after. How many, how long and how far come from Doppelganger.
fn start(me) {
    if !this.spell(me, me.fixed(1)) { return me.sound("FT_KENSIN"); }
    let ms = me.info_of("kensin", 1);
    this.images(me, 60040, me.info_of("kensin", 0), ms, me.info_of("kensin", 2));
    me.linger(ms + 500);
}

fn over(me) { this.after_spell(me); }
fn buff_tick(me) { this.tend_images(me, 60040, me.info_of("kensin", 1), true); }

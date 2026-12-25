// Muscle Shift: for a while any skill may follow another, so many times. Columns: 0 how many, 1 how long.
fn start(me) {
    if !this.spell(me, 300) { return; }
    me.remember("muscle shift", me.info(0));
    me.boost("muscle shift", me.info(1), #{});
    me.effect("muscleshift", 1);
    me.sound("FT_SHIFT_MODE");
    me.sound("BUFF_TAKE");
}

fn over(me) { this.after_spell(me); }

// Hired Summon: Hellflower Aukuso.
fn ready(me) { this.su_ready(me) }

fn start(me) {
    if !this.su_cast(me) { return me.sound("WZ_INVOKE_AUXO"); }
    this.su_summon(me);
}

fn over(me) { this.after_spell(me); }

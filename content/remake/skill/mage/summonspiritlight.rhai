// Spirit Summon: Wisp (Light).
fn ready(me) { this.su_ready(me) }

fn start(me) {
    if !this.su_cast(me) { return me.sound("WZ_SUMMON_WISP"); }
    this.su_summon(me);
    me.sound("SUMMON_WISP");
}

fn over(me) { this.after_spell(me); }

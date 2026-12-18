// Spirit Summon: Stalker (Shadow).
fn ready(me) { this.su_ready(me) }

fn start(me) {
    if !this.su_cast(me) { return me.sound("WZ_SUMMON_STALKER"); }
    this.su_summon(me);
    me.sound("SUMMON_STALKER");
}

fn over(me) { this.after_spell(me); }

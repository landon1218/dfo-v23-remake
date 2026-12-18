// Spirit Summon: Ador. Calls fire spirits; see the summoners' part of common.rhai for the columns.
fn ready(me) { this.su_ready(me) }

fn start(me) {
    if !this.su_cast(me) { return me.sound("WZ_SUMMON_ADOR"); }
    this.su_summon(me);
    me.sound("SUMMON_ADOR");
}

fn over(me) { this.after_spell(me); }

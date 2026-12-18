// Spirit Summon: Naias (Water). See mage/common.rhai for the shared summon layout.
fn ready(me) { this.su_ready(me) }

fn start(me) {
    if !this.su_cast(me) { return me.sound("WZ_SUMMON_NIAS"); }
    this.su_summon(me);
}

fn over(me) { this.after_spell(me); }

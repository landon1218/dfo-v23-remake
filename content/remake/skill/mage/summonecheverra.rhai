// Spirit King Echeverria (sacrifices higher spirits per static data 8).
fn ready(me) { this.su_ready(me) }

fn start(me) {
    if !this.su_cast(me) { return me.sound("WZ_INVOKE_ECHEVERRA"); }
    this.su_summon(me);
}

fn over(me) { this.after_spell(me); }

// Indomitable Spirit: blows may fail to interrupt a spell that is being cast.
fn start(me) {
    if !this.spell(me, 300) { return; }
    me.boost("indomitable spirit", me.info(1), #{ firm_casting: me.info(0) / 10 });
}

fn over(me) { this.after_spell(me); }

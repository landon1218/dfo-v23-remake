// Leap: everyone near jumps higher for a while.
fn start(me) {
    if !this.spell(me, 300) { return me.sound("JUMP_POWER_UP"); }
    me.boost("leap", me.info(0), #{ jump_power: me.fixed(0) });
}

fn over(me) { this.after_spell(me); }

// Diehard: life comes back over a few seconds, and blows do less.
fn start(me) {
    if !this.spell(me, me.fixed(1)) { return me.sound("SM_SUPERARMOR"); }
    me.sound("BUFF_SUPERARMOR");
    me.effect("pinchhpregen1", 1);
    me.effect("pinchhpregen2", 2);
    me.linger(me.info(1));
    me.boost("diehard", me.info(4), #{ equipment_physical_defense: me.info(2), hit_recovery: me.info(3) });
}

fn over(me) { this.after_spell(me); }
fn buff_tick(me) { if me.every(500) { me.heal(me.info(0) * 500 / me.info(1)); } }

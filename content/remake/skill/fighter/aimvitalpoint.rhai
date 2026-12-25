// Fatal Aim: blows find the weak spots. Columns: 0 physical critical chance in 0.1%, 1 how long, 2 fewer misses in 0.1%.
fn start(me) {
    if !this.spell(me, 300) { return; }
    me.boost("fatal aim", me.info(1), #{ physical_critical_hit: me.info(0) / 10, hit_rate: me.info(2) });
    me.effect("aimvitalpoint", 1);
    me.effect("aimvitalpointdust", -1);
    me.sound("FT_FATAL_SPOT");
    me.sound("BUFF_FATAL_POINT");
}

fn over(me) { this.after_spell(me); }

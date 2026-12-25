// Aerial Fire: increases airborne shot count and aerial shot damage for its duration.
// Columns: 0 duration ms, 1 damage bonus %, 2-6 extra jump shots by weapon.
fn start(me) {
    if !this.spell(me, 200) { return this.voice(me, "GN_AIRSHOT", "FG_SKYSHOT"); }
    me.sound("BUFF_TAKE");
    me.effect(this.own(me, "stayonjumpshoot", "stayonjumpshootat"), 1);
    me.linger(me.info(0));
}

fn buff_start(me) {
    let w = if me.weapon >= 0 && me.weapon <= 4 { me.weapon.to_int() } else { 0 };
    me.boost("stayonjumpshoot", me.info(0), #{ jump_shots: me.info(2 + w) });
}

fn buff_end(me) { me.unboost("stayonjumpshoot"); }
fn over(me) { this.after_spell(me); }

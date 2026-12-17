// Ghost Step: quicker, and fading from sight for a moment.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("SM_KEIGA"); }
    me.boost("ghost step", me.info(0), #{ move_speed: me.info(2) });
    me.invincible(me.info(1));
    me.tint([255, 255, 255, 90], me.fixed(1), me.info(1));
    me.sound("KEIGA_ATK");
}

fn over(me) { this.after_spell(me); }

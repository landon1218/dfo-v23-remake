// Death by Revolver: increases critical damage with Revolvers for its duration (applied in gunner/common.rhai).
// Columns: 0 duration ms, 1 extra critical damage %.
fn start(me) {
    if !this.spell(me, 200) { return this.voice(me, "GN_DB_REVOLVER", "R_FG_DB_REVOLVER"); }
    me.sound("DEATH_BUFF");
    me.effect("revolvercriticaldamageup", 1);
    me.effect("revolvercriticaldamageup/revolver_critical_damage_up1", 1);
    me.effect("revolvercriticaldamageup/revolver_critical_damage_up2", 1);
    me.linger(me.info(0));
}

fn over(me) { this.after_spell(me); }

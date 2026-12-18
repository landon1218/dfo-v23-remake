// Hired Summon: Conqueror Kasijas (Awakening, monster 60024). Consumes a share of HP on cast and knocks down nearby foes.
// Columns: 0 level, 1 count, 2 max, 3 duration, 4 HP cost %.
fn ready(me) { this.su_ready(me) }

fn start(me) {
    if !this.su_cast(me) {
        me.sound("WZ_CASILLAS");
        return;
    }
    me.bleed(me.hp_max * me.info(4) / 100.0);
    this.su_summon(me);
    me.shake(10, 400);
    for foe in me.foes_round(260) { me.throw_off(foe, 180, 220); }
}

fn over(me) { this.after_spell(me); }

// Overdrive: a stronger weapon that wears out faster.
fn start(me) {
    if !this.spell(me, 300) { return me.sound("SM_OVERDRIVE"); }
    me.sound("BUFF_OVERDRIVE");
    me.boost("overdrive", me.info(0), #{
        equipment_physical_attack: me.info(2), physical_critical_hit: me.info(3) / 10, weapon_wear: me.info(1),
    });
}

fn over(me) { this.after_spell(me); }

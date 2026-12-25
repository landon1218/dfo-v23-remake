// Derange: much stronger, and much more easily hurt.
fn start(me) {
    if !this.spell(me, 300) { return me.sound("SM_CONGESTION"); }
    me.sound("BUFF_CONGESTION");
    me.boost("derange", me.info(0), #{
        strength: me.info(1), equipment_physical_defense: this.share(-me.info(2)), equipment_magical_defense: this.share(-me.info(3)),
        intelligence: -me.info(4), move_speed: me.info(5), attack_speed: me.info(6), all_activestatus_resistance: me.info(7),
    });
}

fn over(me) { this.after_spell(me); }

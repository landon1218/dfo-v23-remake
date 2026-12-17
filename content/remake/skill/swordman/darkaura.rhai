// Fear of Darkness: enemies near stand the dark badly and grow slow.
fn buff_tick(me) {
    if !me.every(300) { return; }
    for foe in me.foes_round(me.fixed(0) / 2) {
        foe.boost("fear of darkness", 500, #{ dark_resistance: -me.info(0), attack_speed: -me.info(1) });
    }
}

// Taunt: enemies near turn on her; it may take, and they resist bad states worse. Columns: 0 how long, 1 how wide,
// 2 chance in 0.1%, 3-5 confusion chance, level and time, 7 less mana in percent, 8 resistance to bad states lower.
fn start(me) {
    if !this.spell(me, 300) {
        me.effect("provocation1", 1);
        return me.sound("R_FT_PROVOCATION");
    }
    me.effect("provocation2", 1);
    me.effect("provocation3", 2);
    let wide = me.info(1);
    for foe in me.foes(wide / 2, wide / 2, wide / 4) {
        if !me.chance(me.info(2) / 10) { continue; }
        me.provoke(foe, 1000000);
        foe.effect("character/fighter/effect/animation/provocationed", 1, 0, foe.height + 30);
        foe.boost("taunted", me.info(0), #{ all_active_status_resistance: -me.info(8) });
        if me.info(3) > 0 { me.afflict(foe, "confuse", [me.info(3), me.info(4), me.info(5)]); }
        if me.info(7) > 0 { foe.drain_mp(foe.mp * me.info(7) / 100); }
    }
}

fn over(me) { this.after_spell(me); }

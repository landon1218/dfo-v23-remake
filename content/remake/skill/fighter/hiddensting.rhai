// Hidden Stinger: a needle that makes enemies bleed and reel longer. Columns: 0 damage, 1 how long they reel longer,
// 2 bleeding chance in 0.1%, 3 bleeding time, 4 damage, 5 level. Fixed: 0 less hit recovery, 1-3 shares of the time
// on named, bosses and people in percent.
fn start(me) {
    me.play("etc", 36);
    me.strike(23);
    me.power(me.info(0));
    me.status("bleeding", [me.info(2) / 10, me.info(5), me.info(3), me.info(4)]);
    me.effect("hiddenstingpin", 1);
    me.sound("FT_HIDDEN_STING");
    me.sound("HS_ATK");
}

fn hit(me, foe) {
    me.sound("HS_HIT");
    foe.effect("character/fighter/effect/animation/hiddenstingdrop", 2);
    let share = switch foe.rank { 2 => me.fixed(1), 3 => me.fixed(2), _ => if foe.is_player { me.fixed(3) } else { 100 } };
    foe.boost("hidden stinger", me.info(1) * share / 100, #{ hit_recovery: me.fixed(0) });
}

// Western Fire (Turning Shoot): spins around and fires an empowered Headshot behind the Ranger.
// Columns: 0 multiplier % of Headshot damage.
const USE = ["attack"];

fn start(me) {
    me.turn_round();
    me.effect("turningshootbody", 1);
    this.voice(me, "GN_WESTERN_FIRE", "R_FG_HSHOT");
    let base = if me.level_of("headshot") > 0 { me.info_of("headshot", 0) } else { 500 };
    let crit = if me.level_of("headshot") > 0 { me.info_of("headshot", 2) / 10 } else { 10 };
    let pierce = if me.level_of("headshot") > 0 { me.info_of("headshot", 3) } else { 10 };
    this.one_shot(me, #{
        percent: base * me.info(0) / 100,
        critical: crit,
        pierce: pierce,
        sudden: 5,
    }, 300, 1.15);
}

fn tick(me) {
    if this.one_shot_tick(me) { me.scene("turningshoot", me.gun("level ahead"), 0, me.gun("level up")); }
}
fn over(me) { this.one_shot_over(me); }

// Western Fire (Turning Shoot): spins around and fires an empowered Headshot behind the Ranger.
// Columns: 0 multiplier % of Headshot damage.
const USE = ["attack"];

fn start(me) {
    me.turn_round();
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

fn tick(me) { this.one_shot_tick(me); }
fn over(me) { this.one_shot_over(me); }

// Enhanced Magic Missile: launches a homing chain missile (23043) that bounces between enemies (1 fail / 7 ok / 10 great),
// inflicting electrocution on great success.
// Columns: 0 ok %, 1 ok +, 2 great %, 3 great +, 4-7 great lightning (chance 0.1%, lv, ms, dmg).
// Fixed: 6 rest, 7-9 fail/ok/great bounce counts, 13 chain range.
fn start(me) {
    if !this.cast(me, 0, 3, 0, 0, me.fixed(6)) { return; }
    let roll = this.witch_roll(me, "friendlyfluorescent");
    let bounces = me.fixed(7 + roll).to_int();
    let chain = me.fixed(13) + if me.level_of("friendlyfluorescent") > 0 { me.info_of("friendlyfluorescent", 3) } else { 0 };
    me.make(23043, 44, 0, 60, #{
        roll: roll,
        bounces: bounces,
        chain: chain,
        percent: if roll == 2 { me.info(2) } else { me.info(0) },
        plus: if roll == 2 { me.info(3) } else { me.info(1) },
        lightning: if roll == 2 { [me.info(4) / 10, me.info(5), me.info(6), me.info(7)] } else { () },
    });
}

fn over(me) { this.after_cast(me); }

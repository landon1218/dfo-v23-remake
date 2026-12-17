// Secret Slayer Technique: after the third blow, a series of blows that differs with the weapon.
const USE = ["attack", "not standing"];

fn ready(me) { me.doing("attack") && me.frame >= 2 }

// Of each weapon: the first motion, the first attack and how many blows.
fn series(me) {
    switch me.weapon {
        1 => [31, 30, 4],
        2 => [35, 34, 3],
        3 => [38, 37, 2],
        5 => [40, 39, 3],
        _ => [28, 27, 3],
    }
}

fn start(me) {
    let own = series(me);
    let n = me.stage;
    me.turn();
    me.play("etc", own[0] + n);
    me.strike(own[1] + n);
    me.slide(120, 400);
    me.weapon_sound(0);
    if n + 1 == own[2] {
        switch me.weapon {
            0 => me.effect("weaponcombo/short", 1),
            1 => me.effect("weaponcombo/blade", 1),
            2 => me.effect("weaponcombo/blunt", 1),
            3 => me.effect("weaponcombo/heavy", -1),
            5 => me.effect("weaponcombo/light", 4),
        }
    }
    if me.weapon == 5 {
        for i in 1..=6 { me.effect("weaponcombo/light" + (n + 1) + "-" + i, if i <= 3 { i - 4 } else { i - 3 }); }
    }
    if me.weapon == 3 { me.armor("super"); }
}

fn tick(me) {
    let own = series(me);
    if me.stage + 1 < own[2] && me.frame >= 2 && (me.pressed("skill") || me.pressed("attack")) { me.enter(me.stage + 1); }
}

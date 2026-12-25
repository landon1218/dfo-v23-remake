// Kihop Low Kick: a stamp that draws enemies near, more strongly the faster the key is struck, slowing their blows;
// then a kick of great strength. Columns: 0 damage, 1 how wide it draws, 2 and 3 how fast across and in depth,
// 4 slower blows in 0.1%. Fixed: 0 longest drawing, 1 key strokes a second for the fastest, 2 fastest in percent,
// 3 highest it draws, 4 how wide the slowing reaches, 5-7 the slowing on named, bosses and people in percent.
fn start(me) {
    me.armor("super");
    switch me.stage {
        0 => { me.play("etc", 28); }
        1 => {
            me.play("etc", 29);
            me.last(me.fixed(0));
            this.strokes = 0;
            this.time = 0;
            for i in 1..=4 { me.effect("strongestlowkick/ready" + i, if i % 2 == 0 { -2 } else { 1 }); }
            me.wear("strongestlowkick/charge4", 3, me.tuned("slk x offset"), 0);
            me.effect("strongestlowkick/charge1", 2, me.tuned("slk x offset"), -40);
            for i in 1..=3 { me.effect("strongestlowkick/charge2-" + i, 3 + i, me.tuned("slk x offset"), 0); }
            me.effect("strongestlowkick/charge3", 7, me.tuned("slk x offset"), 0);
            me.sound("STRONG_LOWKICK_LOOP");
        }
        _ => {
            me.play("etc", 30);
            me.drop("strongestlowkick/charge4");
            me.strike(20);
            me.power(me.info(0));
            me.effect("strongestlowkick/kick", 1);
            me.sound("STRONG_LOWKICK_SWING");
        }
    }
}

fn frame(me, n) {
    if me.stage == 0 && n == 2 {
        me.shake(3, 100);
        // The shout itself hardly hurts, but whoever stands near falls.
        me.make(21022, 0, 0, 0, #{ power: 1 });
        for i in 1..=3 { me.effect("strongestlowkick/stamp" + i, if i == 3 { 1 } else { -i }); }
    }
}

fn tick(me) {
    if me.stage != 1 { return; }
    this.time += 1000 / 60;
    if me.pressed("skill") { this.strokes += 1; }
    if me.pressed("attack") { return me.enter(2); }
    let rate = min(1.0, this.strokes / max(1.0, this.time / 1000) / me.fixed(1));
    let faster = 1 + (me.fixed(2) / 100.0 - 1) * rate;
    let at = me.x + me.tuned("slk x offset") * me.ahead;
    let wide = me.info(1);
    for foe in me.foes(wide / 2, wide / 2, wide / 4) {
        if foe.z > me.fixed(3) { continue; }
        let x = if foe.x < at { me.info(2) } else { -me.info(2) };
        let y = if foe.y < me.y { me.info(3) } else { -me.info(3) };
        me.pull(foe, x * faster * me.ahead, y * faster, 100);
        if abs(foe.x - at) <= me.fixed(4) / 2 {
            let share = switch foe.rank { 2 => me.fixed(5), 3 => me.fixed(6), _ => if foe.is_player { me.fixed(7) } else { 100 } };
            foe.boost("kihop", 300, #{ attack_speed: this.share(-me.info(4) / 10 * share / 100) });
        }
    }
}

fn leave(me) { me.drop("strongestlowkick/charge4"); }

fn over(me) {
    switch me.stage {
        0 => me.enter(1),
        1 => me.enter(2),
        _ => me.done(),
    }
}

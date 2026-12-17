// Moonlight Slash: a half circle down, one up, and with Full Moonlight Slash a full one.
fn start(me) {
    let n = me.stage;
    me.turn();
    me.play("etc", [61, 62, 65][n]);
    this.blow(me, 54 + n, me.info(n));
    me.sound(if n == 0 { "MOON_ATK_01" } else { "MOON_ATK_02" });
    if n != 1 { me.sound(if n == 0 { "SM_MOON_ATK" } else { "SM_FULLMOON_ATK" }); }
    if n == 1 { me.effect("moonlightslash2", 1); }
    if n == 2 { me.effect("moonlightslashfull", 1); }
    if me.holds("back") { return me.stop(); }
    let ahead = if me.holds("forward") { 1 } else { 0 };
    me.slide(me.fixed(0) + me.fixed(2) * ahead, me.fixed(1) + me.fixed(3) * ahead);
}

fn frame(me, n) { if me.stage == 0 && n == 2 { me.effect("moonlightslash1", 1); } }

fn tick(me) {
    let most = if me.level_of("moonlightslashfull") > 0 { 2 } else { 1 };
    if me.stage < most && me.frame >= 3 && me.pressed("skill") { me.enter(me.stage + 1); }
}

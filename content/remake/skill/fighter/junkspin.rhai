// Junk Spin: she spins and flings junk all about, faster the faster the key is struck; it hurts and may poison, and
// now and then something heavier flies. Columns: 0 how many, 1-2 poison time and damage, 3-5 junk damage, poison chance
// and level, 6-8 the same for heavier things, 9 chance of a heavier thing in percent. Fixed: 0 key strokes a second for
// the fastest, 1 that fastest in percent, 2 time between throws, 3-5 how far it may fly across, in depth and up.
fn start(me) {
    me.play("etc", 39);
    me.armor("super");
    me.outline([255, 0, 0]);
    me.effect("junkspin/back-normal", -1);
    me.effect("junkspin/front-normal", 1);
    me.effect("junkspin/ground", -2);
    me.sound("FT_JUNK_SPIN");
    me.sound("JS_TYPHOON_LOOP");
    this.thrown = 0;
    this.strokes = 0;
    this.time = 0;
    this.next = 0;
}

fn tick(me) {
    this.time += 1000 / 60;
    if me.pressed("skill") || me.pressed("attack") { this.strokes += 1; }
    let rate = min(1.0, this.strokes / max(1.0, this.time / 1000) / me.fixed(0));
    let faster = 1 + (me.fixed(1) / 100.0 - 1) * rate;
    me.haste(faster);
    if this.time < this.next { return; }
    this.next = this.time + me.fixed(2) / faster;
    this.thrown += 1;
    let heavy = me.chance(me.info(9));
    let kind = if heavy { 7 + me.random(0, 1).round() } else { me.random(0, 6).floor() };
    me.make(21029, 0, 0, 40, #{
        kind: kind, power: me.info(if heavy { 6 } else { 3 }),
        poison: [me.info(if heavy { 7 } else { 4 }), me.info(if heavy { 8 } else { 5 }), me.info(1), me.info(2) * this.poison_bonus(me)],
        flight: [me.random(120, 320), me.random(-240, 240), me.random(80, 240)],
    });
    if this.thrown >= me.info(0) { me.done(); }
}

fn over(me) { me.play("etc", 39); }
fn leave(me) { me.no_outline(); }

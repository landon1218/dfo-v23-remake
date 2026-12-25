// Agni Pentacle: enemies are lifted and wheeled around, faster the faster the key is hit, until the fire bursts.
fn start(me) {
    if me.stage < 2 && !this.spell(me, me.fixed(0)) { return me.sound("SM_BOODONG_START"); }
    if me.stage == 1 {
        let size = me.fixed(4) / 2 * 0.0057;
        me.wear("wavespinarea/circle", -3, 0, 0, size);
        me.wear("wavespinarea/circlefront", 1, 0, 0, size);
        me.wear("wavespinarea/circleback", -1, 0, 0, size);
        me.sound("BOODONG_CIRCLE_LOOP");
        me.armor("super");
        this.foes = [];
        this.turn = 0.0;
        this.keys = 0;
        this.rounds = 0;
        return;
    }
    if me.stage == 2 {
        me.play("etc", 56);
        me.armor("super");
        me.sound("SM_BOODONG_EXLPOSION");
    }
}

fn tick(me) {
    if me.stage != 1 { return; }
    let reach = me.fixed(4) / 2;
    if me.every(250) {
        for foe in me.foes_round(reach) {
            if foe.z > me.fixed(5) || this.foes.len() > 11 { continue; }
            if foe.held || !me.hold(foe, (foe.x - me.x) * me.ahead, foe.y - me.y, foe.z) { continue; }
            this.foes.push(foe);
            foe.scene("character/swordman/effect/animation/wavespinarea/create", 0, 1, foe.height / 2);
        }
    }
    while me.pressed("any") { this.keys += 1; }
    let fast = min(1.0, this.keys * 1000 / max(me.age, 500.0) / me.fixed(2));
    let round = me.fixed(1) / (lerp(100, me.fixed(3), fast, 1) / 100);
    this.turn += 16.667 / round;
    let wide = me.tuned("wsa min radius");
    for i in 0..this.foes.len() {
        let at = (this.turn + i * 1.0 / this.foes.len()) * 6.283;
        me.hold(this.foes[i], wide * at.cos(), wide * at.sin() * 0.4, 70);
    }
    // Each round hurts everyone in the wheel.
    if this.turn >= this.rounds + 1 {
        this.rounds += 1;
        for foe in this.foes { me.make(20038, (foe.x - me.x) * me.ahead, foe.y - me.y, 60, #{ foe: foe, power: me.info(0), motion: 3, layers: [[4, 1], [5, 2]] }); }
    }
}

fn frame(me, n) {
    if me.stage == 2 && n == 6 {
        me.make(20038, 0, 0, 0, #{ blast: true, power: me.info(1), reach: me.fixed(4) / 2 });
        me.shake(8, 600);
    }
}

fn over(me) {
    if me.stage == 2 {
        for foe in this.foes { me.release(foe); }
        me.done();
    } else { me.enter(me.stage + 1); }
}

fn leave(me) { for file in ["circle", "circlefront", "circleback"] { me.drop("wavespinarea/" + file); } }

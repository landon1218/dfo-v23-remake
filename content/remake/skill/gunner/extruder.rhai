// X-1 Extruder: charges a black ball (22237) that draws enemies in, and shoots it. It strikes at the end of its way.
// Columns: 0 power, 1 power when full. Fixed: 0 longest charge, 1 how long it can then be held, 2 how long it flies, 3 and 4
// how fast, 5 degrees it goes aside with the up or down key, 6 and 7 its size, 8 and 9 that of its burst (%), 10 and 11 from
// how far and how high it draws them in, 12 and 13 how fast.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 37);
        me.stop();
        me.last(700);
        me.effect("extruder/bodyready1", -1);
        me.effect("extruder/bodyready2", 1);
        me.effect("extruder/glowready", 1);
        me.effect("extruder/ballready1", 1);
        return;
    }
    if me.stage == 1 {
        me.play("etc", 38);
        me.sound("EXTRUDER_BLACK_LOOP");
        me.armor("super");
        this.held = 0.0;
        this.dress(me, "extruder/bodycharge", -1, 0, 0);
        this.dress(me, "extruder/glowcharge", 1, 0, 0);
        let rate = this.heavy_rate(me);
        me.make(22237, 137, 0, 69, #{
            power: me.info(0) * rate,
            more: me.info(1) / me.info(0),
            slow: me.fixed(3), fast: me.fixed(4), fly_ms: me.fixed(2), bend: me.fixed(5),
            small: me.fixed(6), large: me.fixed(7), burst_small: me.fixed(8), burst_large: me.fixed(9),
            pull: me.fixed(10), pull_high: me.fixed(11), pull_x: me.fixed(12), pull_y: me.fixed(13),
        });
        return;
    }
    this.undress(me);
    me.play("etc", 39);
    me.effect("extruder/bodyshoot1", -1);
    me.effect("extruder/bodyshoot2", 1);
    for n in 1..=5 { me.effect("extruder/glowshoot" + n, 1); }
    let part = min(1.0, this.held / me.fixed(0));
    for ball in me.made(22237) { ball.remember("go", 1 + part); }
    me.shake(5, 200);
    me.slide(-120, 300);
}

fn tick(me) {
    if me.stage != 1 { return; }
    let before = this.held;
    this.held += 1000.0 / 60;
    let whole = me.fixed(0);
    for ball in me.made(22237) { ball.remember("charged", this.held / whole); }
    if before < whole && this.held >= whole {
        me.drop("extruder/bodycharge");
        me.drop("extruder/glowcharge");
        this.dress(me, "extruder/bodyfullcharge", -1, 0, 0);
        this.dress(me, "extruder/glowfullcharge", 1, 0, 0);
    }
    if !me.holds("skill") || this.held >= whole + me.fixed(1) { me.enter(2); }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else if me.stage == 2 { me.done(); }
}

fn leave(me) { this.undress(me); }

// Cannon Ball: a ball of energy (22238) at close quarters. Held for a moment it is charged: faster, larger, and it bursts
// (22239).
// Columns: 0 percent, 1 percent when charged. Fixed: 0 longest charge, 1 how long it can then be held, 2 how long it flies, 3
// and 4 how fast, 5 piercing if not charged, 6 size of the burst, 7 how far it turns towards someone (degrees).
// Which gun he holds is not in the files; that it is the one of the Steyr is ours.
fn start(me) {
    let at = this.barrel(me, "steyr");
    if me.stage == 0 {
        this.draw_gun(me, "steyrheavyrifle", 17, "frontonce1", 200);
        this.voice(me, "GN_CANNONBALL_GET", "FG_CANNONBALL_GET");
        me.sound("CANNONBALL_READY");
        this.held = 0.0;
        this.dress(me, "cannonball/charge1", 1, at[0], -at[1]);
        this.dress(me, "cannonball/ball1", 1, at[0], -at[1]);
        return;
    }
    this.undress(me);
    me.disarm();
    me.play("etc", 18);
    this.heavy_gun(me, "steyrheavyrifle", "frontonce2", false);
    for n in 1..=3 { me.effect("cannonball/shoot" + n, 1, at[0], -at[1]); }
    this.voice(me, "GN_CANNONBALL_FIRE", "FG_CANNONBALL_FIRE");
    me.sound("CANNONBALL_SHOT");
    let full = this.held >= me.fixed(0);
    let rate = this.heavy_rate(me);
    me.make(22238, at[0], 0, at[1], #{
        percent: me.info(0) * rate,
        blast: me.info(1) * rate,
        blast_size: me.fixed(6),
        charged: full,
        near: at[0] - 20,
        speed: me.fixed(if full { 4 } else { 3 }),
        aside: this.aside(me, me.fixed(7)),
        fly_ms: me.fixed(2),
    });
    me.slide(-120, 400);
}

fn tick(me) {
    if me.stage != 0 || me.age < 200 { return; }
    me.pause();
    let before = this.held;
    this.held += 1000.0 / 60;
    if before < me.fixed(0) && this.held >= me.fixed(0) {
        let at = this.barrel(me, "steyr");
        me.effect("cannonball/charge2", 1, at[0], -at[1]);
        me.drop("cannonball/ball1");
        this.dress(me, "cannonball/ball3", 1, at[0], -at[1]);
    }
    if !me.holds("skill") || this.held >= me.fixed(0) + me.fixed(1) { me.enter(1); }
}

fn over(me) { if me.stage == 1 { me.done(); } }

fn leave(me) { this.undress(me); }

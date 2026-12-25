// M-137 Gatling Gun: takes out a rotary cannon and fires shells (22200) as long as the key is held.
// Columns: 0 power, 1 ms to take it out, 2 longest time to fire, 3 percent. Fixed: 0 shots a second, 1 rest after having
// fired for the longest time (less after less).
fn start(me) {
    if me.stage == 0 {
        this.draw_gun(me, "gatling", 19, "frontrapid1", max(120, me.info(1)));
        return this.voice(me, "GN_GATTLING", "FG_GATTLING");
    }
    if me.stage == 1 {
        me.disarm();
        me.play("etc", 20);
        this.heavy_gun(me, "gatling", "frontrapid2", true);
        this.gap = 1000.0 / max(1, me.fixed(0));
        this.next = 0.0;
        this.shots = 0;
        let at = this.barrel(me, "gatling");
        me.pour("gatlingshell", at[0] - 120, 0, at[1]);
        me.last(me.info(2));
        return;
    }
    me.pause();
    me.stem("gatlingshell");
    if this.fired >= me.info(2) { this.flare(me, "gatlingoverheat", 1, "gatling"); }
    me.last(me.fixed(1) * min(1.0, this.fired / me.info(2)));
}

fn tick(me) {
    if me.stage != 1 { return; }
    if me.age > 350 && !me.holds("skill") { return this.rest(me); }
    if me.age < this.next { return; }
    this.next += this.gap;
    this.shots += 1;
    me.sound("R_MACHINEGUNA");
    this.flare(me, "gatlingshootfront" + (1 + this.shots % 2), 1, "gatling");
    let at = this.barrel(me, "gatling");
    let rate = this.heavy_rate(me);
    me.fling("character/gunner/particle/subweapon/gatlingfront.ptl", 22200, at[0], 0, at[1], #{
        power: me.info(0) * rate,
        percent: me.info(3) * rate,
        near: at[0] - 20,
    });
}

fn rest(me) {
    this.fired = me.age;
    me.enter(2);
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else if me.stage == 1 { this.rest(me); } else { me.done(); }
}

fn leave(me) {
    me.stem("gatlingshell");
    this.undress(me);
}

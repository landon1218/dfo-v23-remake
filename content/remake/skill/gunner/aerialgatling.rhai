// BBQ (Aerial Gatling): kicks an enemy skyward then fires a 10-round Gatling volley (22217) straight up into them.
// Columns: 0 power, 1 percent. Fixed: 0 shots (10), 1 post invincibility (500).
// Gunner etc motions 11 (AerialKnee), 23 (SubWeaponUpRapid1), 24 (SubWeaponUpRapid2).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 11);
        me.effect(this.own(me, "aerialkneekick", "ataerialkneekick"), 1);
        this.voice(me, "GN_BBQ_01", "FG_BBQ_01");
        me.strike(1);
        me.raise(580);
        this.caught = ();
        return;
    }
    me.play("etc", 24);
    this.heavy_gun(me, "gatling", "uprapid2", true);
    this.voice(me, "GN_BBQ_02", "FG_BBQ_02");
    me.disarm();
    me.invincible(me.fixed(1) + 900);
    this.shots = 0;
    this.next = 60.0;
}

fn hit(me, foe) {
    if me.stage != 0 || this.caught != () { return; }
    this.caught = foe;
    me.throw_off(foe, 40, 560);
    me.enter(1);
}

fn tick(me) {
    if me.stage != 1 { return; }
    if this.shots < me.fixed(0) && me.age >= this.next {
        this.shots += 1;
        this.next += 80;
        me.sound("R_MACHINEGUNA");
        let rate = this.heavy_rate(me);
        let at = this.barrel(me, "gatling up");
        this.flare(me, "gatlingshootup" + (1 + this.shots % 2), 1, "gatling up");
        me.fling("character/gunner/particle/subweapon/gatlingaerial.ptl", 22217, at[0], 0, at[1], #{
            power: me.info(0) * rate,
            percent: me.info(1) * rate,
        });
        if this.caught != () && this.caught.alive {
            me.throw_off(this.caught, 15, 220);
        }
    }
    if this.shots >= me.fixed(0) && me.age >= this.next + 120 { me.done(); }
}

fn over(me) {
    if me.stage == 0 { me.done(); } else { me.set_frame(0); }
}

fn leave(me) { this.undress(me); }

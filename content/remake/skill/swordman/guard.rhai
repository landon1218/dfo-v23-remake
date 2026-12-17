// Guard: blows from the front lose some of their strength and only push back.
// With Weapon Wielder's Zenith and the mastery of the weapon in hand, the first blow sets off a shock wave.
fn start(me) {
    me.play("etc", 0);
    me.pause();
    me.ward(me.info(2), me.info(3));
    me.stop();
    me.sound("SWD_GUARD");
    me.sound("SM_GUARD");
    this.waves = true;
}

// Columns of the mastery that fits: percent, then chance, level and time of the stun.
fn wave_of(me) {
    if this.master_of(me, 3, "heavyswordmastery", 0) { return ["heavyswordmastery", 3]; }
    if this.master_of(me, 0, "shortswordmastery", 1) { return ["shortswordmastery", 4]; }
}

fn hurt(me, foe, amount) {
    me.sound("SWD_GUARDED");
    me.set_frame(1);
    me.scene("guard/spark", 17, 0, 45);
    let ms = me.info(1);
    let wave = this.wave_of(me);
    if this.waves && wave != () && me.age <= me.fixed(1) && !me.boosted("guard wave") {
        this.waves = false;
        this.wave = wave;
        me.boost("guard wave", me.fixed(4), #{});
        return;
    }
    me.slide(-me.info(0), me.info(0) * 1000 / ms);
    this.still = me.age + ms;
    this.dust = true;
}

fn tick(me) {
    if this.wave != () {
        // Step forward and let the wave go.
        let skill = this.wave[0];
        let first = this.wave[1];
        me.slide(me.fixed(3), me.fixed(3) * 1000 / me.fixed(2));
        me.make(20039, 0, 0, 0, #{
            percent: me.info_of(skill, first),
            status: ["stun", me.info_of(skill, first + 1) / 10, me.info_of(skill, first + 2), me.info_of(skill, first + 3)],
        });
        this.wave = ();
        this.still = me.age + me.fixed(2);
    }
    if this.dust == true && me.speed.abs() < 40 {
        me.scene("guard/dust", 45, 0, 0);
        this.dust = false;
    }
    let busy = this.still != () && me.age < this.still;
    if !busy {
        me.set_frame(0);
        if me.age >= me.fixed(0) && !me.holds("skill") { me.done(); }
    }
}

fn over(me) {}

// Star in the Sky: he seizes an enemy and strikes it high into the air; struck again and again meanwhile the key charges
// the swing that meets it as it falls and sends it flying. Columns: 0 the first blow's percent, 1 and 2 the swing's
// percent uncharged and charged, 3 and 4 how high it then throws, 5 and 6 how far. Fixed: 0 presses for a full charge,
// 1 out of reach after. Code: 00712390 and 0070d7d0 state 0x23 (0 reach, 1 launch and charge, 2 swing); where the enemy
// is held by the kind of weapon, tables 00d76988, 00d7699c and 00d769b0; "hr jump height" in data/skill/priest.sd.
fn ready(me) { this.armed(me) }

fn start(me) {
    switch me.stage {
        0 => {
            me.play("etc", 22);
            me.strike(20);
            this.presses = 0;
            this.launched = false;
            this.struck_once = false;
        }
        1 => {
            me.strike(21);
            me.percent(me.info(0));
            me.weapon_sound(1);
        }
        _ => {
            me.play("etc", 24);
            me.strike(22);
            let full = me.fixed(0);
            me.percent(lerp(me.info(1), me.info(2), this.presses, full));
            this.lift = lerp(me.info(3), me.info(4), this.presses, full);
            this.push = lerp(me.info(5), me.info(6), this.presses, full);
            me.sound(if this.presses < full { "PR_STAR_THROW" } else { "PR_STAR_THROW_FULL" });
            me.sound("STAR_ATK");
            me.effect("homerun/smash", 3);
            this.swung = false;
        }
    }
}

fn kind(me) { max(0, min(me.weapon, 4)) }

fn hit(me, foe) {
    if me.stage != 0 || this.foe != () { return; }
    if !me.hold(foe, [133, 125, 170, 186, 161][this.kind(me)], 0, 0) { return; }
    this.foe = foe;
    me.invincible(60000);
    me.enter(1);
}

fn tick(me) {
    if me.stage == 0 || this.foe == () { return; }
    if me.stage == 1 && (me.pressed("attack") || me.pressed("skill")) {
        this.presses = min(me.fixed(0), this.presses + 1);
    }
    if me.stage == 1 && this.launched {
        // Up and back down again for the swing to meet.
        let t = min(1.0, (me.age - this.launched_at) / max(1, this.flight));
        let high = me.tuned("hr jump height");
        me.hold(this.foe, [88, 68, 104, 124, 102][this.kind(me)], 0, 4 * high * t * (1 - t) + [55, 50, 29, 52, 43][this.kind(me)] * t);
    }
}

fn frame(me, n) {
    if me.stage == 1 && !this.launched && !this.struck_once && n >= 3 {
        this.struck_once = true;
        me.hit(this.foe);
        me.effect("homerun/grab1", 1);
        me.effect("homerun/grab2", 2);
    }
    if me.stage == 2 && !this.swung && n >= 2 {
        this.swung = true;
        let foe = this.foe;
        me.hold(foe, [88, 68, 104, 124, 102][this.kind(me)], 0, [55, 50, 29, 52, 43][this.kind(me)]);
        me.hit(foe);
        me.scene(if this.presses >= me.fixed(0) { "homerun/hit2" } else { "homerun/hit1" }, 90, 0, 60);
        me.throw_off(foe, this.push, this.lift);
        this.foe = ();
    }
}

fn over(me) {
    if me.stage == 1 && !this.launched {
        // The enemy goes up; he gathers his strength while it falls.
        this.launched = true;
        this.launched_at = me.age;
        me.play("etc", 23);
        this.flight = me.ms_until(me.frames);
        me.sound("PR_STAR_ATK");
        me.sound("STAR_THROW_MON");
        me.effect("homerun/dust1", -1);
        me.effect("homerun/dust2", 1);
        return;
    }
    if me.stage == 1 { return me.enter(2); }
    me.done();
}

fn leave(me) {
    if this.foe != () { me.release(this.foe); }
    me.invincible(me.fixed(1));
}

// Bloodlust: hold an enemy, drink its blood and let it burst. Blood of a bleeding enemy is stronger.
fn start(me) {
    me.play("etc", 10);
    me.stop();
    if me.stage == 0 {
        me.set_frame(3);
        me.strike(12);
        return;
    }
    me.set_frame(16);
    me.pause();
    me.invincible(me.fixed(0) + me.fixed(1));
    me.effect("grabblastblood", 1, 43, -90);
    me.sound("BLOODR_GET");
    me.last(me.fixed(0));
}

fn hit(me, foe) {
    if me.stage == 0 && me.hold(foe, 43, 1, 30) {
        this.foe = foe;
        this.bleeds = foe.suffers("bleeding");
        me.enter(1);
    }
}

fn tick(me) {
    if me.stage == 0 { return; }
    if me.after(100) {
        me.strike(13);
        me.power(me.info(0) * this.frenzied(me, 9) / 100);
        me.hit(this.foe);
        me.disarm();
        me.sound("BLOOD_SUCK");
    }
    if me.after(750) {
        let power = me.info(1) + if this.bleeds { me.info(4) } else { 0.0 };
        me.release(this.foe);
        me.make(if this.bleeds { 20049 } else { 20017 }, 43, 1, 90, #{
            power: power * this.frenzied(me, 9) / 100,
            layers: if this.bleeds { [[0, 1], [1, 2], [2, 3], [3, -1], [4, 4]] } else { [[0, 1], [1, 2], [2, 3]] },
        });
        me.boost("bloodlust", me.info(if this.bleeds { 5 } else { 2 }), #{ strength: me.info(3) });
        me.sound("BLOODR_FIRE");
        me.weapon_sound(0);
    }
}

fn over(me) { me.done(); }

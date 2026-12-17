// Spirit Crescent: a large wave that flies on. With Asura Spirit Crescent it can be charged.
fn start(me) {
    me.play("etc", 1);
    me.stop();
    switch me.stage {
        0 => this.cast_first(me),
        1 => {
            me.pause();
            me.sound("SM_GUE_CHARGE");
            me.wear("grandwaveoncharge1", 1);
            me.wear("grandwaveoncharge2", 2);
        }
        _ => {
            me.set_frame(1);
            me.effect("grandwave", 1);
            me.weapon_sound(0);
            me.sound(if this.part >= 1 { "SM_SURA_JINGONG" } else { "SM_JINGONG" });
            me.cool();
        }
    }
}

fn tick(me) {
    if me.stage == 0 && this.cast_over(me) {
        this.part = 0.0;
        me.enter(if me.level_of("grandwavecharge") > 0 && me.holds("skill") { 1 } else { 2 });
        return;
    }
    if me.stage == 1 {
        let most = me.fixed_of("grandwavecharge", 0);
        this.part = min(1.0, me.age / most);
        if me.after(most) {
            me.drop("grandwaveoncharge1");
            me.drop("grandwaveoncharge2");
            me.scene("grandwavefullcharge2", 0, 0, 0);
            me.scene("grandwavefullcharge1", 0, 0, 0);
            me.sound("GHOSTSLASH_CHARGE_END");
        }
        if !me.holds("skill") || me.age > 5000 { me.enter(2); }
    }
}

fn frame(me, n) {
    if me.stage != 2 { return; }
    if n == 4 {
        let faster = lerp(100, me.fixed_of("grandwavecharge", 2), this.part, 1) / 100;
        me.make(if this.part >= 1 { 20008 } else { 20019 }, 80, 0, 0, #{
            power: me.info(1) * (1 + lerp(0, me.info_of("grandwavecharge", 0), this.part, 1) / 100),
            size: lerp(100, me.fixed_of("grandwavecharge", 1), this.part, 1), speed: 300 * faster, life: me.info(0) * faster,
            every: lerp(me.fixed(0), me.fixed_of("grandwavecharge", 3), this.part, 1),
        });
    }
    if n >= 17 { me.done(); }
}

fn leave(me) {
    me.drop("grandwaveoncharge1");
    me.drop("grandwaveoncharge2");
}

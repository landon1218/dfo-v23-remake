// Beat Drive: a storm of kicks, more of them the faster the key is struck, then a spin and a last punch.
// Columns: 0 kick percent, 1 and 2 the punch after the fewest and the most kicks. Fixed: 0 key presses a second for the
// fastest, 1 how much faster then, 2 and 3 fewest and most kicks, 4-9 moving, 10 how long they stun per 1000.
fn start(me) {
    me.armor("super");
    switch me.stage {
        0 => {
            me.play("etc", 56);
            me.sound("FT_BEAT_DRIVE");
            this.kicks = 0;
            this.most = me.fixed(2);
            this.presses = 0;
            this.time = 0;
        }
        1 => {
            this.kicks += 1;
            me.play("etc", 57);
            let fast = min(1.0, this.presses / max(1.0, this.time / 1000) / me.fixed(0));
            me.haste(1 + (me.fixed(1) / 100 - 1) * fast);
            me.strike(26);
            me.percent(me.info(0));
            me.stun(me.fixed(10) / 1000);
            this.lunge(me, me.fixed(4), me.fixed(5), me.fixed(6), me.fixed(7));
            me.effect("randomkick/kick", 1);
            me.effect("randomkick/kick_dust_foot", 2);
            me.sound("R_LIGHTNING_DANCE");
        }
        2 => {
            me.stop();
            me.play("etc", 58);
            me.sound("CHASERP_SWING");
            me.sound("FT_BEAT_DRIVE_SPIN");
            me.effect("randomkick/turn", 4);
            me.effect("randomkick/spin-punch1", 5);
            me.effect("randomkick/spin-punch2", 6);
        }
        _ => {
            me.play("etc", 59);
            me.strike(27);
            let part = (this.kicks - me.fixed(2)) / max(1.0, me.fixed(3) - me.fixed(2));
            me.percent(lerp(me.info(1), me.info(2), part, 1));
            me.sound("H_COUNTER");
            me.effect("randomkick/kick_dust_foot_left", 1);
        }
    }
}

fn tick(me) {
    this.time += 1000 / 60;
    if me.pressed("skill") || me.pressed("attack") {
        this.presses += 1;
        this.most = min(me.fixed(3), this.most + 0.5);
    }
}

fn frame(me, n) {
    if me.stage == 3 && n == 2 {
        me.sound("FT_BEAT_DRIVE_FIN");
        me.scene("randomkick/randomkickpunch", 60, 0, 65);
        me.flash([50, 50, 150, 40, 255, 255, 255]);
    }
}

fn over(me) {
    switch me.stage {
        0 => me.enter(1),
        1 => me.enter(if this.kicks < this.most.floor() { 1 } else { 2 }),
        2 => me.enter(3),
        _ => me.done(),
    }
}

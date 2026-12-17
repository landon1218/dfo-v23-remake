// Kalla of Dark Flame: she sends her shadows with every attack. Used again, she becomes two swords.
const USE = ["again", "instead of attack", "instead of jump attack"];

fn start(me) {
    switch me.stage {
        10 => {
            me.turn();
            me.play("etc", 68);
            me.stop();
            me.sound("SM_KALRA_ATK");
            for i in 1..=4 { me.effect("kalla/land" + i, if i <= 2 { i - 3 } else { i - 2 }); }
        }
        11 => {
            me.play("etc", 69);
            me.sound("SM_KALRA_ATK");
            for i in 1..=2 { me.effect("kalla/air" + i, i); }
        }
        0 if me.lingering => {
            me.stop_lingering();
            me.enter(20);
        }
        20 => {
            me.play("etc", 70);
            me.stop();
            me.armor("super");
            for i in 1..=4 { me.effect("kalla/finishready" + i, if i == 1 { -1 } else { i }); }
            me.sound("SM_KALRA_FIN");
            me.sound("KALA_READY");
        }
        21 | 22 | 23 => {
            let n = me.stage - 21;
            me.play("etc", 71 + n);
            me.armor("super");
            this.blow(me, 58 + n, me.info(2 + n));
            this.twice = false;
            me.sound(if n == 2 { "KALA_ATK_3" } else { "KALA_ATK_12" });
            for i in 1..=[4, 4, 6][n] { me.effect("kalla/finish" + (n + 1) + "-" + i, if i == 1 { -1 } else { i }); }
            if me.holds("forward") { me.slide(me.fixed(3), me.fixed(4)); }
            else if !me.holds("back") { me.slide(me.fixed(1), me.fixed(2)); }
        }
        _ => {
            if !this.spell(me, me.fixed(0)) { return me.sound("SM_KALRA_01"); }
            me.sound("SM_KALRA_02");
            me.sound("KALA_SUMMON");
            me.linger(me.info(0));
        }
    }
}

fn frame(me, n) {
    let fire = #{ power: me.info(1), hits: me.info(5), ms: me.info(6), burn: me.info(7) };
    if me.stage == 10 && n == 3 { me.make(20045, 110, 0, 1, fire); }
    if me.stage == 11 && n == 3 { me.make(20046, 81, 0, 53, fire); }
    // Both swords strike.
    if me.stage > 20 && n == 3 && !this.twice {
        this.twice = true;
        me.again();
    }
    if me.stage == 23 && n == 2 {
        me.shake(6, 400);
        for i in 1..=4 { me.effect("kalla/exp" + i, i + 4, 120, 0); }
    }
}

fn over(me) {
    if me.stage == 0 || (me.stage >= 20 && me.stage < 23) { me.enter(me.stage + 1); } else { me.done(); }
}

fn buff_start(me) {
    me.effect("kalla/kallaappear1", -1);
    me.effect("kalla/kallaappear2", -2);
    me.wear("kalla/kallastay1", -1);
    me.wear("kalla/kallastay2", -2);
}

fn buff_end(me) {
    me.drop("kalla/kallastay1");
    me.drop("kalla/kallastay2");
    me.effect("kalla/kalladisappear1", -1);
    me.effect("kalla/kalladisappear2", -2);
}

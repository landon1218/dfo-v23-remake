// Wave Eye: a darkness in which enemies are slow, attacks are magic, and the sword waves become others.
const USE = ["again", "instead of attack"];

fn start(me) {
    me.stop();
    if me.stage >= 10 { return this.strike_in_the_dark(me, me.stage - 10); }
    if me.stage == 0 && me.lingering {
        this.ends = true;
        me.play("etc", 90);
        me.stop_lingering();
        me.make(20058, 200, 0, 0, #{ power: me.info(9), ms: me.tuned("we finish eye time"), light: me.tuned("we finish light delay") });
        me.remember("wave eye ends", 1);
        return;
    }
    if me.stage == 0 {
        me.play("etc", 89);
        let ms = me.casting_ms / me.cast_speed;
        me.within(ms);
        me.casting(ms);
        return me.sound("A_DARK");
    }
    me.play("etc", 90);
    me.linger(me.fixed(0));
    me.effect("waveeye/aurarange1", -101);
    me.effect("waveeye/aurarange2", -100);
    me.flash([200, 200, 400, 200, 0, 0, 0]);
}

fn strike_in_the_dark(me, n) {
    me.turn();
    me.play("etc", 91 + n);
    this.blow(me, 63 + n, me.info(2 + n));
    me.effect("waveeye/attack" + (n + 1), 1);
    me.weapon_sound(0);
    me.slide(100, 300);
}

fn frame(me, n) {
    if me.stage == 12 && n == 2 {
        me.make(20057, me.tuned("we wheel x offset"), 0, me.tuned("we wheel z offset"), #{ percent: me.info(8) });
    }
}

fn tick(me) { if (me.stage == 10 || me.stage == 11) && me.frame >= 3 && me.pressed("attack") { me.enter(me.stage + 1); } }
fn over(me) { if me.stage == 0 && this.ends != true { me.enter(1); } else { me.done(); } }

// It is dark behind everyone for as long as it lasts.
fn buff_start(me) {
    me.remember("wave eye ends", 0);
    me.darken(85);
}

fn buff_end(me) { if me.recall("wave eye ends") == 0 { me.darken(0); } }

fn buff_tick(me) {
    if !me.every(250) { return; }
    let shares = [100, 100, me.fixed(3), me.fixed(4)];
    for foe in me.foes_round(me.fixed(1) / 2) { foe.boost("wave eye", 500, #{ hit_rate: -me.info(0) }); }
    for foe in me.foes_round(me.fixed(2) / 2) { foe.boost("wave eye near", 500, #{ attack_speed: -me.info(1) * shares[foe.rank] / 100 }); }
}

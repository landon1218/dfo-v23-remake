// Extreme Overkill: a sword drinks the blood of every enemy struck. Used again, it comes down and the ground bursts.
const USE = ["again"];
fn start(me) {
    if me.stage == 10 {
        me.stop();
        me.armor("super");
        me.play("etc", 74);
        me.strike(61);
        me.power(lerp(me.info(0), me.info(1), this.part, 1));
        for i in 1..=3 { me.effect("hellbenter/finish" + i, i); }
        return me.sound("SM_HELLBENTER_FIN");
    }
    if me.stage == 0 && me.lingering {
        this.part = min(1.0, me.recall("overkill blood") / me.fixed(3));
        me.stop_lingering();
        return me.enter(10);
    }
    if !this.spell(me, me.fixed(1)) { return me.sound("SM_HELLBENTER"); }
    me.linger(me.fixed(2));
}

fn frame(me, n) {
    if me.stage == 10 && n == 3 {
        me.shake(10, 800);
        me.make(20052, me.tuned("hbt x offset"), 1, 0, #{
            power: lerp(me.info(2), me.info(3), this.part, 1), hits: me.fixed(16), ms: me.fixed(15),
            last: lerp(me.info(4), me.info(5), this.part, 1), reach: me.fixed(17) / 2,
            size: lerp(me.fixed(13), me.fixed(14), this.part, 1),
        });
    }
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }

fn buff_start(me) {
    this.blood = 0.0;
    gain(me, 0.0);
}

fn gain(me, blood) {
    me.remember("overkill blood", blood);
    let part = min(1.0, blood / me.fixed(3));
    me.boost("extreme overkill", 0, #{
        attack_speed: lerp(me.info(6), me.info(7), part, 1), move_speed: lerp(me.info(8), me.info(9), part, 1),
    });
}

fn buff_hit(me, foe) {
    let chance = me.fixed(4 + foe.rank);
    while chance > 0 {
        if me.chance(chance) { this.blood += 1; }
        chance -= 100;
    }
    gain(me, this.blood);
}

fn buff_tick(me) {
    if !me.every(me.fixed(10)) { return; }
    for foe in me.foes_round(me.fixed(11)) { if foe.suffers("bleeding") { this.blood += 1; } }
    gain(me, this.blood);
}

fn buff_end(me) { me.unboost("extreme overkill"); }

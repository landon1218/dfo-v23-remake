// Frenzy: blood for strength. Attacks become wilder, bleed and drink life; used again, it ends.
const USE = ["again", "instead of attack"];

fn start(me) {
    if me.stage >= 10 { return this.strike_wildly(me, me.stage - 10); }
    if me.lingering && me.stage == 0 {
        if me.recall("frenzied for") >= me.fixed(1) { me.stop_lingering(); }
        me.play("throw", 1);
        this.off = true;
        return me.last(200);
    }
    if !this.spell(me, me.fixed(0)) {
        me.effect("frenzy/cast", 1);
        me.sound("SM_FLENSE");
        return me.sound("FLENSE_GET");
    }
    me.effect("frenzy/blast", 1);
    me.sound("FLENSE_CHANGE");
    me.bleed(me.info(0));
    me.linger(0);
}

fn strike_wildly(me, n) {
    me.turn();
    me.play("etc", 57 + n);
    this.blow(me, 49 + n, me.fixed(2));
    me.status("bleeding", [me.info(5) / 10, me.info(6) + me.info_of("bleedingmastery", 0), me.info(7), me.info(8)]);
    me.slide(100, 300);
    me.weapon_sound(0);
    for i in 1..=4 { me.effect("frenzy/sword" + (n + 1) + "-" + i, if i <= 2 { i - 3 } else { i - 2 }); }
}

fn tick(me) {
    if me.stage >= 10 && me.stage < 13 && me.frame >= 2 && me.pressed("attack") { me.enter(me.stage + 1); }
}

fn over(me) {
    if me.stage == 0 && this.off != true { me.enter(1); } else { me.done(); }
}

fn buff_start(me) {
    me.effect("frenzy/createball", 2, -40, -100);
    me.boost("frenzy", 0, #{ hit_rate: me.info(3), hit_recovery: me.info(4) });
}

fn buff_tick(me) {
    me.remember("frenzied for", me.age);
    if me.after(270) {
        me.wear("frenzy/ball", 1, -40, -100);
        me.wear("frenzy/balllayer", 2, -40, -100);
        me.pour("character/swordman/effect/particle/frenzyball", -40, 0, 100);
    }
    if me.every(1000) { me.bleed(me.info(1) / 10); }
    if me.hp <= 1 { me.stop_lingering(); }
}

fn buff_hit(me, foe) { if !foe.alive { me.heal(min(me.info(15), foe.hp_max * me.info(2) / 10000)); } }

fn buff_end(me) {
    me.drop("frenzy/ball");
    me.drop("frenzy/balllayer");
    me.stem("character/swordman/effect/particle/frenzyball");
    me.unboost("frenzy");
    me.cool();
}

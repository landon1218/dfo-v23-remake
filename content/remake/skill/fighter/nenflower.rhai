// Nen Flower: five seeds of Nen around her that bloom as her side strikes them; when time is up, or one is in full
// bloom, it bursts of Light, the more grown the stronger and wider. Columns: 0 the flowers' level, 1 the damage they
// take to bloom fully, 2 and 3 the full burst's damage and width. Fixed: 1 how many, 2 time before bursting, 3-4 at what
// share of full they bloom once and twice in percent, 5-6 the burst's damage and 7-8 its width then, in percent of full.
// The flowers are monster 60012, on no side.

fn start(me) {
    me.play("etc", 43);
    me.stop();
    me.sound("FT_NENKA");
    me.effect("nenflower/start1", -1);
    me.effect("nenflower/start2", 1);
    this.planted = 0;
    this.x = me.x;
    this.y = me.y;
}

fn frame(me, n) {
    let count = me.fixed(1);
    let far = me.tuned("nf create distance");
    while this.planted < count && this.planted <= n - 2 {
        let angle = (90 - 360 / count * (this.planted + 2)) * PI() / 180;
        let x = this.x - me.x + angle.cos() * far * me.ahead;
        let y = this.y - me.y + angle.sin() * far;
        me.summon_apart(60012, me.info(0), x * me.ahead, y, 0, 0);
        me.scene("nenflower/throw", x * me.ahead, y, me.tuned("nf create height"));
        this.planted += 1;
    }
}

fn over(me) {
    me.linger(me.fixed(2) + 1000);
    me.done();
}

fn buff_tick(me) {
    let full = me.info(1);
    for flower in me.made(60012) {
        if flower.recall("burst") > 0 { continue; }
        let struck = flower.recall("struck");
        let stage = if struck >= full { 3 } else if struck >= full * me.fixed(4) / 100 { 2 }
            else if struck >= full * me.fixed(3) / 100 { 1 } else { 0 };
        let shown = flower.recall("bloom");
        if stage > shown || (stage == 0 && shown == 0 && flower.recall("planted") == 0) {
            flower.remember("planted", 1);
            flower.remember("bloom", stage);
            flower.play("etc", stage);
            flower.effect("monster/fighter/animation/nenflower/" + stage + "-floor", -2);
            if stage > 0 { flower.sound("NEN_FLOWER_BLOW"); }
        }
        // The lingering begins as the last seed lands, half a second after the first.
        if stage == 3 || me.age >= me.fixed(2) - 500 { this.burst(me, flower, stage); }
    }
}

fn burst(me, flower, stage) {
    flower.remember("burst", 1);
    flower.fade(0);
    if stage == 0 {
        flower.scene("monster/fighter/animation/nenflower/disappear1", 0, 0, 0);
        flower.burst("passiveobject/character/fighter/particle/nenflowerdisappear.ptl", 0, 0, 0);
        return;
    }
    let damage = me.info(2) * [0, me.fixed(5), me.fixed(6), 100][stage] / 100;
    let wide = me.info(3) * [0, me.fixed(7), me.fixed(8), 100][stage] / 100;
    me.make(21021, flower.x - me.x, flower.y - me.y, 0, #{ power: damage, size: wide * 100 / 408 });
    flower.scene("monster/fighter/animation/nenflower/" + stage + "-blast1", 0, 0, 0);
    me.sound("FT_NEN_FLOWER_EXPLOSION");
}

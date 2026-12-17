// Bloody Twister: a whirl of blood draws enemies to the sword for as long as the key is held; then it lashes out.
fn start(me) {
    me.stop();
    me.armor("super");
    if me.stage == 0 {
        me.play("etc", 63);
        this.count = 0.0;
        this.open = false;
        me.effect("bloodyrave/start1", 1);
        me.effect("bloodyrave/start2", 2);
        return me.sound("SM_BLOOD_RAVE_STORM");
    }
    me.play("etc", 64);
    for i in 1..=4 { me.effect("bloodyrave/sword" + i, if i <= 2 { i - 3 } else { i - 2 }); }
}

fn frame(me, n) {
    if me.stage == 0 && n == 9 {
        this.open = true;
        this.since = me.age;
        me.pause();
        for i in 1..=2 {
            me.wear("bloodyrave/loop" + i, i);
            me.wear("bloodyrave/line" + i, i + 2);
        }
        me.wear("bloodyrave/typhoon", 5);
    }
    if me.stage == 1 && n == 2 {
        me.sound("SM_BLOOD_RAVE_ATK");
        let most = me.info(1);
        me.make(20041, 0, 1, 0, #{
            percent: lerp(me.info(0), most, this.count, me.fixed(4)), blood: this.bleeding(me, 2),
        });
        me.effect("bloodyrave/end", 5);
        me.shake(6, 400);
    }
}

fn tick(me) {
    if me.stage != 0 || !this.open { return; }
    let first = me.tuned("br typhoon start offset");
    let last = me.tuned("br typhoon end offset") + 60;
    let count = 0.0;
    for foe in me.foes(0, last, 80) {
        let far = (foe.x - me.x) * me.ahead;
        // The cone gets wider further out.
        if (foe.y - me.y).abs() > 20 + far * 0.25 || foe.z > 150 { continue; }
        count += this.counts_for(foe, me.fixed(6), me.fixed(7), me.fixed(8));
        let dy = foe.y - me.y;
        me.pull(foe, if far > first + 50 { -me.fixed(2) } else { 0 }, if dy.abs() < 4 { 0 } else if dy > 0 { -me.fixed(3) } else { me.fixed(3) }, 60);
        if me.every(me.fixed(5)) {
            me.strike(53);
            me.status("bleeding", this.bleeding(me, 2));
            me.hit(foe);
            me.disarm();
        }
    }
    this.count = max(this.count, count);
    if me.every(500) { me.bleed(me.hp_max * me.info(6) / 1000 / 20); }
    let ms = me.age - this.since;
    if (ms >= me.fixed(0) && !me.holds("skill")) || ms >= me.fixed(1) {
        for i in 1..=2 {
            me.drop("bloodyrave/loop" + i);
            me.drop("bloodyrave/line" + i);
        }
        me.drop("bloodyrave/typhoon");
        me.enter(1);
    }
}

fn over(me) { if me.stage == 1 { me.done(); } }

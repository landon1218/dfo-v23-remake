// Nen Shot: a ball of Nen that bursts on the first enemy and may shock it. With Nen Cannon, keeping the key down after
// the casting gathers more: the ball grows, and a full one is faster, stronger, flies longer and goes through everyone.
// Columns: 0 how long it flies, 1 percent, 2 and 3 shock chance in 0.1% and level, 4 size, 5 and 6 shock time and
// damage. Fixed: 0 rest after. Nen Cannon's columns: 0 percent more, 1 shock chance more in 0.1%, 2 longer flight,
// 3 faster in percent, all when full; its fixed: 0 bigger in percent just before full, 1 time to gather it all.
fn start(me) {
    switch me.stage {
        0 => {
            this.spell(me, 0);
            me.effect("energyball/cast", 1);
            me.sound("FT_HELLTER");
            this.gathered = 0;
        }
        2 => {
            me.play("throw", 2);
            me.pause();
            me.last(60000);
            me.sound("FT_ENERGYING");
        }
        _ => {
            this.spell(me, me.fixed(0));
            me.effect("energyball/shoot", 1);
            this.shoot(me);
        }
    }
}

fn tick(me) {
    if me.stage != 2 { return; }
    this.gathered += 1000 / 60;
    if !me.holds("skill") || this.gathered >= me.fixed_of("energyballcharge", 1) { me.enter(1); }
}

fn cannon_part(me, column, charge) {
    if me.level_of("energyballcharge") > 0 { me.info_of("energyballcharge", column) * charge / 100 } else { 0 }
}

fn shoot(me) {
    let cannon = me.level_of("energyballcharge") > 0;
    let charge = if cannon { min(100.0, this.gathered * 100 / me.fixed_of("energyballcharge", 1)) } else { 0 };
    let full = cannon && charge >= 100;
    let stronger = 100 + this.cannon_part(me, 0, charge);
    let chance = me.info(2) / 10;
    if me.level_of("blindtoleranceup") > 0 { chance *= me.fixed_of("blindtoleranceup", 1) / 10; }
    chance += this.cannon_part(me, 1, charge) / 10;
    let size = me.info(4);
    if !full && cannon { size = size * (100 + me.fixed_of("energyballcharge", 0) * charge / 100) / 100; }
    let speed = 400;
    if full { speed = speed * (100 + me.info_of("energyballcharge", 3)) / 100; }
    me.make(21002, if full { -3 } else { 93 }, 0, 63, #{
        percent: me.info(1) * stronger / 100, size: size, speed: speed, full: full,
        flight: me.info(0) + this.cannon_part(me, 2, charge),
        shock: [chance, me.info(3), me.info(5), me.info(6) * stronger / 100],
    });
    me.sound(if full { "FT_NEN_CANNON_SHOT" } else { "FT_NENTAN" });
}

fn over(me) {
    if me.stage == 0 {
        let gathers = me.level_of("energyballcharge") > 0 && me.holds("skill");
        me.enter(if gathers { 2 } else { 1 });
    } else {
        me.done();
    }
}

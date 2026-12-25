// Chaos Hammer: he hammers the ground before him again and again, the faster and more often the more the key is
// struck, then a last blow sends out a shockwave that may stun. Columns: 0 a blow's percent, 1 the last blow's,
// 2 blows, 3 most blows (without the last), 4 the shockwave's width, 5 its damage, 6 the chance to stun in 0.1%,
// 7 the stun's level, 8 how long. Fixed: 0 presses a second for the most, 1 how fast then in percent, 2 how long the
// blows hold enemies, in percent. Code: 00712390 and 0070d7d0 state 0x18 (0 a blow, 1 the last); where the weapon
// lands by its kind, the table in 0070d7d0.
fn ready(me) { this.armed(me) }

fn start(me) {
    if me.stage == 0 && this.blows == () {
        this.blows = 0;
        this.presses = [];
        this.clock = 0.0;
    }
    this.landed = false;
    if me.stage == 0 {
        this.blows += 1;
        me.play("etc", 28);
        me.strike(26);
        me.percent(me.info(0));
        me.effect(if this.blows == 1 { "repeatedsmash/swingstart" } else { "repeatedsmash/swingrepeat" }, 1);
        me.sound("PR_RATK");
        me.sound("NANK_FLASH_01");
    } else {
        me.play("etc", 29);
        me.strike(27);
        me.percent(me.info(1));
        me.effect("repeatedsmash/swingfinal", 1);
        me.effect("repeatedsmash/charge", 2);
        me.weapon_sound(1);
    }
    me.haste(this.speed(me));
    me.stun(me.fixed(2) / 100);
}

fn rate(me) {
    let now = this.clock;
    this.presses = this.presses.filter(|t| now - t < 1000);
    min(1.0, this.presses.len / max(1.0, me.fixed(0)))
}

fn speed(me) { (100 + (me.fixed(1) - 100) * this.rate(me)) / 100 }

fn tick(me) {
    this.clock += 1000.0 / 60;
    if me.pressed("attack") || me.pressed("skill") { this.presses.push(this.clock); }
}

fn frame(me, n) {
    if n == 3 && me.stage == 0 { me.sound("NANK_ATK"); }
    if this.landed || n <= 4 { return; }
    this.landed = true;
    let ahead = [133, 121, 171, 179, 155][max(0, min(me.weapon, 4))];
    if me.stage == 0 {
        for n in 1..=2 { me.scene("repeatedsmash/crashrepeat" + n, ahead, n - 1, 0); }
        me.sound("NANK_CRASH");
        return;
    }
    me.make(24015, ahead, 0, 0, #{
        power: me.info(5), size: me.info(4) * 100 / 422, stun: [me.info(6) / 10, me.info(7), me.info(8)],
    });
    me.sound("NANK_CRASH_FIN");
}

fn over(me) {
    if me.stage == 1 { return me.done(); }
    let most = me.info(2) + (me.info(3) - me.info(2)) * this.rate(me);
    me.enter(if this.blows < most { 0 } else { 1 });
}

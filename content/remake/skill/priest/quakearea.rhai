// Phoenix Hammer: he leaps and crashes down with the giant weapon; where it lands a shockwave throws enemies up.
// Columns: 0 the weapon's percent, 1 the shockwave's damage, 2 its width. Fixed: 0 how high, 1 its pull down,
// 2 speed forward, 3 out of reach after. Code: 00712390 state 0x1a (and its end), 0070d7d0 state 0x1a.
fn ready(me) { this.armed(me) }

fn start(me) {
    me.play("etc", 11);
    me.strike(8);
    me.percent(me.info(0));
    let pull = abs(me.fixed(1));
    me.gravity(pull);
    me.move_at(me.fixed(2), 0, (2.0 * pull * me.fixed(0)).sqrt());
    me.weapon_sound(1);
    me.sound("PR_MINE");
    me.sound("QA_JUMP");
    this.swung = false;
    this.landed = false;
}

fn frame(me, n) {
    if !this.swung && n >= 3 && n < 5 {
        this.swung = true;
        me.effect("quakeareaweapon", 1);
        me.sound("PR_3ATK");
        me.sound("QA_ATK");
    }
    // Still in the air at the end of the swing: wait there until it lands.
    if n == 4 && !this.landed && me.z > 0 { me.pause(); }
}

fn land(me) {
    if this.landed { return; }
    this.landed = true;
    me.resume();
    me.set_frame(5);
    me.stop();
    me.disarm();
    me.effect("quakeareacrash", 1);
    me.make(24001, 0, 0, 0, #{ power: me.info(1), size: me.info(2) * 100 / 280 });
    me.scene("quakeareadust", 38, 0, 0);
    me.sound("QA_CRASH");
}

fn leave(me) { me.invincible(me.fixed(3)); }

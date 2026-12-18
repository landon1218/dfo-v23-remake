// Rising Fist: dash in and drive the fist upward again and again, rising with it. The dash does what its attack file
// says (column 0 is zero at every level and the original does not use it). Columns: 0 dash percent, 1 punch
// percent, 2 how high it throws, 3 faster in percent. Fixed: 0 and 1 slide, 2 how high she rises, 3 punches.
fn start(me) {
    me.haste(1 + me.info(3) / 100);
    if me.stage == 0 {
        me.play("etc", 60);
        me.strike(28);
        me.slide(me.fixed(0), me.fixed(1));
        me.effect("risingupper/move", 1);
        me.effect("risingupper/dodge1", 2);
        me.effect("risingupper/dust-2", 1);
        me.sound("FT_RISING_KNUCKLE_DASH");
        return;
    }
    me.stop();
    me.play("etc", 61);
    me.strike(29);
    me.percent(me.info(1));
    me.raise(me.info(2));
    me.leap(me.fixed(2));
    me.gravity(1500);
    me.effect("risingupper/dodge2", 2);
    me.effect("risingupper/risingupperdustleft", 1);
    me.effect("risingupper/risingupperdustright", 1);
    me.sound("FT_RISING_KNUCKLE_ATTACK");
    me.sound("YELLOWD_ATK");
    this.punches = 1;
}

fn tick(me) {
    if me.stage == 1 && me.frame < 4 && this.punches < me.fixed(3) && me.every(me.ms_until(4) / me.fixed(3)) && me.age > 0 {
        this.punches += 1;
        me.again();
    }
}

fn land(me) { if me.stage == 1 && me.age > 100 { me.done(); } }
fn over(me) { if me.stage == 0 { me.enter(1); } else if me.z <= 0 { me.done(); } }

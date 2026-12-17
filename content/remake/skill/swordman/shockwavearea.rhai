// Ground Quaker: the sword hits the ground, and whoever stands there is held shaking until it bursts.
fn start(me) {
    me.stop();
    if me.stage == 0 {
        me.play("etc", 12);
        let ms = me.casting_ms / me.cast_speed;
        me.within(ms);
        me.casting(ms);
        me.effect("shockwavearea/cast", 1);
        me.sound("SM_JAKYEOL_WAVE_01");
        me.sound("JAKYEOL_FLASH");
        return;
    }
    me.play("etc", 13);
    this.blow(me, 15, me.info(0));
    let x = me.tuned("swa area offset");
    let size = me.info(4) / 444;
    me.effect("shockwavearea/smash", 1, x, 0, size);
    me.effect("shockwavearea/area", 1, x, 0, size);
    me.weapon_sound(0);
    me.sound("JAKYEOL_SWING");
    me.sound("JAKYEOL_LAND");
    me.sound("SM_JAKYEOL_WAVE_02");
    me.shake(4, 300);
}

fn hit(me, foe) {
    if foe.z > me.fixed(0) { return; }
    me.make(20021, (foe.x - me.x) * me.ahead, foe.y - me.y, 0, #{
        foe: foe, percent: me.info(1), ms: me.fixed(1), hits: me.fixed(2), last: me.info(2), power: me.info(3), most: me.fixed(3),
    });
}

fn over(me) {
    if me.stage == 0 { return me.enter(1); }
    if me.age >= 425 + me.tuned("swa after delay") { me.done(); }
}

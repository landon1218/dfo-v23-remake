// Stabbing Wheel (Poke Throw): hooks an enemy and slams them behind her, causing a shockwave (23028) and spawning a Shadow Chaser.
// Columns: 0 grab swing %, 1 shockwave power, 2 atk speed %. Fixed: 0 post-grab invincibility ms.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 6);
        me.haste(1 + me.info(2) / 100);
        me.strike(7);
        this.grabbed = ();
        return;
    }
    me.play("etc", 7);
    me.haste(1 + me.info(2) / 100);
    me.invincible(me.fixed(0) + 400);
    me.strike(8);
    me.percent(me.info(0));
    this.slammed = false;
}

fn hit(me, foe) {
    if me.stage != 0 || this.grabbed != () { return; }
    if me.hold(foe, 45, 0, 30) {
        this.grabbed = foe;
        me.enter(1);
    }
}

fn frame(me, n) {
    if me.stage != 1 || this.slammed || n < 3 { return; }
    this.slammed = true;
    if this.grabbed != () {
        me.hit(this.grabbed);
        me.throw_off(this.grabbed, -260, 260);
        this.grabbed = ();
    }
    me.make(23028, -60, 0, 0, #{ power: me.info(1) });
    this.spawn_chaser(me, 3);
}

fn leave(me) {
    if this.grabbed != () { me.release(this.grabbed); }
}

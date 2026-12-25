// Stabbing Wheel: hooks someone with her weapon, swings them over her head and slams them down behind her, which shakes
// the ground (23028). It makes a Shadow Chaser. Where they are in each frame is measured on her pictures.
// Columns: 0 percent, 1 power of the wave, 2 attack speed (%). Fixed: 0 how long she is safe afterwards.
fn start(me) {
    me.haste(1 + me.info(2) / 100);
    if me.stage == 0 {
        me.play("etc", 6);
        me.stop();
        me.effect("pokethrow/try", 1, 110, -45);
        me.sound("R_WZ_THROWST");
        me.strike(7);
        return;
    }
    me.disarm();
    me.play("etc", 7);
    me.effect("pokethrow/smash", 1);
    me.invincible(me.fixed(0) + 900);
    this.carry(me, 0);
}

fn hit(me, foe) {
    if me.stage != 0 || this.foe != () { return; }
    this.foe = foe;
    foe.scene("character/mage/effect/animation/pokethrow/hit", -50, 1, foe.height / 2);
    // Whoever cannot be lifted is struck all the same.
    this.lifted = me.hold(foe, 80, 0, 10);
    me.enter(1);
}

fn carry(me, n) {
    if this.lifted != true || this.slammed == true { return; }
    let at = [[80, 10], [75, 30], [55, 80], [10, 120], [-50, 90], [-80, 10]][min(n, 5)];
    me.hold(this.foe, at[0], 0, at[1]);
}

fn frame(me, n) {
    if me.stage != 1 || this.slammed == true { return; }
    this.carry(me, n);
    if n < 5 { return; }
    this.slammed = true;
    me.strike(8);
    me.percent(me.info(0));
    me.hit(this.foe);
    me.disarm();
    if this.lifted == true {
        me.release(this.foe);
        me.throw_off(this.foe, -120, 220);
    }
    me.make(23028, -80, 0, 0, #{ power: me.info(1) });
    this.gain_chaser(me, 3, this.foe);
}

fn over(me) { me.done(); }

fn leave(me) { if this.lifted == true && this.slammed != true { me.release(this.foe); } }

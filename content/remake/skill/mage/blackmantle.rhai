// Black Manteau: wraps enemies in front of the Witch, dealing shadow damage and blinding them.
// Columns: 0 power, 1 blind chance (0.1%), 2 blind lv, 3 blind ms, 4 vision, 5 stuck+. Fixed: 3 post invincibility ms.
// Mage etc motion 33 (BlackMantle.ani), etc attack 24 (BlackMantle.atk) & 25 (BlackMantleHit.atk).
fn start(me) {
    me.play("etc", 33);
    me.stop();
    me.invincible(me.fixed(3) + 300);
    me.strike(24);
    me.power(me.info(0));
    let chance = me.info(1);
    let blv = me.info(2);
    if me.level_of("friendlyblackcat") > 0 {
        chance += me.info_of("friendlyblackcat", 5);
        blv += me.info_of("friendlyblackcat", 6);
    }
    me.status("blind", [chance / 10, blv, me.info(3), me.info(4), me.info(5)]);
    this.caught = [];
    this.crushed = false;
}

fn hit(me, foe) {
    if me.hold(foe, 45, 0, 20) { this.caught.push(foe); }
}

fn frame(me, n) {
    if this.crushed || n < 5 { return; }
    this.crushed = true;
    me.strike(25);
    me.power(me.info(0));
    me.again();
    for foe in this.caught {
        me.hit(foe);
        me.throw_off(foe, 180, 200);
    }
    this.caught = [];
}

fn leave(me) {
    for foe in this.caught { me.release(foe); }
    this.caught = [];
}

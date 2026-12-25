// Black Manteau: her cloak wraps up the enemies ahead and tightens. It is of the dark and blinds.
// Columns: 0 power, 1-5 blindness: chance in 0.1%, level, ms, how much less they see, how much more they miss. Fixed: 3 how long she
// is safe.
const FX = "blackmantle/";
const AHEAD = 110;

fn start(me) {
    me.play("etc", 33);
    me.sound("WZ_BLACK_MANTEAU");
    me.sound("MANTLE_THROW");
    me.stop();
    me.invincible(me.fixed(3) + 700);
    for name in ["001_down_n", "001_up_d", "002_down_d", "002_up_n"] { me.effect(global::FX + name, if name == "001_down_n" { -1 } else { 1 }); }
    me.strike(24);
    me.power(0);
    this.caught = [];
}

fn hit(me, foe) {
    if this.closed == true { return; }
    if this.caught.len == 0 {
        me.sound("MANTLE_TIGHTEN");
        for name in ["success_n", "success_d", "cloud"] { me.effect(global::FX + name, 1, global::AHEAD, -30); }
    }
    this.caught.push(foe);
    me.hold(foe, global::AHEAD, 0, 0);
}

fn frame(me, n) {
    if n != 18 { return; }
    this.closed = true;
    me.strike(25);
    me.power(me.info(0));
    let more = me.level_of("friendlyblackcat") > 0;
    let chance = me.info(1) + if more { me.info_of("friendlyblackcat", 5) } else { 0 };
    let level = me.info(2) + if more { me.info_of("friendlyblackcat", 6) } else { 0 };
    me.status("blind", [chance / 10, level, me.info(3), me.info(4), me.info(5)]);
    for foe in this.caught {
        me.release(foe);
        me.hit(foe);
    }
    this.caught = [];
}

fn leave(me) { for foe in this.caught { me.release(foe); } }

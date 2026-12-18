// Tornado Kick: spinning kicks a little above the ground, going forward; up and down steer.
// Columns: 0 percent, 1 spins. Fixed: 0 and 1 speed ahead and aside.
const USE = ["air"];

fn start(me) {
    me.play("etc", 18);
    me.strike(16);
    me.percent(me.info(0));
    if me.z < 30 { me.set_height(30); }
    me.gravity(0);
    me.effect("whirlwindkick1", -1);
    me.effect("whirlwindkick2", 1);
    me.sound("FT_MOUNTAIN_ATK_01");
    me.sound("WHIRL_WIND_LOOP");
    this.spins = 0;
}

fn tick(me) { me.move_at(me.fixed(0), me.way_y * me.fixed(1), 0); }

fn over(me) {
    this.spins += 1;
    if this.spins >= me.info(1) { return me.done(); }
    me.play("etc", 18);
    me.again();
}

fn land(me) {}

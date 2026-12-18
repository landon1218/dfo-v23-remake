// Low Kick: a quick kick at the legs. Columns: 0 faster in percent, 1 percent. Fixed: 0 how long it stuns, per 1000.
fn start(me) {
    me.play("etc", 3);
    me.haste(1 + me.info(0) / 100);
    me.strike(2);
    me.percent(me.info(1));
    me.stun(me.fixed(0) / 1000);
    me.sound("G_LOWKICK");
    if me.came_from("attack") { me.slide(600, 10000); }
}

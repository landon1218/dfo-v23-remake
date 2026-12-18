// Dragon Fang (Thrust): quick stab forward; spawns a Water Chaser on hit.
// Columns: 0 percent, 1 attack speed bonus (0.1%). Mage etc motion 1, etc attack 0.
fn start(me) {
    me.play("etc", 1);
    me.haste(1 + me.info(1) / 1000);
    me.strike(0);
    me.percent(me.info(0));
    me.effect("thrustover", 1);
    me.effect("thrustunder", -1);
    me.sound("WZ_PRICK_01");
}

fn hit(me, foe) {
    this.spawn_chaser(me, 2);
}

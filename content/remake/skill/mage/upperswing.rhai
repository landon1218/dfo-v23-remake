// Weapon Uppercut (Upper Swing): upward weapon swing launching foes; spawns a Light Chaser on hit.
// Columns: 0 percent, 1 attack speed bonus (0.1%), 2 lift, 3 push. Mage etc motion 2, etc attack 1.
fn start(me) {
    me.play("etc", 2);
    me.haste(1 + me.info(1) / 1000);
    me.strike(1);
    me.percent(me.info(0));
    me.raise(me.info(2));
    me.push(me.info(3));
    me.effect("upperswing", 1);
    me.sound("WZ_HEAVEN_HIT");
}

fn hit(me, foe) {
    this.spawn_chaser(me, 4);
}

// One Inch Punch: a short punch so hard that the shock goes through the enemy to those behind it.
// Columns: 0 percent, 1 faster in percent, 2 the shock's percent.
fn start(me) {
    me.play("etc", 15);
    me.haste(1 + me.info(1) / 100);
    me.strike(10);
    me.percent(me.info(0));
    me.effect("closepunchexecute", 1);
    me.sound("FT_ONEINCH");
    me.sound("ONE_INCH_PUNCH");
    this.shocked = false;
}

fn hit(me, foe) {
    if this.shocked { return; }
    this.shocked = true;
    foe.effect("passiveobject/character/fighter/animation/closepunchsubfront", 1);
    me.make(21009, foe.x - me.x, foe.y - me.y - 1, 0, #{ percent: me.info(2), spare: foe });
}

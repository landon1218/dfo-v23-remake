// Full Swing: wide 360-degree weapon sweep knocking enemies away.
// Columns: 0 percent, 1 push, 2 lift. Mage etc motion 3, etc attack 2.
fn start(me) {
    me.play("etc", 3);
    me.strike(2);
    me.percent(me.info(0));
    me.push(me.info(1));
    me.raise(me.info(2));
    me.effect("swing", 1);
    me.sound("WZ_SWING");
}

// Full Swing: her weapon goes round in a wide circle. Dragon Fang can lead straight into it.
// Columns: 0 percent, 1 push, 2 lift.
const USE = ["skill"];

fn ready(me) { !me.doing("skill") || (me.using("thrust") && me.recall("fang") > 0) }

fn start(me) {
    me.play("etc", 3);
    me.stop();
    me.strike(2);
    me.percent(me.info(0));
    me.push(me.info(1));
    me.raise(me.info(2));
    me.effect("swing", 1);
    me.sound("WZ_SWING");
    me.sound("MAGE_SWING");
}

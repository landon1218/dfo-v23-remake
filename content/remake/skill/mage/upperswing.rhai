// Weapon Uppercut: swings her weapon upwards. Up or down held as it begins carries her across in depth first (how far
// is a guess). Dragon Fang can lead straight into it. It makes a Light Chaser.
// Columns: 0 percent, 1 attack speed (0.1%), 2 lift, 3 push.
const USE = ["skill"];

fn ready(me) { !me.doing("skill") || (me.using("thrust") && me.recall("fang") > 0) }

fn start(me) {
    me.play("etc", 2);
    me.stop();
    me.haste(1 + me.info(1) / 1000);
    me.strike(1);
    me.percent(me.info(0));
    me.raise(me.info(2));
    me.push(me.info(3));
    me.effect("upperswing", 1);
    me.sound("WZ_HEAVEN_HIT");
    me.sound("HEAVEN_HIT");
    this.deep = me.way_y;
}

fn tick(me) {
    if this.deep == 0 || me.age > 160 { return; }
    me.shift(0, this.deep * 5);
}

fn hit(me, foe) {
    if this.paid != true { this.gain_chaser(me, 4, foe); }
    this.paid = true;
}

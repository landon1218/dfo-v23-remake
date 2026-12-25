// Palm Blast: she draws back her hand, waits in frame 7 of her motion while the key is held, and slides ahead. Whoever
// is struck flies into others (23029). It makes a Fire Chaser.
// Columns: 0-1 percent, plain and charged, 2 push, 3 lift, 4 attack speed (0.1%), 5-6 percent of those run into, 7 of
// hitting a wall. Fixed: 0 how fast she slides, 1 how that slows, 2 the longest charge, 3-4 push and lift off a wall,
// 5 how much faster she slides when charged.
const USE = ["skill"];

// Dragon Fang can lead straight into it.
fn ready(me) { !me.doing("skill") || (me.using("thrust") && me.recall("fang") > 0) }

fn start(me) {
    me.play("etc", 4);
    me.stop();
    me.haste(1 + me.info(4) / 1000);
    me.effect("handstrike", 1);
    me.sound("R_WZ_PALMFLASH");
}

fn tick(me) {
    if this.gone == true || !this.charging(me, 7, me.fixed(2)) { return; }
    this.gone = true;
    me.set_frame(8);
    if this.r >= 1 { me.armor("super"); }
    me.slide(me.fixed(0) + me.fixed(5) * this.r, me.fixed(1));
    me.strike(3);
    me.percent(lerp(me.info(0), me.info(1), this.r, 1));
    me.push(me.info(2));
    me.raise(me.info(3));
    me.sound("PALM_FLASH");
}

fn hit(me, foe) {
    foe.scene("character/mage/effect/animation/handhit1", 0, 1, foe.height / 2);
    foe.scene("character/mage/effect/animation/handhit2", 0, 1, foe.height / 2);
    me.make(23029, (foe.x - me.x) * me.ahead, foe.y - me.y, foe.z + 30, #{
        foe: foe, percent: lerp(me.info(5), me.info(6), this.r, 1), wall: if this.r >= 1 { me.info(7) } else { 0 },
        bounce: me.fixed(3), lift: me.fixed(4),
    });
    if this.paid != true { this.gain_chaser(me, 1, foe); }
    this.paid = true;
}

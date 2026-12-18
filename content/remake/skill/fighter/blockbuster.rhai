// Brick Buster: break a brick over the enemy's head; its pieces fly about. Both may stun, the blow twice as likely from
// behind. Columns: 0 percent, 1-3 stun chance in 0.1%, level, time; 4 the pieces, 5-7 their stun.
// Fixed: 0 chance from behind in percent.
fn start(me) {
    me.play("etc", 19);
    me.strike(17);
    me.percent(me.info(0));
    me.status("stun", [me.info(1) / 10, me.info(2), me.info(3)]);
    me.effect("blockbusterglow", 1);
    me.effect("blockbusterblock1", 1);
    me.effect("blockbusterblock2", 2);
    me.sound("FT_BLOCKBUSTER");
    this.first = true;
}

fn hit(me, foe) {
    // From behind the chance is so much more: a second try makes up the difference.
    let chance = min(100.0, me.info(1) / 10);
    if foe.left == me.left && chance < 100 {
        let more = min(100.0, chance * me.fixed(0) / 100);
        me.afflict(foe, "stun", [(more - chance) / (100 - chance) * 100, me.info(2), me.info(3)]);
    }
    if this.first {
        this.first = false;
        me.make(21013, foe.x - me.x, foe.y - me.y, 0, #{ power: me.info(4), stun: [me.info(5) / 10, me.info(6), me.info(7)] });
    }
}

// What is left of the great star (30503). From its `[int data]`: eight fire spirits, one every two seconds, 3500 HP, and
// a burn of 100 every three seconds for those who come near.
fn start(me) {
    me.wear(0, 1);
    me.disarm();
    me.toughen(3500);
    this.left = 8;
    me.last(600000);
}

fn tick(me) {
    if me.every(2000) {
        if this.left == 0 { me.done(); return; }
        this.left -= 1;
        me.summon(610, me.char_level, 20, 30, 0);
        for foe in me.foes_round(80) { me.afflict(foe, "burn", [100, me.char_level, 3000, 1000, 100, 1, 3000]); }
    }
}

fn hurt(me, foe, amount) { me.sound("SSTAR_DMG"); }

fn over(me) { me.done(); }

fn leave(me) { me.scene("shootingstar_glowexp", 0, 1, 0); }

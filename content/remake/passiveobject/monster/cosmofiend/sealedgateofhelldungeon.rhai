// The gate that seals a fiend away in Hell Mode (30507, 30518, 30519, 30528). From its `[int data]`: it has 500 percent
// of a monster's energy, glows more brightly at 80, 60, 40 and 20 percent, and four of its keepers are invincible.
// That they are so until it breaks is a guess.
fn start(me) {
    if me.stage == 1 {
        me.invincible(1000000000);
        me.play("etc", 10);
        me.effect(11, 1);
        me.shake(6, 700);
        return;
    }
    if me.stage == 2 {
        me.play("etc", 12);
        me.wear(13, 1);
        me.sound("HELLGATE_OPEN");
        me.open();
        return;
    }
    this.whole = me.monster_hp(me.char_level) * 5;
    this.left = this.whole;
    this.glow = 0;
    this.kept = ();
    me.toughen(1000000000);
}

fn tick(me) {
    if me.stage != 0 { return; }
    if this.kept == () && me.age > 100 {
        this.kept = me.foes(5000, 5000, 5000).filter(|f| !f.is_player);
        this.kept.truncate(4);
    }
    if this.kept != () {
        for k in this.kept { k.invincible(100); }
    }
    // Those who come later have to see it too.
    if this.glow > 0 && me.every(3000) {
        me.drop(this.glow + 1);
        me.wear(this.glow + 1, 1);
    }
}

fn hurt(me, foe, amount) {
    if me.stage != 0 || amount <= 0 { return; }
    this.left -= amount;
    me.sound("HIT_STONE_01");
    if this.left <= 0 {
        if this.glow > 0 { me.drop(this.glow + 1); }
        me.sound("SEAL_OFF");
        me.burst("passiveobject/mapobject/breakableobject/particle/barreldestroy.ptl", 0, 0, 30);
        me.enter(1);
        return;
    }
    let glow = 0;
    for part in [80, 60, 40, 20] {
        if this.left <= this.whole * part / 100 { glow += 1; }
    }
    if glow > this.glow {
        if this.glow > 0 { me.drop(this.glow + 1); }
        this.glow = glow;
        me.effect(glow + 5, 1);
        me.wear(glow + 1, 1);
    }
}

fn over(me) { if me.stage == 1 { me.enter(2); } }

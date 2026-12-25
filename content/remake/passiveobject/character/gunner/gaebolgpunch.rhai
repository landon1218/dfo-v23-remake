// The gate of Gaebolg Punch and the fist that comes out of it (both 22228; `fist` tells them apart). `[etc motion]`: 0 and 1
// are the gate, 2 the fist, 3 its box, 4 and 5 what plays about it. At which moment the fist comes and how far is a guess.
fn start(me) {
    if this.fist == true {
        me.play("etc", 3);
        me.wear(2, 1);
        me.wear(4, 1);
        me.effect(5, 1);
        me.sound("GPUNCH_ATK");
        me.shake(14, 700);
        me.move_at(1900, 0, 0);
        this.left = this.hits - 1;
        me.last(1200);
        return;
    }
    me.play("etc", 0);
    me.effect(1, 1);
    me.disarm();
    me.sound("GPUNCH_APPEAR");
    me.last(2600);
}

fn tick(me) {
    if this.fist != true {
        if this.sent != true && me.age >= 880 {
            this.sent = true;
            me.make(22228, 150, 0, 0, #{ fist: true, power: this.power, hits: this.hits, lift: this.lift, back: this.back, by: me.master });
        }
        // The gate waits in a very long frame.
        if this.shut != true && me.age >= 2200 { this.shut = true; me.set_frame(8); me.sound("GPUNCH_OUT"); }
        return;
    }
    if me.age >= 170 && this.out != true { this.out = true; me.move_at(0, 0, 0); }
    if me.age >= 900 && this.back_again != true {
        this.back_again = true;
        me.disarm();
        me.move_at(-1500, 0, 0);
    }
    if this.left <= 0 || !me.every(90) { return; }
    this.left -= 1;
    me.again();
    me.effect(5, 1);
}

// The last blow throws them off.
fn hit(me, foe) {
    me.scene("passiveobject/character/gunner/animation/gaebolgpunchhiteffect", (foe.x - me.x) * me.ahead, foe.y - me.y, 80);
    me.sound("R_GPUNCH_HIT");
    if this.left <= 0 { me.throw_off(foe, this.back, this.lift * 5); }
}

// Its box lasts a moment only, but it stays.
fn over(me) {
    if me.age >= if this.fist == true { 1150 } else { 2550 } { return me.done(); }
    if this.fist == true { me.set_frame(0); }
}

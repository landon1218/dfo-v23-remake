// Triple Slash: up to three slashes, each a slide forward. Masters of the katana or the light sabre get five.
fn start(me) {
    if me.stage == 0 {
        this.most = 3;
        this.last = 0;
        if this.master_of(me, 5, "lightswordmastery", 1) {
            this.most = 5;
            this.last = me.info_of("lightswordmastery", 3);
        }
        if this.master_of(me, 1, "blademastery", 0) {
            this.most = 5;
            this.last = me.info_of("blademastery", 2);
        }
    }
    let n = me.stage;
    let final_one = n == this.most - 1;
    let column = if this.most == 3 { [0, 0, 1][n] } else { [0, 0, 0, 1, 2][n] };
    me.turn();
    me.play("etc", 3 + n);
    me.strike(if this.most == 3 && final_one { 7 } else { 2 + n });
    me.percent(me.info(column));
    if this.most == 5 && final_one && this.last > 0 { me.raise(this.last); }
    me.slide(me.fixed(0), me.fixed(1));
    me.sound(if final_one { "SM_TRIPLE3" } else if n % 2 == 1 { "SM_TRIPLE2" } else { "SM_TRIPLE1" });
    me.sound("R_TSLASH");
    me.effect("tripleslash/slash" + (n + 1), 2);
    me.effect("tripleslash/move" + (n % 2 + 1), 1);
}

fn tick(me) {
    if me.stage + 1 < this.most && me.frame >= 3 && me.pressed("skill") { me.enter(me.stage + 1); }
}

fn leave(me) { me.cool(); }

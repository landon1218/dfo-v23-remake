// The spider that leaps (420). Attacks 0 and 2 are a leap that strikes as it lands, 2 reaches farther; after 1 it rolls
// on (`[etc motion]` 1) and gets up (2). Which of the three rolls is a guess.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 0 { return; }
    if this.part == 0 {
        if this.at(me, 1) { this.leap(me, if n == 2 { 400 } else { 250 }, if n == 2 { 0.8 } else { 0.6 }); }
        if !this.lands(me) { return; }
        if n != 1 { me.set_frame(2); return; }
        this.part = 1;
        this.ms = 0.0;
        me.play("etc", 1);
        me.strike(0);
        me.slide(300, 0);
    } else if this.part == 1 {
        this.ms += 1000.0 / 60;
        if this.ms < 600 { return; }
        this.part = 2;
        me.stop();
        me.disarm();
        me.play("etc", 2);
    }
}

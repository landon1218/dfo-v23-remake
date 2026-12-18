// Exquisite Combo: a jab, a straight punch and a hook in quick succession; the hook holds the enemy longer.
// Columns: 0-2 percent of each blow, 3 faster in percent, 4 the hook's hold in 0.1%. Code: 00712390 and 0070d7d0
// state 0x20; the second and third blows begin at frames 3 and 8 (table 00d77c68).
fn start(me) {
    me.play("etc", 19);
    me.haste(1 + me.info(3) / 100);
    me.strike(15);
    me.percent(me.info(0));
    this.blow = 0;
    me.effect("gorgeouscombination", 1);
    me.sound("PR_COMB");
    me.sound("GC_012");
}

fn frame(me, n) {
    let at = [3, 8];
    if this.blow < 2 && n >= at[this.blow] {
        this.blow += 1;
        me.strike(15 + this.blow);
        me.percent(me.info(this.blow));
        if this.blow == 1 { me.sound("GC_012"); }
        else { me.stun(me.info(4) / 1000); me.sound("GC_03"); }
    }
}

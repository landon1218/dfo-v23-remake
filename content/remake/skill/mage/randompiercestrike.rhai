// Punto Wave (Random Pierce Strike): unleashes rapid multi-stabs followed by a heavy finishing sweep.
// Columns: 0 stab %, 1 min finish %, 2 max finish %. Fixed: 0 hit interval (200), 3 base hits (6), 4 max hits (10).
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 12);
        me.stop();
        this.stabs = 0;
        this.limit = me.fixed(3);
        return;
    }
    if me.stage == 1 {
        me.play("etc", 13);
        me.strike(12);
        me.percent(me.info(0));
        this.next_stab = me.fixed(0);
        return;
    }
    me.play("etc", 14);
    me.strike(13);
    let r = (this.stabs - me.fixed(3)) / max(1, me.fixed(4) - me.fixed(3));
    me.percent(lerp(me.info(1), me.info(2), max(0.0, r), 1));
    me.effect("swing", 1);
}

fn tick(me) {
    if me.stage != 1 { return; }
    if me.pressed("skill") || me.pressed("attack") {
        this.limit = min(me.fixed(4), this.limit + 1);
    }
    if me.age >= this.next_stab {
        this.stabs += 1;
        this.next_stab += max(90, me.fixed(0) * 0.75);
        me.again();
        if this.stabs >= this.limit { me.enter(2); }
    }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); }
    else if me.stage == 1 { me.set_frame(0); }
    else { me.done(); }
}

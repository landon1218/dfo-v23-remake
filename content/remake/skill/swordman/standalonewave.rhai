// Deadly Enticer: draw enemies close, then cut. The more there are, the stronger the wave of the cut.
fn start(me) {
    me.stop();
    if me.stage == 0 {
        me.play("etc", 20);
        me.pace("fixed");
        me.boost("standing alone", 4000, #{ equipment_physical_defense: me.info(3) });
        me.wear("standalonewave/floor", -1, 0, 0, me.fixed(10) * 0.0027);
        me.sound("SM_MUSSANG_START");
        this.count = 0;
        return;
    }
    let size = this.cut_size(me);
    if this.count == 0 {
        me.play("etc", 21);
        me.effect("standalonewave/slash1", 1, 0, -105, size);
        me.sound("SM_MUSSANG_WEAK");
    } else {
        me.play("etc", 22);
        me.effect("standalonewave/blast1", 2);
        me.effect("standalonewave/blast2", 1);
        me.effect("standalonewave/slash2", 3);
        me.sound("MUSSANG_ATK_02");
    }
    this.blow(me, 22, me.info(0));
    me.weapon_sound(0);
}

fn tick(me) {
    if me.stage != 0 { return; }
    for foe in me.foes_round(me.fixed(10) / 2) {
        if foe.z > me.fixed(13) { continue; }
        let dx = foe.x - me.x;
        let dy = foe.y - me.y;
        let x = if dx.abs() < 40 { 0.0 } else if dx > 0 { -me.fixed(11) } else { me.fixed(11) };
        let y = if dy.abs() < 5 { 0.0 } else if dy > 0 { -me.fixed(12) } else { me.fixed(12) };
        me.pull(foe, x * me.ahead, y, 60);
    }
    let count = 0.0;
    for foe in me.foes_round(me.fixed(3) / 2) { count += this.counts_for(foe, me.fixed(5), me.fixed(6), me.fixed(7)); }
    count = min(me.fixed(4), count);
    if count > 0 && this.count == 0 {
        me.wear("standalonewave/charge1", 1);
        me.wear("standalonewave/charge2", 2, 4, -94);
    }
    if count == 0 && this.count > 0 {
        me.drop("standalonewave/charge1");
        me.drop("standalonewave/charge2");
    }
    this.count = count;
    if me.age >= me.fixed(0) && (me.pressed("any") || !me.holds("skill")) { me.enter(1); }
}

fn frame(me, n) {
    if me.stage == 1 && n == 1 && this.count > 0 {
        me.sound("MUSSANG_ATK_01");
        me.make(20027, 30, 1, 94, #{
            percent: me.info(1) + me.info(2) * (this.count - 1), size: me.fixed(1) + me.fixed(2) * (this.count - 1),
        });
    }
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }

fn leave(me) {
    for file in ["floor", "charge1", "charge2"] { me.drop("standalonewave/" + file); }
    me.unboost("standing alone");
}

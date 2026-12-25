// Ghost Orb: an orb that drifts ahead and bursts. Wave Manifestations make it stronger.
fn start(me) {
    me.play("etc", 46);
    this.cast_first(me);
    me.wear("reflectguard/charge", 1, -35, -68);
    if me.recall("wave marks") > 0 { me.effect("reflectguard/font", 2, -35, -68); }
}

fn tick(me) {
    if this.cast_over(me) { me.drop("reflectguard/charge"); }
}

fn frame(me, n) {
    if n == 1 { me.effect("reflectguard/slash", 2); }
    if n == 4 {
        me.sound("GHOST_BALL");
        me.sound("SM_RETURN_DISK");
        let more = max(0.0, me.recall("wave marks") - 1);
        let size = (me.info(2) + me.info(6) * more) / 10;
        me.make(20032, 150, 0, 68, #{
            percent: me.info(1) + me.info(3) * more, life: me.info(0) + me.info(4) * more + 300, size: size,
            every: me.fixed(1), most: me.fixed(2) + me.info(5) * more,
            blast: me.info(7) + me.info(8) * more, blast_size: size * me.fixed(3) / 100,
        });
    }
}

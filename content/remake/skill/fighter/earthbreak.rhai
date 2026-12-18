// Seismic Punch: leap and punch the ground, which bursts in the middle and shakes around it.
// Columns: 0 middle percent, 1 around it, 2 size, 3 how high it throws, 4 rest after. Fixed: 0 how far, 1 how high, 2
// aside with up or down held.
fn start(me) {
    me.play("etc", 66);
    me.sound("FT_JUMP");
}

fn tick(me) {
    let n = me.frame;
    if n >= 1 && n < 4 {
        let whole = me.ms_until(4) - me.ms_until(1);
        let part = (me.age - me.ms_until(1)) / whole;
        me.move_at(me.fixed(0) * 1000 / whole, me.way_y * me.fixed(2) * 1000 / whole, 0);
        me.set_height(me.fixed(1) * 4 * part * (1 - part));
    } else if n >= 4 {
        me.stop();
        me.set_height(0);
    }
}

fn frame(me, n) {
    if n != 4 { return; }
    me.sound("FLAMES_EXPLOSION");
    me.make(21031, 50, 15, 0, #{ percent: me.info(0), size: me.info(2), raise: me.info(3) });
    me.make(21032, 50, 15, 0, #{ power: me.info(1), size: me.info(2), raise: me.info(3) });
    me.scene("earthbreakhit", 50, 15, 0);
    me.shake(5, 200);
    me.last(me.age + me.info(4));
}

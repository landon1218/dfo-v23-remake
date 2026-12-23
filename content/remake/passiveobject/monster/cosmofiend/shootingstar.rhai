// The great star Blaze calls down (30500). Where it falls it bursts, and stays as something fire spirits come out of.
fn start(me) {
    me.wear(0, 1);
    me.move_at(500, 0, -1000);
    me.gravity(0);
    me.sound("SSTAR_DROP");
    me.last(3000);
}

fn tick(me) {
    if me.z > 5 { return; }
    let fiend = me.master;
    if fiend != () {
        me.make(30501, 0, 1, 0, #{ by: fiend });
        me.make(30503, 0, 0, 0, #{ by: fiend });
    }
    me.shake(8, 400);
    me.done();
}

fn over(me) { me.done(); }

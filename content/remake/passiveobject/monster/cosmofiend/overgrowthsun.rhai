// Nightshade's small sun (30522). It stays as long as she does.
fn start(me) {
    me.disarm();
    me.sound("OVERGROWTH_SUN");
    me.gravity(0);
    me.set_height(150);
    me.last(6000000);
}

fn tick(me) {
    let fiend = me.master;
    if fiend == () || !fiend.alive { me.done(); }
}

fn over(me) { me.done(); }

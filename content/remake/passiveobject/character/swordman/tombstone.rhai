fn start(me) {
    me.status("curse", this.curse);
    me.effect(0, 2);
    me.effect(1, 1);
}

fn frame(me, n) {
    if n == 2 {
        me.sound("TOMBTONE_STUCK");
        me.shake(2, 50);
        me.effect(2, 3);
    }
    if n == 4 { me.sound("TOMBSTONE_DIG"); }
}

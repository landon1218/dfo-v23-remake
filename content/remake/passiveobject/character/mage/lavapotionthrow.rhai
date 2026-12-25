// The flask of Lava Potion No. 9 (23046). Its picture flies by itself and breaks 157 ahead.
fn start(me) { me.effect(0, 1); }

fn over(me) {
    if this.roll == 0 {
        me.make(23045, 157, 0, 0, #{ power: this.blast, burn: this.burn });
    } else {
        me.make(23044, 157, 0, 0, #{ roll: this.roll, life: this.life, lava: this.lava, wide: this.wide, gap: this.gap, less: this.less });
    }
    me.done();
}

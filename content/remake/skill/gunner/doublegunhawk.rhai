// Death Hawk (Double Gunhawk): throws spinning guns (22254) up to 3 consecutive times, catching and re-throwing them!
// Columns: 0/1/2 hit percent for throws 1/2/3. Fixed: 0 fly ms (450), 1 return ms (750), 8-10 speeds, 11-13 hit gaps, 14-16 hover ms.
// Gunner etc motions 51 (throw), 52 (catch).
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        this.throw_n = 0;
        this.do_throw(me);
        return;
    }
    me.play("etc", 52);
    me.slide(-me.fixed(17), me.fixed(18));
}

fn do_throw(me) {
    let idx = this.throw_n;
    me.play("etc", 51);
    me.stop();
    me.make(22254, 40, 0, 60, #{
        percent: me.info(idx),
        speed: me.fixed(8 + idx),
        fly_ms: me.fixed(0),
        hover_ms: me.fixed(14 + idx),
        ret_ms: me.fixed(1),
        gap: me.fixed(11 + idx),
    });
    this.throw_n += 1;
}

fn tick(me) {
    if me.stage == 0 && this.throw_n < 3 && me.pressed("skill") {
        me.enter(1);
    }
}

fn over(me) {
    if me.stage == 1 {
        this.do_throw(me);
        me.enter(0);
    } else {
        me.done();
    }
}

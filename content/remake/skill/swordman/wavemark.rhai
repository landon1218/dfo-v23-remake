// Wave Manifestation Brand: marks of the wave gather, each sharpening the mind. Used again, it ends.
const USE = ["again"];
fn start(me) {
    if me.lingering && me.stage == 0 {
        if me.recall("wave marks on") >= me.fixed(3) { me.stop_lingering(); }
        me.play("throw", 1);
        this.off = true;
        return me.last(200);
    }
    if !this.spell(me, me.fixed(0)) {
        me.effect("wavemark/cast", 1);
        me.sound("SM_WAVE_CARVING");
        return me.sound("WAVE_CARVING_GET");
    }
    me.linger(0);
}

fn over(me) { if me.stage == 0 && this.off != true { me.enter(1); } else { me.done(); } }

fn buff_start(me) { this.marks = 0; }

fn buff_tick(me) {
    me.remember("wave marks on", me.age);
    if this.marks > 0 && me.every(me.fixed(1)) { mark(me, this.marks - 1); this.marks -= 1; }
    if me.every(me.info(2)) && this.marks < me.fixed(2) {
        this.marks += 1;
        mark(me, this.marks);
    }
}

// They go round him, evenly apart, as many as there are.
fn mark(me, n) {
    let had = me.recall("wave marks").to_int();
    if n > had {
        me.effect("wavemark/add", 2);
        me.sound("WAVE_CARVING_GET");
    } else if n < had {
        me.effect("wavemark/remove", 2, 0, -40);
        me.effect("wavemark/removemark" + had, 3, 0, -60);
    }
    for i in 1..=5 { me.drop("wavemark/addmark" + i + "#!"); }
    for i in 1..=n { me.orbit("wavemark/addmark" + i + "#!", i * 1.0 / n, 45, 55, 3000); }
    me.remember("wave marks", n);
    me.boost("wave marks", 0, #{ intelligence: me.info(0) * n, cast_speed: me.info(1) * n });
}

fn buff_end(me) {
    mark(me, 0);
    me.remember("wave marks", 0);
    me.unboost("wave marks");
    me.cool();
}

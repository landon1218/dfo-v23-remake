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

fn mark(me, n) {
    me.remember("wave marks", n);
    me.boost("wave marks", 0, #{ intelligence: me.info(0) * n, cast_speed: me.info(1) * n });
}

fn buff_end(me) {
    me.remember("wave marks", 0);
    me.unboost("wave marks");
    me.cool();
}

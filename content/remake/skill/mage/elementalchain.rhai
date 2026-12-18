// Elemental Burn: each spell of another element than the last one lights that element's rune at her feet, and the more
// runes burn, the cleverer she is. Columns: 0 how long it lasts, 1 how long a rune burns, 2-5 intelligence for one to
// four runes. Source: client 006de0e0, 006de320; the runes' places 00d6f2c0.
fn start(me) {
    if !this.gather_buff(me) {
        me.sound("WZ_ELEMENTAL_BURN");
        return;
    }
    me.effect("elementalchain/start", 1);
    me.linger(me.info(0));
}

fn over(me) { this.after_spell(me); }

// Fire, water, dark, light.
fn rune(me, e, step, stays) {
    let x = [-33, 29, -30, 23][e];
    let y = [8, 8, 33, 29][e];
    let layer = if e < 2 { 1 } else { -1 };
    for n in 0..(if e == 2 { 2 } else { 1 }) {
        let file = `elementalchain/rune${e}${step}${n}`;
        if stays { me.wear(file, layer, x, y); } else { me.effect(file, layer, x, y); }
    }
}

fn put_out(me, e) {
    for n in 0..(if e == 2 { 2 } else { 1 }) { me.drop(`elementalchain/rune${e}stay${n}`); }
}

fn buff_start(me) {
    this.last = 4;
    this.ends = [0.0, 0.0, 0.0, 0.0];
    this.lit = 0;
}

fn buff_tick(me) {
    // The spells leave their element here (common.rhai).
    let e = me.recall("burns").to_int() - 1;
    me.remember("burns", 0);
    if e >= 0 && e != this.last {
        if this.last != 4 {
            if this.ends[e] <= 0 {
                this.rune(me, e, "appear", false);
                this.rune(me, e, "stay", true);
            }
            this.ends[e] = me.age + me.info(1);
        }
        this.last = e;
        me.effect(`elementalchain/lastelement${e}0`, 1, 0, me.height + 8);
        me.effect(`elementalchain/lastelement${e}1`, 1, 0, me.height + 8);
    }
    let lit = 0;
    for e in 0..4 {
        if this.ends[e] <= 0 { continue; }
        if me.age < this.ends[e] {
            lit += 1;
            continue;
        }
        this.ends[e] = 0.0;
        this.put_out(me, e);
        this.rune(me, e, "activate", false);
    }
    if lit == this.lit { return; }
    this.lit = lit;
    if lit > 0 { me.boost("elemental burn", 0, #{ intelligence: me.info(1 + lit) }); } else { me.unboost("elemental burn"); }
}

fn buff_end(me) {
    me.unboost("elemental burn");
    for e in 0..4 { this.put_out(me, e); }
}

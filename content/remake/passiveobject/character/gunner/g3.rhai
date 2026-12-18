// G-3 Raptor drone (22252): locks onto nearby enemies and beams them every gap ms.
fn start(me) {
    me.strike(0);
    me.percent(this.percent);
    me.last(this.life);
}

fn tick(me) {
    let foes = me.foes_round(this.range);
    if foes.len > 0 {
        let f = foes[this.slot.to_int() % foes.len];
        me.shift_to(f.x + (this.slot - 0.5) * 30, f.y);
        if me.every(this.gap) {
            me.again();
            me.hit_once(f);
        }
    } else if me.master != () {
        me.shift_to(me.master.x + (this.slot - 0.5) * 35, me.master.y);
    }
}

fn over(me) { me.done(); }

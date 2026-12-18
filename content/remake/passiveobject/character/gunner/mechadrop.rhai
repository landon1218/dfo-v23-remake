// Mech Drop bomber plane (22223): flies overhead dropping bomb explosions (22227) and combat Land Runners.
fn start(me) {
    me.move_at(240, 0, 0);
    this.dropped = 0;
    me.last(2200);
}

fn tick(me) {
    if this.dropped < this.count && me.every(160) {
        this.dropped += 1;
        let dx = me.random(-60, 120);
        let dy = me.random(-this.span_y / 2, this.span_y / 2);
        me.make(22227, dx, dy, -me.z, #{ percent: if this.dropped % 4 == 0 { this.red_pct } else { this.blast_pct } });
        if this.dropped % 3 == 0 {
            me.summon(60013, this.lv, dx, dy, 6000);
        }
    }
}

fn over(me) { me.done(); }

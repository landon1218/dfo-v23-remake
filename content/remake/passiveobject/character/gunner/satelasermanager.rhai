// Satellite Beam orbital laser (22211): tracks nearby enemies and sweeps devastating light damage over its duration.
fn start(me) {
    me.strike(0);
    me.power(this.init_power);
    me.last(this.life);
    this.first = true;
}

fn tick(me) {
    if me.every(this.gap) {
        if this.first {
            this.first = false;
            me.power(this.tick_power);
        }
        me.again();
        let foes = me.foes(400, 400, 220);
        if foes.len > 0 {
            me.face(foes[0]);
            let dy = min(80.0, max(-80.0, (foes[0].y - me.y) * 2));
            me.move_at(100, dy, 0);
        }
    }
}

fn over(me) { me.done(); }

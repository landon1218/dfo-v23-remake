// Teana Chaser orb (23037): giant golden chaser summoned during Teana Transformation.
fn start(me) {
    me.remember("power", this.power);
    me.last(this.life);
    this.fired = false;
}

fn tick(me) {
    if !this.fired {
        if me.recall("launch") > 0 {
            this.fired = true;
            me.strike(0);
            me.power(this.power);
            me.size(me.tuned("btx chaser size") * 100);
            let foes = me.foes(200, 450, 200);
            if foes.len > 0 {
                me.face(foes[0]);
                let dy = min(240.0, max(-240.0, (foes[0].y - me.y) * 4));
                me.move_at(660, dy, 0);
            } else {
                me.move_at(660, 0, 0);
            }
            me.last(650);
            return;
        }
        if me.master != () {
            let slot = if this.slot != () { this.slot } else { 0 };
            let ox = me.master.x - me.master.ahead * (30 + slot * 12);
            let oy = me.master.y + ((slot % 3) - 1) * 12;
            me.shift_to(ox, oy);
        }
    }
}

fn hit(me, foe) { me.done(); }
fn over(me) { me.done(); }

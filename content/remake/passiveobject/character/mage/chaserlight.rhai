// Light Chaser orb (23006): orbits master; on launch grants attack speed buff.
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
            me.element("light");
            let foes = me.foes(200, 450, 200);
            if foes.len > 0 {
                me.face(foes[0]);
                let dy = min(240.0, max(-240.0, (foes[0].y - me.y) * 4));
                me.move_at(620, dy, 0);
            } else {
                me.move_at(620, 0, 0);
            }
            me.last(650);
            return;
        }
        if me.master != () {
            let slot = if this.slot != () { this.slot } else { 0 };
            let ox = me.master.x - me.master.ahead * (26 + slot * 10);
            let oy = me.master.y + ((slot % 3) - 1) * 10;
            me.shift_to(ox, oy);
        }
    }
}

fn hit(me, foe) {
    if me.master != () && me.master.level_of("chaserlight") > 0 {
        me.master.boost("chaser_light", me.master.info_of("chaserlight", 5), #{
            attack_speed: me.master.info_of("chaserlight", 4),
        });
    }
    me.done();
}

fn over(me) { me.done(); }

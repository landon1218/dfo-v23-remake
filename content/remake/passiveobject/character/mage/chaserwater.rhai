// Water Chaser orb (23004): orbits master; on launch slows foe and grants physical defense buff.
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
            me.element("water");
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
    if me.master != () && me.master.level_of("chaserwater") > 0 {
        me.master.boost("chaser_water", me.master.info_of("chaserwater", 8), #{
            equipment_physical_defense: me.master.info_of("chaserwater", 7),
        });
        me.afflict(foe, "slow", [
            me.master.info_of("chaserwater", 2) / 10,
            me.master.info_of("chaserwater", 3),
            me.master.info_of("chaserwater", 4),
            me.master.info_of("chaserwater", 5),
            me.master.info_of("chaserwater", 6),
        ]);
    }
    me.done();
}

fn over(me) { me.done(); }

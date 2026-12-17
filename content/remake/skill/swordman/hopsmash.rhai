// Mountainous Wheel: leap and strike down. The longer the key is held, the further and the more often.
fn start(me) {
    me.stop();
    if me.stage == 0 {
        me.play("etc", 26);
        me.pace("fixed");
        return;
    }
    me.play("etc", 27);
    me.haste(lerp(me.fixed(6), me.fixed(7), this.part, 1) / 100);
    me.gravity(0);
    this.up = me.ms_until(3);
    this.down = me.ms_until(5);
    this.hits = lerp(me.fixed(8), me.fixed(9), this.part, 1).round();
    this.height = lerp(me.fixed(4), me.fixed(5), this.part, 1);
    this.lands = false;
    this.n = 1;
    me.move_at(lerp(me.fixed(2), me.fixed(3), this.part, 1) * 1000 / this.down, 0, 0);
    this.blow(me, if this.hits > 1 { 25 } else { 26 }, me.info(0));
    let size = if me.weapon == 3 { 1.2 } else { 1.0 };
    me.effect("hopsmash/sword", 1, 0, 0, size);
    me.effect("hopsmash/smash", 2, 0, 0, size);
}

fn tick(me) {
    if me.stage == 0 {
        if me.age >= me.fixed(1) || (!me.holds("skill") && me.age >= me.fixed(0)) {
            this.part = max(0.0, (min(me.age, me.fixed(1)) - me.fixed(0)) / (me.fixed(1) - me.fixed(0)));
            me.enter(1);
        }
        return;
    }
    if this.lands { return; }
    if me.age < this.up {
        let rest = 1 - me.age / this.up;
        me.set_height(max(0.5, this.height * (1 - rest * rest)));
    } else if me.age < this.down {
        let part = (me.age - this.up) / (this.down - this.up);
        me.set_height(max(0.5, this.height * (1 - part * part)));
        // So many blows on the way down, of which the last throws.
        if part * this.hits >= this.n {
            this.n += 1;
            if this.n >= this.hits { this.blow(me, 26, me.info(0)); } else { me.again(); }
        }
    } else {
        this.lands = true;
        me.set_height(0);
        me.stop();
        me.shake(3 + this.part * 3, 200);
        if me.level_of("bloodyvigorous") > 0 {
            me.make(20050, 123, 1, 0, #{
                power: me.info(1), blood: this.bleeding(me, 2), size: lerp(me.fixed(10), me.fixed(11), this.part, 1) / 3,
            });
        }
    }
}

fn frame(me, n) {
    if me.stage == 1 && n == 3 {
        me.weapon_sound(0);
        me.sound("SM_BOONGSAN");
    }
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
fn leave(me) { me.invincible(me.fixed(12)); }

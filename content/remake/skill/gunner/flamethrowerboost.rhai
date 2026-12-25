// Fire Pillar: a longer flame, with which he can walk slowly.
// Columns: 0 power, 1 longest time to fire, 2 ms between blows, 3 how fast he walks (0.1%), 4 percent. Fixed: 0 rest after
// having fired for the longest time, 1 time to take it out.
// The flames are pictures of his at the end of the barrel, and 22204 strikes whoever is in them.
fn start(me) {
    let fire = "subweapon/flamethrowerboost/fire_";
    let at = this.barrel(me, "flamethrower");
    if me.stage == 0 {
        this.draw_gun(me, "flamethrowerboost", 19, "frontrapid1", max(120, me.fixed(1)));
        return this.voice(me, "GN_FIRE", "FG_FIRE");
    }
    if me.stage == 1 {
        me.disarm();
        me.play("etc", 20);
        this.heavy_gun(me, "flamethrowerboost", "frontrapid2", true);
        let glow = this.off_his(me, "flamethrower");
        this.dress(me, "subweapon/flamethrower/body_glow_" + this.own(me, "man", "woman"), 1, 0, 0);
        this.dress(me, "subweapon/flamethrowerboost/weapon_glow", 1, glow[0], glow[1]);
        me.effect(fire + "start", 1, at[0], -at[1]);
        me.sound("FLAMETHROWER_FIRE");
        me.sound("FLAMETHROWER_LOOP");
        let rate = this.heavy_rate(me);
        me.make(22204, at[0], 0, at[1], #{
            power: me.info(0) * rate,
            percent: me.info(4) * rate,
            life: me.info(1),
            gap: max(100, me.info(2)),
            near: at[0] - 20,
        });
        let share = me.info(3) / 1000.0;
        me.steer(143 * share, 114 * share);
        this.burning = false;
        me.last(me.info(1));
        return;
    }
    this.put_out(me);
    this.undress(me);
    this.heavy_gun(me, "flamethrowerboost", "frontrapid2", true);
    me.effect(fire + "end", 1, at[0], -at[1]);
    me.last(max(150, me.fixed(0) * min(1.0, this.fired / me.info(1))));
}

fn tick(me) {
    if me.stage != 1 { return; }
    let at = this.barrel(me, "flamethrower");
    for fire in me.made(22204) { fire.shift_to(me.x + at[0] * me.ahead, me.y); }
    if !this.burning && me.age >= 350 {
        this.burning = true;
        let at = this.barrel(me, "flamethrower");
        this.dress(me, "subweapon/flamethrowerboost/fire_loop", 1, at[0], -at[1]);
    }
    if me.age > 450 && !me.holds("skill") { this.rest(me); }
}

fn put_out(me) { for fire in me.made(22204) { fire.fade(0); } }

fn rest(me) {
    this.fired = me.age;
    me.enter(2);
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else if me.stage == 1 { this.rest(me); } else { me.done(); }
}

fn leave(me) {
    this.put_out(me);
    this.undress(me);
}

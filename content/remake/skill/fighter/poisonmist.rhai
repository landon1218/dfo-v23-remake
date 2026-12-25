// Poison Mist: a cloud of poison before her. Enemies in it are poisoned, friends in it cannot be seen. Used again, the
// cloud bursts. Columns: 0 poison level, 1 how long, 2 the burst's damage, 3-4 poison time and damage.
// Fixed: 0 how wide, 1 how high it reaches, 2 most bursts on one enemy.
const USE = ["again"];

fn start(me) {
    me.stop();
    if me.lingering {
        me.play("etc", 27);
        me.effect("poisonmist/explosion", 1);
        for mist in me.made(21018) {
            mist.remember("burst", 1);
            me.make(21019, mist.x - me.x, mist.y - me.y, 0, #{ power: me.info(2), hits: me.fixed(2), size: me.fixed(0) * 100 / 500 });
        }
        me.stop_lingering();
        return;
    }
    me.play("etc", 26);
    me.effect("poisonmist/start", 1);
    me.sound("FT_POISON_MIST");
    this.made = false;
}

fn frame(me, n) {
    if me.lingering || this.made == true || n < 2 { return; }
    this.made = true;
    me.sound("CLAY_SHOOT");
    me.scene("poisonmist/throwland", me.tuned("pm x offset"), 1, 0);
    me.make(21018, me.tuned("pm x offset"), 0, 0, #{
        wide: me.fixed(0), high: me.fixed(1), time: me.info(1),
        poison: [100, me.info(0), me.info(3), me.info(4) * this.poison_bonus(me)],
    });
    me.linger(me.info(1));
}

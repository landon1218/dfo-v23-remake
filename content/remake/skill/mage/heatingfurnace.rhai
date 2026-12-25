// Raging Flame Furnace: a furnace (23056) whose pump she jumps on; with every jump it throws out burning coals (23058),
// more often the faster she hits the key, and where the arrow keys point. At the end it blows up. The jump key ends it.
// Columns: 0 how long, 1 power of the furnace's explosion (a great one has 5), 2-3 of a coal's explosion for a success and
// a great one, 4 of a coal of a failure, 6 what the furnace can take (not in use).
// Fixed: 6 rest after (not in use), 7 how many hits of the key a second are most, 8-9 speed of her jumps in percent, 10-11 time
// between two throws, fastest and slowest, 12, 15 size of a coal's explosion, great and otherwise, 13, 16 of the furnace's,
// 14 how many coals of one throw can hit the same enemy.
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 47);
        me.sound("WZ_FH_FURNACE");
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        me.casting(ms);
        me.last(ms);
        return;
    }
    if me.stage == 1 {
        let roll = this.witch_roll(me, "friendlyjol");
        this.roll = roll;
        this.outcome(me, roll);
        this.turned_out(me, "heatingfurnace", roll, 0, 0);
        me.armor("super");
        me.make(23056, 80, 0, 0, #{
            roll: roll, coal: me.info(if roll == 0 { 4 } else { 1 + roll }), blast: me.info(if roll == 2 { 5 } else { 1 }),
            coal_size: me.fixed(if roll == 2 { 12 } else { 15 }), blast_size: me.fixed(if roll == 2 { 13 } else { 16 }),
            gaps: [me.fixed(11), me.fixed(10)], taps: me.fixed(7), most: me.fixed(14),
        });
        me.last(1000);
        return;
    }
    me.armor("super");
    me.play("etc", 48);
    me.last(me.info(0) + if me.level_of("friendlyjol") > 0 { me.info_of("friendlyjol", 13) } else { 0 });
}

fn tick(me) {
    if me.stage != 2 { return; }
    let taps = this.mash(me);
    me.remember("furnace", taps);
    me.remember("furnace x", me.way_x * me.ahead);
    me.remember("furnace y", me.way_y);
    me.haste(this.by_mash(me.fixed(8), me.fixed(9), taps, me.fixed(7)) / 100);
    if me.finished {
        me.play("etc", 48);
        if me.chance(30) { me.sound("WZ_FH_FURNACE_PUSH_0" + (1 + me.pick(2))); }
    }
    if me.pressed("jump") { me.done(); }
}

fn over(me) { if me.stage < 2 { me.enter(me.stage + 1); } else { me.done(); } }

fn leave(me) { if me.stage == 2 { me.invincible(500); } }

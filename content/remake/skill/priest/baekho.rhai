// White Tiger: alone it lends friends near it speed, higher jumps and weapons of Light; two or more pass a ball of
// lightning round among them instead, the stronger the more they are. None can stand right beside another.
// Columns: 0 duration ms, 1 HP, 2 move speed+ (0.1%), 3 lightning damage %.
// Fixed: 0 rest after, 1 how near another none can stand, 2 how wide it helps, 3 jump+, 4 and 5 from how far on the
// ball grows weaker and until where, 6 how strong it is then in percent, 7-9 how much stronger it is with three, four
// and five of them, 10-13 how long until the next ball once it has gone round, with two to five of them.
// Code: 00712390 state 0xa skill 0x46 (makes 24020 at bh x offset).
fn ready(me) {
    let x = me.x + me.tuned("bh x offset") * me.ahead;
    for one in me.made(24020) { if abs(one.x - x) < me.fixed(1) && abs(one.y - me.y) < me.fixed(1) / 2 { return false; } }
    true
}

fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.sound("PR_BEKHO");
        return;
    }
    me.sound("BECK_IN");
    me.make(24020, me.tuned("bh x offset"), 0, 0, #{
        life: me.info(0),
        hp: me.info(1),
        move_speed: me.info(2),
        jump_power: me.fixed(3),
        percent: me.info(3),
        aura_r: me.fixed(2) / 2,
        init_delay: me.tuned("bh init delay"),
    });
}

fn over(me) { this.after_spell(me); }

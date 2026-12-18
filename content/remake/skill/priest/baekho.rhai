// White Tiger: summons a White Tiger guardian that boosts allies' move speed and jump, and fires lightning bolts
// between tigers (growing stronger and faster as more tigers stand in the room).
// Columns: 0 duration ms, 1 HP, 2 move speed+ (0.1%), 3 lightning damage %.
// Fixed: 0 rest after, 1 min spacing, 2 aura diameter, 3 jump+, 7-9 damage bonus % for 3/4/5 tigers, 10-13 fire cd ms.
// Code: 00712390 state 0xa skill 0x46 (makes 24020 at bh x offset).
fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.sound("PR_BEKHO");
        return;
    }
    me.make(24020, me.tuned("bh x offset"), 0, 0, #{
        life: me.info(0),
        move_speed: me.info(2),
        jump_power: me.fixed(3),
        percent: me.info(3),
        aura_r: me.fixed(2) / 2,
        init_delay: me.tuned("bh init delay"),
    });
}

fn over(me) { this.after_spell(me); }

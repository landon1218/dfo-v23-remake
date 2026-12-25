// Suppression Amulet: plants an amulet whose field slows enemies' movement, jump, and accuracy.
// Columns: 0 duration ms, 1 move speed- (0.1%), 2 jump power- (0.1%), 3 hit rate- (0.1%), 4 amulet HP.
// Fixed: 0 rest after, 1 field diameter, 2-4 champion/named/boss effect %.
// Code: 00712390 state 0xa skill 0x27 (makes 24010 at ot create x offset).
fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.sound("PR_CONTROL");
        me.sound("LIGH_GET_01");
        return;
    }
    me.sound("LIGH_GET_02");
    me.make(24010, me.tuned("ot create x offset"), 0, 0, #{
        life: me.info(0),
        hp: me.info(4),
        radius: me.fixed(1) / 2,
        move_slow: me.info(1),
        jump_slow: me.info(2),
        hit_down: me.info(3) / 10,
        champ: me.fixed(2) / 100.0,
        named: me.fixed(3) / 100.0,
        boss: me.fixed(4) / 100.0,
    });
}

fn over(me) { this.after_spell(me); }

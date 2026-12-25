// Deflection Wall: creates a slowly advancing wall of light that blocks enemy blows.
// Columns: 0 HP, 1 lifetime ms. Fixed: 0 rest after, 1 move speed px/s. Code: 00712390 state 0xa skill 0x1b (makes 24004).
fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.sound("R_PR_DWALL");
        return;
    }
    me.sound("DW_OPEN");
    me.make(24004, 60, 0, 0, #{ hp: me.info(0), life: me.info(1), speed: me.fixed(1) });
}

fn over(me) { this.after_spell(me); }

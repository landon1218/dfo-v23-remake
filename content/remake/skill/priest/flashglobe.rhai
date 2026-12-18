// Flash Sphere: launches a slow sphere of light that pulses damage and explodes with a stun.
// Columns: 0 pulse power, 1 explosion power, 2 lifetime ms, 3 stun level, 4 stun duration ms.
// Fixed: 0 rest after, 1 multi-hit interval ms, 2 stun range diameter, 3 stun chance (0.1%).
// Code: 00712390 state 0xa skill 0x1c (makes 24005 at 60, 0, 60).
fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.sound("PR_FGLOVE");
        me.sound("HW_GET");
        return;
    }
    me.sound("FG_OUT");
    me.make(24005, 60, 0, 60, #{
        pulse: me.info(0),
        blast: me.info(1),
        life: me.info(2),
        gap: me.fixed(1),
        radius: me.fixed(2) / 2,
        stun: [me.fixed(3) / 10, me.info(3), me.info(4)],
    });
}

fn over(me) { this.after_spell(me); }

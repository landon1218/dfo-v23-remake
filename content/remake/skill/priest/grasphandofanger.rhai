// Furious Grab: summons a demonic hand that stretches forward and grips enemies, potentially immobilizing them.
// Columns: 0 stretch damage, 1 grab damage, 2 hold chance (0.1%), 3 hold level, 4 hold ms. Fixed: 0 rest after.
// Code: 00712390 state 0xa skill 0x40 (makes 24003 at 60, 0, 60).
fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.wear("grasphandofanger/cast1", 2);
        me.wear("grasphandofanger/cast2", 1);
        me.sound("PR_LAUGH_01");
        me.sound("GHOANGER_GET");
        return;
    }
    me.drop("grasphandofanger/cast1");
    me.drop("grasphandofanger/cast2");
    me.effect("grasphandofanger/blast1", 2);
    me.effect("grasphandofanger/blast2", 1);
    me.sound("GHOANGER");
    me.make(24003, 60, 0, 60, #{
        stretch: me.info(0),
        grab: me.info(1),
        hold: [me.info(2) / 10, me.info(3), me.info(4)],
    });
}

fn over(me) { this.after_spell(me); }
fn leave(me) {
    me.drop("grasphandofanger/cast1");
    me.drop("grasphandofanger/cast2");
}

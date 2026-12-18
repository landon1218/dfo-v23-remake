// Divine Invocation: increases strength and intelligence of all allies in range.
// Columns: 0 duration ms, 1 str+, 2 int+. Fixed: 0 range diameter, 1 rest after. Code: 00712390 state 0xa skill 0x2d.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("gloriousbless/cast1", 1);
        me.wear("gloriousbless/cast2", -1);
        me.sound("POPAIN_GET");
        return;
    }
    me.drop("gloriousbless/cast1");
    me.drop("gloriousbless/cast2");
    me.effect("gloriousbless/blast1", 1);
    me.effect("gloriousbless/blast2", -1);
    me.sound("BOG_OUT");
    me.sound("PR_MOONLIGHT");
    for friend in this.party_near(me, me.fixed(0)) {
        friend.boost("gloriousbless", me.info(0), #{ strength: me.info(1), intelligence: me.info(2) });
        friend.effect("gloriousbless/buff", 1);
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) {
    me.drop("gloriousbless/cast1");
    me.drop("gloriousbless/cast2");
}

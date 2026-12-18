// Cure: removes abnormal statuses from allies in range.
// Columns: 0 number of statuses cured. Fixed: 0 range diameter, 1 rest after. Code: 00712390 state 0xa skill 0x34.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("curecast1", 1);
        me.sound("R_PR_CURE");
        me.sound("GET_01");
        return;
    }
    me.drop("curecast1");
    me.effect("curecast2", 1);
    me.sound("CURE_SEND");
    for friend in this.party_near(me, me.fixed(0)) {
        friend.cure("");
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) { me.drop("curecast1"); }

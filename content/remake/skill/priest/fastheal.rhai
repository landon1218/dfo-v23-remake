// Fast Heal: rapidly heals nearby allies over a brief time.
// Columns: 0 duration ms, 1 total heal amount. Fixed: 0 range diameter, 1 rest after.
// Code: 00712390 state 0xa skill 0x37.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("slowhealcast1", 1);
        me.sound("PR_HEAL_FAST");
        me.sound("GET_01");
        return;
    }
    me.drop("slowhealcast1");
    me.effect("slowhealcast2", 1);
    me.effect("slowhealcastwave", -1);
    me.sound("FASTHEAL_SEND");
    me.cool();
    me.linger(me.info(0));
    for friend in this.party_near(me, me.fixed(0)) {
        friend.sound("FASTHEAL_GET");
    }
}

fn buff_tick(me) {
    if !me.every(200) { return; }
    let steps = max(1, me.info(0) / 200);
    let each = me.info(1) / steps;
    for friend in this.party_near(me, me.fixed(0)) {
        friend.heal(each);
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) { me.drop("slowhealcast1"); }

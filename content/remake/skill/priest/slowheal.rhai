// Slow Heal: slowly regenerates HP of nearby allies over time.
// Columns: 0 duration ms, 1 total heal amount. Fixed: 0 range diameter, 1 rest after.
// Code: 00712390 state 0xa skill 0x33.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("slowhealcast1", 1);
        me.sound("PR_HEAL_SLOW");
        me.sound("GET_01");
        return;
    }
    me.drop("slowhealcast1");
    me.effect("slowhealcast2", 1);
    me.effect("slowhealcastwave", -1);
    me.sound("SLOWHEAL_SEND");
    me.cool();
    me.linger(me.info(0));
    for friend in this.party_near(me, me.fixed(0)) {
        friend.sound("SLOWHEAL_GET");
    }
}

fn buff_tick(me) {
    if !me.every(500) { return; }
    let steps = max(1, me.info(0) / 500);
    let each = me.info(1) / steps;
    for friend in this.party_near(me, me.fixed(0)) {
        friend.heal(each);
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) { me.drop("slowhealcast1"); }

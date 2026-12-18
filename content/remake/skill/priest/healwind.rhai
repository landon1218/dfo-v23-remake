// Healing Wind: heals all allies in range over 5 seconds.
// Columns: 0 duration ms, 1 total heal amount. Fixed: 0 range diameter, 1 rest after.
// Code: 00712390 state 0xa skill 0x1a.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("healwind/cast", 1);
        me.sound("PR_HWIND");
        me.sound("HW_GET");
        return;
    }
    me.drop("healwind/cast");
    me.effect("healwind/buff1", -1);
    me.effect("healwind/buff2", 1);
    me.effect("healwind/buff3", 1);
    me.effect("healwind/floor", -1);
    me.sound("HW_OUT");
    me.cool();
    me.linger(me.info(0));
}

fn buff_tick(me) {
    if !me.every(250) { return; }
    let steps = max(1, me.info(0) / 250);
    let each = me.info(1) / steps;
    for friend in this.party_near(me, me.fixed(0)) {
        friend.heal(each);
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) { me.drop("healwind/cast"); }

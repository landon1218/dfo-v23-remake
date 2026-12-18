// Strike: increases physical weapon attack and hit rate for nearby allies.
// Columns: 0 duration ms, 1 physical attack+, 2 hit rate+ (0.1%). Fixed: 0 range diameter, 1 rest after.
// Code: 00712390 state 0xa skill 7.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("strikingcast1", 1);
        me.sound("PR_STRIKING");
        me.sound("GET_01");
        return;
    }
    me.drop("strikingcast1");
    me.effect("strikingcast2", 1);
    me.sound("STRIKING_SEND");
    for friend in this.party_near(me, me.fixed(0)) {
        friend.boost("striking", me.info(0), #{ equipment_physical_attack: me.info(1), hit_rate: me.info(2) });
        friend.effect("strikingbuff", 1);
        friend.sound("STRIKING_GET");
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) { me.drop("strikingcast1"); }

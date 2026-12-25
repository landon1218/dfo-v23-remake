// Wisdom Blessing: increases magical attack, intelligence, vitality, and spirit of nearby allies.
// Columns: 0 duration ms, 1 magical attack+, 2 int+, 3 vit+, 4 spi+. Fixed: 0 range diameter, 1 rest after.
// Code: 00712390 state 0xa skill 0x35.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("blesscast1", 1);
        for n in 1..=2 { me.pour("blessparticle" + n, 0, 0, 0); }
        me.sound("R_PR_BLESS");
        me.sound("GET_01");
        return;
    }
    me.drop("blesscast1");
    for n in 1..=2 { me.stem("blessparticle" + n); }
    me.effect("blesscast2", 1);
    me.sound("BLESS_SEND");
    for friend in this.party_near(me, me.fixed(0)) {
        friend.boost("bless", me.info(0), #{
            equipment_magical_attack: me.info(1),
            intelligence: me.info(2),
            vitality: me.info(3),
            spirit: me.info(4),
        });
        friend.effect("bless1", 1);
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) {
    me.drop("blesscast1");
    for n in 1..=2 { me.stem("blessparticle" + n); }
}

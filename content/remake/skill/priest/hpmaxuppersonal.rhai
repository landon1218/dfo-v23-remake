// Heaven's Melody: increases max HP of nearby allies.
// Columns: 0 hp_max+, 1 duration ms. Fixed: 0 range diameter, 1 rest after. Code: 00712390 state 0xa skill 0x13.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("hpmaxup/personalcast", 1);
        me.sound("PR_MELODY");
        me.sound("HW_GET");
        return;
    }
    me.drop("hpmaxup/personalcast");
    me.effect("hpmaxup/personalblast", 1);
    me.sound("MOH_OUT");
    for friend in this.party_near(me, me.fixed(0)) {
        friend.boost("hpmaxup", me.info(1), #{ hp_max: me.info(0) });
        friend.heal(me.info(0));
        friend.effect("hpmaxup/buff", 1);
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) { me.drop("hpmaxup/personalcast"); }

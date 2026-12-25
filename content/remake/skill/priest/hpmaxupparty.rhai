// Heaven's Harmony: raises max HP and max MP (%) for the whole party in range.
// Columns: 0 hp_max+, 1 mp_max+ %, 2 duration ms. Fixed: 0 range diameter, 1 rest after.
// Code: 00712390 state 0xa skill 0x18.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.sound("PR_HARMONY");
        me.sound("ROL_GET");
        return;
    }
    me.sound("HOH_OUT");
    me.effect("hpmaxup/partyblast", 1);
    me.effect("hpmaxup/partyfloor", -1);
    for friend in this.party_near(me, me.fixed(0)) {
        friend.boost("hpmaxup", me.info(2), #{ hp_max: me.info(0), mp_max: this.share(me.info(1)) });
        friend.heal(me.info(0));
        friend.effect("hpmaxup/buff", 1);
    }
}

fn over(me) { this.after_spell(me); }

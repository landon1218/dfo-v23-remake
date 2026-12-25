// Camouflage: cloaks the Mechanic and nearby allies so enemies cannot see them.
// Columns: 0 duration ms. Fixed: 0 rest after, 1 range diameter.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return this.voice(me, "GN_CAMOUFLAGE", "FG_KAMO"); }
    me.sound("CAMOUFLAGE_DISAPPEAR");
    for friend in this.party_near(me, me.fixed(1)) {
        friend.hide(me.info(0));
    }
}

fn over(me) { this.after_spell(me); }

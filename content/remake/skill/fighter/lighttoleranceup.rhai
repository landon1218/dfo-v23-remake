// Solar Shield: everyone near resists light and magic better. Columns: 0 how long, 1 light resistance, 2 magical
// defense. Fixed: 0 rest after, 1 how wide.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("FT_SUN_CURTAIN"); }
    for friend in this.party_near(me, me.fixed(1)) {
        friend.boost("solar shield", me.info(0), #{ light_resistance: me.info(1), equipment_magical_defense: me.info(2) });
        friend.sound("BUFF_SUNCURTAIN");
    }
}

fn over(me) { this.after_spell(me); }

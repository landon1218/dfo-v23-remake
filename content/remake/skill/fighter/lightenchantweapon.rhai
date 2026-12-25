// Khai: light comes into the weapons of everyone near; their blows of the weapon are of light and light hurts more.
// Columns: 0 light damage in percent (100 is no more), 1 how long. Fixed: 0 rest after, 1 how wide.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return; }
    me.sound("NEN_BEGIN");
    for friend in this.party_near(me, me.fixed(1)) {
        friend.boost("khai", me.info(1), #{ weapon_element: 4, light_damage: me.info(0) - 100 });
    }
}

fn over(me) { this.after_spell(me); }

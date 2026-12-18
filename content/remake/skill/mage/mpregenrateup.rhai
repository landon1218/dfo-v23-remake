// Ancient Library: gives back mana bit by bit. If she is close enough to Florae (Befriend Florae at `fixed(1)`), all of
// the party within `fixed(2)` px get it too. Columns: 0 how long, 1 how much in all. Fixed: 0 rest after.
// Source: state 0xa of the Mage's skill code, skill 0x29; pictures 005938e0.
fn start(me) {
    if !this.cast(me, 3, 4, 0, 0, me.fixed(0)) {
        me.sound("WZ_ANCIENT_LIBRARY");
        return;
    }
    me.linger(me.info(0));
}

fn over(me) { this.after_cast(me); }

fn buff_start(me) {
    this.blessed = [me];
    if me.level_of("friendlyfluorescent") >= me.fixed(1) { this.blessed = this.party_near(me, me.fixed(2)); }
    for one in this.blessed {
        one.effect("character/mage/effect/animation/mpregenrateupstart", 1);
        one.wear("character/mage/effect/animation/mpregenrateuploop", 1);
    }
}

fn buff_tick(me) {
    if !me.every(500) { return; }
    for one in this.blessed { if one.alive { one.restore(me.info(1) * 500 / me.info(0)); } }
}

fn buff_end(me) {
    for one in this.blessed { one.drop("character/mage/effect/animation/mpregenrateuploop"); }
}

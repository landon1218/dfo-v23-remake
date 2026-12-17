// Draw Sword: a wide cut all around. Masters of the katana and the light sabre cut a second time.
fn start(me) {
    me.play("etc", 8);
    me.stop();
    if me.stage == 0 {
        this.blow(me, 8, me.info(0));
        me.sound("SM_BAL_READY");
        return;
    }
    me.set_frame(1);
    let skill = if me.weapon == 1 { "blademastery" } else { "lightswordmastery" };
    let first = if me.weapon == 1 { 4 } else { 8 };
    this.blow(me, 8, me.info_of(skill, first));
    me.status(if me.weapon == 1 { "bleeding" } else { "lightning" }, [
        me.info_of(skill, first + 1) / 10, me.info_of(skill, first + 2), me.info_of(skill, first + 3), me.info_of(skill, first + 4),
    ]);
}

// Who may cut twice.
fn master_of_it(me) {
    this.master_of(me, 1, "blademastery", 2) || this.master_of(me, 5, "lightswordmastery", 3)
}

fn frame(me, n) {
    if n == 2 {
        me.sound("SM_BAL_SHOT");
        me.weapon_sound(0);
        // The light of the cut has the colour of the weapon.
        let light = if me.stage == 0 { "blue" } else if me.weapon == 5 { "white" } else { "red" };
        me.effect("momentaryslash/momentaryslash_none_under", -2);
        me.effect("momentaryslash/momentaryslash_none_upper", 1);
        me.effect("momentaryslash/momentaryslash_" + light + "_ldodge_under", -1);
        me.effect("momentaryslash/momentaryslash_" + light + "_ldodge_upper", 2);
    }
    if n == 8 {
        me.sound("SWD_BAL_END");
        if me.stage == 0 && this.master_of_it(me) { me.enter(1); }
    }
}

// Ghost Slash: one heavy blow by the ghost of the arm. With Ghost Slash Drive it can be charged,
// and the ghost that was called last then strikes as well.

fn start(me) {
    me.play("etc", 1);
    me.stop();
    switch me.stage {
        0 if me.level_of("hardattackcharge") > 0 && me.holds("skill") => {
            // Frames pass until the arm is raised.
            this.ms = me.fixed_of("hardattackcharge", 1);
            this.bonus = 0;
            me.pause();
            me.sound("SM_GUE_CHARGE");
            me.wear("hardattackoncharge1", 1);
            me.wear("hardattackoncharge2", 2);
        }
        0 | 1 => this.strike_down(me),
        _ => {
            me.play("etc", 17);
            me.strike(20);
            me.slide(me.fixed_of("hardattackcharge", 2), me.fixed_of("hardattackcharge", 3));
            me.scene("hardattackchargeafterdust", 0, 0, 0);
            me.effect("wave-down", 1);
            me.effect("wave-up", 2);
            let ghost = if me.lingers("saya") || me.boosted("saya called") { 1 } else if me.boosted("bremen called") { 2 } else { 0 };
            me.sound(["GHOST_DRIVE_KHAZAN", "GHOST_DRIVE_SAYA", "GHOST_DRIVE_BREMEN"][ghost]);
            let status = switch ghost {
                1 => ["freeze", me.info_of("hardattackcharge", 7), me.info_of("hardattackcharge", 8), me.info_of("hardattackcharge", 9)],
                2 => ["sleep", me.info_of("hardattackcharge", 10), me.info_of("hardattackcharge", 11), me.info_of("hardattackcharge", 12)],
                _ => (),
            };
            me.make(20023, 0, 0, 1, #{
                motion: ghost * 2, layers: [[ghost * 2 + 1, 1]], attack: ghost,
                percent: me.info_of("hardattackcharge", 1 + ghost), status: status,
            });
            if ghost == 0 {
                me.boost("ghost drive", me.info_of("hardattackcharge", 6), #{
                    strength: me.info_of("hardattackcharge", 4), intelligence: me.info_of("hardattackcharge", 5),
                });
            }
        }
    }
}

fn strike_down(me) {
    if me.stage == 1 { me.set_frame(1); }
    me.strike(0);
    me.percent(me.info(0) * (1 + (this.bonus ?? 0) / 100.0));
    me.hit_sound(2);
    me.sound("R_SM_GUE");
    me.weapon_sound(0);
    let size = me.fixed(0) / 100;
    me.effect("hardattack1", 1, 40, 0, size);
    me.effect("hardattack2", 2, 40, 0, size);
}

fn tick(me) {
    if me.stage != 0 || this.ms == () { return; }
    if me.after(this.ms) {
        me.drop("hardattackoncharge1");
        me.drop("hardattackoncharge2");
        me.scene("hardattackfullcharge2", 0, 0, 0);
        me.scene("hardattackfullcharge1", 0, 0, 0);
        me.sound("GHOSTSLASH_CHARGE_END");
        me.outline([255, 255, 255, 200]);
    }
    if !me.holds("skill") {
        this.full = me.age >= this.ms;
        this.bonus = lerp(0, me.info_of("hardattackcharge", 0), me.age, this.ms);
        me.enter(1);
    }
}

fn frame(me, n) {
    if me.stage == 1 && n == 3 { me.sound("GHOSTSLASH_CRY"); }
    if me.stage == 1 && n == 9 && this.full == true { me.enter(2); }
}

fn leave(me) {
    me.drop("hardattackoncharge1");
    me.drop("hardattackoncharge2");
    me.no_outline();
}

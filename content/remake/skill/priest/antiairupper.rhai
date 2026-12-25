// Giant Weapon Launcher: the giant weapon swings up over his head and launches enemies before him. With Lurking Dragon
// the swing can be held to charge it: stronger, throwing higher, a blade that flies with it and, charged fully, a
// quake where the weapon lands behind him. Columns: 0 percent, 1 how high it throws.
// Lurking Dragon's fixed entries used: 4 longest charge, 5 more damage in percent, 6 higher, 7 the blade's share,
// 8 the quake's width, 9 the quake's share. Code: 00712390 state 0x14, 0070d7d0 state 0x14, 00711b80.
fn ready(me) { this.armed(me) }

fn start(me) {
    me.play("etc", 1);
    me.stop();
    me.strike(2);
    me.percent(me.info(0));
    me.raise(me.info(1));
    this.percent = me.info(0);
    this.charge = ();
    me.sound("PR_ANTIAIR");
}

fn tick(me) {
    let charge = this.charging(me, 2, 4);
    if charge < 0 { return; }
    this.percent = me.info(0) * this.by_charge(100, 100 + me.fixed_of("chargeweapon", 5), charge) / 100;
    me.percent(this.percent);
    me.raise(me.info(1) + this.by_charge(0, me.fixed_of("chargeweapon", 6), charge));
}

fn frame(me, n) {
    if n == 2 { me.weapon_sound(0); }
    let full = this.charge != () && this.charge >= 100;
    if n == 3 && full {
        me.make(24017, 0, 0, 0, #{ percent: this.percent * me.fixed_of("chargeweapon", 7) / 100 });
        me.sound("AUPPER_SWING_2");
    }
    if n == 5 {
        if !full { return me.sound("AUPPER_CRASH"); }
        // Where the weapon comes down behind him, by the kind of weapon.
        let behind = [-153, -114, -163, -170, -186][max(0, min(me.weapon, 4))];
        me.make(24018, behind, 0, 0, #{
            percent: this.percent * me.fixed_of("chargeweapon", 9) / 100, size: me.fixed_of("chargeweapon", 8) * 100 / 298,
        });
        me.sound("NANK_CRASH");
    }
}

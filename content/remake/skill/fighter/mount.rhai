// Mount: sit upon an enemy lying on the ground and punch it seven times. With Raging Vulcan anyone in an abnormal state
// will do, and each blow sends out a shockwave. Columns: 0 percent, 1 last shockwave, 2 its size.
// Fixed: 0 blows, 1 out of reach after.
fn start(me) {
    let crazy = me.level_of("crazymount") > 0;
    switch me.stage {
        0 => {
            me.play("etc", 7);
            me.strike(3);
            me.effect("mounttry", 1);
        }
        1 => {
            let foe = this.foe;
            this.crazy = crazy;
            this.blows = 0;
            this.most = if crazy { me.fixed_of("crazymount", 0) } else { me.fixed(0) };
            me.stop();
            me.shift_to(foe.x + 30 * foe.ahead, foe.y + 1);
            me.face(!foe.left);
            me.hold(foe, (foe.x - me.x) * me.ahead, foe.y - me.y, 0);
            if crazy {
                me.play("etc", 31);
                me.effect("crazymountstart", 1);
                me.sound("FT_CRAZY_VOLCAN");
            } else {
                me.play("etc", 8);
            }
            me.sound("RIDE");
            me.sound("FT_MOUNTAIN");
        }
        _ => {
            this.blows += 1;
            let last = this.blows >= this.most;
            if this.crazy {
                me.play("etc", if last { 34 } else { 32 + this.blows % 2 });
                if last { me.effect("crazymountend", 1); }
            } else {
                me.play("etc", if last { 40 } else { 9 + this.blows % 2 });
                if last { me.scene("mountend", 0, 0, 0); }
            }
            this.blow(me, last);
        }
    }
}

fn hit(me, foe) {
    if me.stage != 0 || this.foe != () { return; }
    let crazy = me.level_of("crazymount") > 0;
    if !(foe.lies || crazy && foe.ailments > 0) { return; }
    if !foe.lies && !foe.holdable { return; }
    if !me.hold(foe, (foe.x - me.x) * me.ahead, foe.y - me.y, 0) { return; }
    this.foe = foe;
    me.pose(foe, "down", 0);
    me.invincible(60000);
    me.enter(1);
}

fn blow(me, last) {
    let foe = this.foe;
    me.pose(foe, "down", 0);
    me.sound("R_FT_MOUNTAIN_ATK");
    let ailing = foe.ailments;
    if this.crazy {
        // Raging Vulcan's columns: 0 stronger blows in percent, 1 bigger shockwaves in percent, 2 last shockwave on
        // top, 3 and 4 stronger and wider in percent for each abnormal state, 5 last shockwave size.
        let percent = me.info(0) * (100 + me.info_of("crazymount", 0)) / 100 * (100 + me.info_of("crazymount", 3) * ailing) / 100;
        me.strike(21);
        me.percent(percent);
        me.hit(foe);
        me.disarm();
        if last {
            me.make(21025, 53, 0, 17, #{
                power: me.info(1) + me.info_of("crazymount", 2), spare: foe,
                size: me.info_of("crazymount", 5) + me.info_of("crazymount", 4) * ailing,
            });
            me.shake(10, 300);
        } else {
            me.make(if this.blows % 2 == 0 { 21026 } else { 21027 }, 53, 0, 17, #{
                percent: me.fixed_of("crazymount", 2) * percent / 100, spare: foe,
                size: me.info(2) * (100 + me.info_of("crazymount", 1)) / 100 + me.info_of("crazymount", 4) * ailing,
            });
            me.shake(3, 10);
        }
        return;
    }
    me.strike(5);
    me.percent(me.info(0));
    me.hit(foe);
    me.disarm();
    me.weapon_sound(3);
    if last { me.make(21024, 53, 0, 17, #{ power: me.info(1), spare: foe, size: me.info(2) }); }
}

fn over(me) {
    if me.stage == 0 { return me.done(); }
    if this.blows < this.most && this.foe.alive { me.enter(2); } else { me.done(); }
}

fn leave(me) {
    if this.foe != () { me.lay(this.foe); }
    me.invincible(if this.foe == () { 0 } else { me.fixed(1) });
}

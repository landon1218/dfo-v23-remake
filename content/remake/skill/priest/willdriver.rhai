// Will Driver: plants the Monk's giant weapon into the ground (creating an aura that boosts speed and jump, plus
// weapon-specific Will Mastery bonuses), or reclaims it when already planted.
// Fixed: 0 move speed (0.1%), 1 attack speed (0.1%), 2 jump power (0.1%), 3 aura width, 4 reclaim cast ms, 5 reclaim rest ms.
// Code: 00712390 state 0x1b (plant) and 0xa skill 0xd (reclaim); 0070d7d0 case 0x1b makes object 24002 at (37, 7, 0).
fn start(me) {
    if me.stage == 0 {
        let planted = me.made(24002);
        if planted.len > 0 {
            this.reclaim = true;
            me.play("throw", 2);
            me.stop();
            let ms = me.fixed(4) / me.cast_speed;
            me.within(ms);
            me.last(ms);
            me.casting(ms);
            me.sound("PR_RETAKE");
            return;
        }
        this.reclaim = false;
        this.planted = false;
        me.play("etc", 12);
        me.stop();
        me.sound("PR_DRIVER");
        return;
    }
    for obj in me.made(24002) { obj.fade(0); }
    me.play("throw", 3);
    me.last(me.fixed(5));
    me.sound("WD_WEAPON");
    me.cool();
}

fn frame(me, n) {
    if this.reclaim == true || this.planted == true || n < 3 { return; }
    this.planted = true;
    me.scene("willdriver", 37, 7, 0);
    me.make(24002, 37, 7, 0, #{
        weapon: me.weapon,
        radius: me.fixed(3) / 2,
        move_speed: me.fixed(0),
        attack_speed: me.fixed(1),
        jump_power: me.fixed(2),
        cross_def: if me.weapon == 0 && me.level_of("willmasterycross") > 0 { me.info_of("willmasterycross", 0) } else { 0 },
        cross_res: if me.weapon == 0 && me.level_of("willmasterycross") > 0 { me.info_of("willmasterycross", 1) } else { 0 },
        rosary_def: if me.weapon == 1 && me.level_of("willmasteryrosary") > 0 { me.info_of("willmasteryrosary", 0) } else { 0 },
        rosary_res: if me.weapon == 1 && me.level_of("willmasteryrosary") > 0 { me.info_of("willmasteryrosary", 1) } else { 0 },
        totem_hr: if me.weapon == 2 && me.level_of("willmasterytotem") > 0 { me.info_of("willmasterytotem", 0) } else { 0 },
        totem_aspd: if me.weapon == 2 && me.level_of("willmasterytotem") > 0 { me.info_of("willmasterytotem", 1) } else { 0 },
        scythe_res: if me.weapon == 3 && me.level_of("willmasteryscythe") > 0 { me.info_of("willmasteryscythe", 1) } else { 0 },
        axe_res: if me.weapon == 4 && me.level_of("willmasterybattleaxe") > 0 { me.info_of("willmasterybattleaxe", 2) } else { 0 },
        axe_hr: if me.weapon == 4 && me.level_of("willmasterybattleaxe") > 0 { me.info_of("willmasterybattleaxe", 0) } else { 0 },
    });
    me.cool();
}

fn over(me) {
    if this.reclaim == true && me.stage == 0 { me.enter(1); } else { me.done(); }
}

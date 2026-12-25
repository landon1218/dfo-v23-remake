// Wave Wheel Slasher: lift an enemy with the sword, then strike it down into a wheel of waves.
fn start(me) {
    me.stop();
    let size = this.cut_size(me);
    switch me.stage {
        0 => {
            me.play("etc", 14);
            me.strike(16);
            me.effect("vaneslash/upper", 1, 0, 0, size);
            me.effect("vaneslash/dust", 2);
            me.sound("SM_YEOLPA_UP");
            me.sound("UPPER_SLASH_02");
        }
        1 => {
            me.play("etc", 14);
            me.set_frame(this.at);
            me.armor("super");
            this.blow(me, 17, me.info(0));
            for foe in this.foes { me.hit(foe); }
            me.sound("UPPER_SLASH_01");
        }
        _ => {
            me.play("etc", 15);
            me.armor("super");
            this.blow(me, 18, me.info(1));
            me.effect("vaneslash/smash", 1, 0, 0, size);
            me.sound("SM_YEOLPA_DOWN");
            me.weapon_sound(0);
            let x = me.tuned("vs hit x offset");
            for foe in this.foes {
                me.hold(foe, x, 1, 20);
                me.hit(foe);
            }
            me.make(20022, x, 1, me.tuned("vs hit z offset"), #{ percent: me.info(2), hits: me.fixed(1), ms: 1490 / me.rate });
        }
    }
}

fn hit(me, foe) {
    if me.stage != 0 { return; }
    this.foes = [];
    if me.hold(foe, 60, 1, 20) { this.foes.push(foe); }
    this.at = me.frame;
    me.enter(1);
}

fn tick(me) {
    if me.stage == 1 { for foe in this.foes { me.hold(foe, 60, 1, lerp(20, 110, me.age, 200)); } }
    if me.stage == 2 && me.after(1200) { for foe in this.foes { me.release(foe); } }
}

fn over(me) {
    if me.stage == 1 { return me.enter(2); }
    if me.stage == 2 { me.invincible(me.fixed(0)); }
    me.done();
}

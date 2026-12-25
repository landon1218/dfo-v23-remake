// Flash Mine: plants a proximity mine (22242) that detonates (22243) when an enemy steps near, stunning nearby foes.
// Columns: 0 percent, 1 stun diameter, 2 stun chance (0.1%), 3 stun lv, 4 stun ms. Fixed: 0 post delay, 1 life, 2 scale.
fn start(me) {
    me.play("etc", 34);
    this.voice(me, "GN_FLASHMINE", "FG_FLASHMINE");
    me.stop();
    me.make(22242, 40, 0, 0, #{
        percent: me.info(0),
        radius: me.info(1) / 2,
        stun: [me.info(2) / 10, me.info(3), me.info(4)],
        life: me.fixed(1),
        size: me.fixed(2),
        wait: me.fixed(3),
    });
    me.last(max(200, me.fixed(0)));
}

fn over(me) { me.done(); }

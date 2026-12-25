// Crossmore: a shot of both guns at close quarters (22253), the harder the nearer.
// Columns: 0 percent, 1 stun %. Fixed: 0 rest after it, divided by the reload speed, 1 up to how far more is added, 2 how
// much more at the nearest (%), 3 how many hits.
fn start(me) {
    me.play("etc", 35);
    me.stop();
    me.effect("crossshoot/" + this.own(me, "", "at") + "body", -1);
    me.effect("crossshoot/gun", 1);
    me.effect("crossshoot/gunbreak", 1);
    me.effect("crossshoot/shoot", 1);
    me.burst("character/gunner/effect/particle/crossshot.ptl", 60, 0, 90);
    me.sound("CROSS_SHOT");
    me.make(22253, 60, 0, 90, #{
        after: 60,
        part: me.info(0),
        stun: me.info(1) / 100.0,
        near: me.fixed(1),
        more: me.fixed(2),
    });
    me.last(60 + this.reload_ms(me, me.fixed(0)));
}

fn over(me) { me.done(); }

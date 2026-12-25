// Revenger (Counter Shoot): counters while reeling with stunning shots in both directions.
// Columns: 0 percent, 1 ready speed %, 2 stun chance (0.1%), 3 stun lv, 4 stun ms.
// Gunner etc motions 49 (ready), 50 (shoot); etc attack 7.
const USE = ["hurt"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 49);
        me.haste(max(1.0, me.info(1) / 100));
        me.invincible(400);
        me.stop();
        return;
    }
    me.play("etc", 50);
    me.effect("countershoot/hand", 1, 45, -80);
    me.effect("countershoot/shoot", 1, 60, -80);
    me.effect("countershoot/shoot", 1, -90, -80);
    me.sound("REVENGE_SHOT");
    me.strike(7);
    me.percent(me.info(0));
    me.status("stun", [me.info(2) / 10, me.info(3), me.info(4)]);
    me.shoot("level", #{ percent: me.info(0), sudden: 4 });
    me.turn_round();
    me.shoot("level", #{ percent: me.info(0), sudden: 4 });
    me.turn_round();
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}

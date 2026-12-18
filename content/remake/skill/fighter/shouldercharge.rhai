// Mountain Pusher: a shoulder that hits harder the closer the enemy is. Column: 0 percent. Fixed: 0 nearer than this,
// 1 up to so much more in percent, 2 and 3 slide.
fn start(me) {
    me.play("etc", 41);
    me.strike(11);
    me.percent(me.info(0));
    me.slide(me.fixed(2), me.fixed(3));
    me.effect("shouldercharge/up", 1);
    me.effect("shouldercharge/down", -1);
}

fn tick(me) {
    let near = me.foes(0, me.fixed(0), 30);
    if near.len > 0 {
        let gap = abs(near[0].x - me.x);
        me.percent(me.info(0) * (100 + lerp(me.fixed(1), 0, gap, me.fixed(0))) / 100);
    } else {
        me.percent(me.info(0));
    }
}

fn frame(me, n) { if n == 1 { me.sound("G_SHOULDER"); } }

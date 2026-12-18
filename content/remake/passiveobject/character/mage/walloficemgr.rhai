// What holds the Ice Walls together (23021; client 006664a0): puts up five walls at these angles on an ellipse 130 px
// wide, and slows those in the ring.
fn start(me) {
    let angles = [90, 10, 165, -60, -120];
    let looks = [5, 3, 3, 0, 0];
    for i in 0..5 {
        let a = angles[i] * PI() / 180;
        me.make(23022, 130 * a.cos(), -130 * 0.29 * a.sin(), 0, #{
            percent: this.percent, look: looks[i], left: i == 2 || i == 4,
        });
    }
    me.last(me.info(1));
}

fn tick(me) {
    if me.recall("lost") >= me.info(2) { return me.done(); }
    if !me.every(250) { return; }
    let inside = me.fixed(1) / 2;
    for foe in me.foes_round(me.fixed(2) / 2) {
        let far = hypot(foe.x - me.x, (foe.y - me.y) / 0.29);
        if far < inside || foe.z > me.fixed(3) { continue; }
        foe.boost("ice walls", 300, #{ move_speed: -me.info(3), attack_speed: -me.info(4) });
    }
}

fn over(me) { me.done(); }

fn leave(me) {
    me.sound("CHILLINGF_ICEWALL_OUT");
    for wall in me.made(23022) { wall.fade(0); }
}

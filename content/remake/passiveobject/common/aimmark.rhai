// Goes where its maker's direction keys say, `vx` and `vy` px a second, and no further than `reach` from its maker.
// The maker takes it away (client 004e1750, 004e7380).
fn start(me) { me.last(600000); }

fn tick(me) {
    let maker = me.master;
    if maker == () || !maker.alive { return me.done(); }
    let x = maker.way_x * this.vx;
    let y = maker.way_y * this.vy;
    if this.reach != () {
        let dx = me.x - maker.x;
        let dy = me.y - maker.y;
        if x * dx > 0 && abs(dx) >= this.reach { x = 0; }
        if y * dy > 0 && abs(dy) >= this.reach * 0.29 { y = 0; }
    }
    me.move_at(x * me.ahead, y, 0);
}

fn over(me) { me.done(); }

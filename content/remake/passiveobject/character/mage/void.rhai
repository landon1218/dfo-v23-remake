// The orb of The Void (23012): 50 px a second (its particle file). Pictures 3 to 6 go round until its time is up, then
// it closes within 300 ms more (client 005cf700).
fn start(me) {
    me.move_at(50, 0, 0);
    me.last(this.flight + 300);
    me.wear(0, 1);
}

fn tick(me) {
    if me.every(this.gap) { me.again(); }
    if me.time_left > 300 {
        if me.frame >= 7 {
            me.set_frame(3);
            me.drop(0);
            me.wear(0, 1);
        }
    } else if me.frame < 8 {
        me.set_frame(8);
        me.drop(0);
    }
}

fn over(me) { me.done(); }

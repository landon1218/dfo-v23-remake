// Floating Nen Flowers: a flower of Nen floats by her. When she is struck it bursts: for a while she reels less and is
// cleverer, casts and moves faster. Then a new one grows. Columns: 0 time to grow, 1 less reeling in 0.1%, 2 how long,
// 3 intelligence, 4 faster casting in 0.1%, 5 faster moving in 0.1%.
fn passive(me) {}

fn buff_tick(me) {
    if this.grows == () { this.grows = 0; }
    if this.grows > 0 {
        this.grows -= 1000 / 60;
        if this.grows <= 0 { for n in 1..=2 { me.effect("nenshield/bloom" + n, n * 2 - 3); } }
    } else {
        for n in 1..=2 { me.glow("nenshield/stay" + n, n * 2 - 3, 200); }
    }
}

fn buff_hurt(me, foe, amount) {
    if this.grows > 0 { return; }
    this.grows = me.info(0);
    me.effect("nenshield/bomb1", 1);
    me.effect("nenshield/bomb2", 2);
    me.boost("floating nen flowers", me.info(2), #{
        hit_recovery: me.info(1), intelligence: me.info(3),
        cast_speed: this.share(me.info(4) / 10), move_speed: this.share(me.info(5) / 10),
    });
}

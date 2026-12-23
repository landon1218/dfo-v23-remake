// A dendroid (501) with its needles (30039); see `dendroid`.
fn buff_tick(me) { this.dendroid(me, 30039, 2); }
fn buff_hit(me, foe) { if me.attack_number == 2 { this.catch_hold(me, foe, 390, -1, 3, 560); } }
fn buff_end(me) { this.let_go(me); }

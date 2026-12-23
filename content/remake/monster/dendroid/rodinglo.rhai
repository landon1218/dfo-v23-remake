// A dendroid (502) with its needles (30040); see `dendroid`.
fn buff_tick(me) { this.dendroid(me, 30040, 1); }
fn buff_hit(me, foe) { if me.attack_number == 1 { this.catch_hold(me, foe, 390, -1, 3, 560); } }
fn buff_end(me) { this.let_go(me); }

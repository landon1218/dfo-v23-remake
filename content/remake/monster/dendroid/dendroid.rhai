// A dendroid (500) with its needles (30038); see `dendroid`.
fn buff_tick(me) { this.dendroid(me, 30038, 1); }
fn buff_hit(me, foe) { if me.attack_number == 1 { this.catch_hold(me, foe, 390, -1, 3, 560); } }
fn buff_end(me) { this.let_go(me); }

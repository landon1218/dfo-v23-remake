// The Bantu fighter (1012) chokes with attack 1 and throws down with 2; see `bantu_holds`.
fn buff_tick(me) { this.begins(me); this.bantu_holds(me, 1, 2); }
fn buff_hit(me, foe) { this.bantu_hit(me, foe, 1, 2); }
fn buff_end(me) { this.let_go(me); }

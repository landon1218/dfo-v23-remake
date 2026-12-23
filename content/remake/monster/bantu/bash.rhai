// Toros Bashuturk (50088). His attack 1 chokes and 2 throws down; the blows of 2 and 3 are the wrong way round in his file,
// so that 2 hits as his hook does when it catches. See `bantu_holds`.
fn buff_tick(me) { this.begins(me); this.bantu_holds(me, 1, 2); }
fn buff_hit(me, foe) { this.bantu_hit(me, foe, 1, 2); }
fn buff_end(me) { this.let_go(me); }

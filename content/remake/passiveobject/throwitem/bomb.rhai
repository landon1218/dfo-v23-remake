// Flame Grenade and its like (50100 to 50104): each has its own explosion (50200 to 50204).
fn tick(me) { this.fuse(me); }
fn over(me) { this.turn_into(me, me.index + 100); me.done(); }

// What the skills of creatures share. `this` has what `Room::show_off` gives: `level`, `piercing` (percent), `values`
// (the pairs of `[skill level values]` at the creature's level) and `numbers` (its `[int data]`).

// Rush ahead and down at these speeds for so long.
fn dash(me, speed, down, ms) {
    me.move_at(speed, 0, down);
    me.last(ms);
}

// A blow that does not go through whom it hits is the last one.
fn pierce(me) { if !me.chance(this.piercing) { me.disarm(); } }

// True once, after so long or in the middle of its motion if that comes first.
fn now(me, ms) { me.after(min(ms, me.ms_until(me.frames) / 2)) }

// Its owner and the friends of its owner in the room.
fn party(me) { me.friends_round(5000).filter(|f| f.is_player) }

// Seconds and level of a status effect from two of the values, for `status` and `afflict`.
fn dose(chance, first) { [chance, this.values[first + 1], this.values[first] * 1000] }

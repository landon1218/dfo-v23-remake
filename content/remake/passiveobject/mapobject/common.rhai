// What traps and other things of the map have in common. Their files explain the numbers in `[int data]` themselves.
// The original's code said when and how often they do what they do, so that is a guess wherever no number tells it.

// Between what the file says for monsters' level 1 and for level 99.
fn scaled(me, first, last) {
    let share = min(1.0, (me.char_level - 1) / 98.0);
    me.number(first) + (me.number(last) - me.number(first)) * share
}

// Harder dungeons have faster traps (`etc/difficultpenalty.etc`).
fn soon(me, ms) { ms / me.trap_rate }

// Those who stand on it, players and monsters.
fn upon(me, wide, deep) { me.foes(wide, wide, deep).filter(|f| f.z <= 0.0) }

// It can be struck, but only its program knows what comes of it.
fn endure(me) { me.toughen(10000000); }

// Gravity as the Behemoth's: weaker for a while. `[int data]` from `n` on: the least and the greatest pull, and how long
// each lasts. The usual one is 1500.
fn lift(me, foe, n) {
    let pull = me.random(me.number(n), me.number(n + 1));
    let part = pull - me.number(n);
    let ms = lerp(me.number(n + 2), me.number(n + 3), part, me.number(n + 1) - me.number(n));
    foe.boost("weak gravity", ms, #{ lightness: 100 - pull / 15.0 });
}

// Mud: whoever is in it goes slowly. By how much is a guess. `[int data]` 7 to 9: a status, how strong, how likely.
fn bog(me, wide, deep, status) {
    if !me.every(200) { return; }
    for f in this.upon(me, wide, deep) {
        f.boost("bog", 300, #{ move_speed: "-40%" });
        if status != "" && !f.suffers(status) && me.chance(me.number(9)) { me.suffer(f, status, me.number(8)); }
    }
}

// Dragon's heads that look left (1040 to 1043) have the same pictures as those that look right.
fn turn(me) { me.face(me.index >= 1040 && me.index <= 1043); }

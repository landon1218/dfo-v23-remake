// White Tiger (24020): alone it helps friends near it. Two or more are stops of one ball of lightning (24021), which the
// eldest sends off; when that has gone round and some time has passed, the next one follows.
// Its maker gives life, hp, move_speed, jump_power, percent, aura_r, init_delay.
// Stages: 0 it appears, 1 alone, 2 becoming chained, 3 chained, 4 becoming alone, 5 it vanishes.
const LOOKS = [[-1, 0, 1, 2], [13, 14, 15, 16], [3, 4, 5, 6, 7], [17, 18, 19], [8, 9, 10, 11, 12], [20, 21, 22, 23]];

fn start(me) {
    this.undress(me);
    let look = global::LOOKS[me.stage];
    if me.stage == 0 {
        this.total = 0.0;
        me.toughen(this.hp);
        for n in 24..=26 { me.wear(n, -126 + n); }
    } else {
        me.play("etc", look[0]);
    }
    for i in 1..look.len {
        // The ring on the floor lies under it.
        this.dress(me, look[i], if i == 4 || (me.stage == 3 && i == 2) { -1 } else { i }, 0, 0);
    }
    if me.stage == 5 { for n in 24..=26 { me.drop(n); } }
}

fn tick(me) {
    if me.stage == 5 { return; }
    this.total += 1000.0 / 60;
    if this.total >= this.life {
        me.remember("leaves", 1);
        return me.enter(5);
    }
    let m = me.master;
    let pack = if m != () { this.pack(m) } else { [me] };
    if me.stage == 1 && pack.len >= 2 { return me.enter(2); }
    if me.stage == 3 && pack.len < 2 { return me.enter(4); }
    if me.stage == 1 {
        if !me.every(250) { return; }
        for friend in me.friends_round(this.aura_r) {
            friend.glow("passiveobject/character/priest/animation/baekhobuff", 1, 500);
            friend.boost("baekho", 400, #{ move_speed: this.move_speed, jump_power: this.jump_power, weapon_element: 4 });
        }
        return;
    }
    if me.stage != 3 || pack[0].id != me.id || this.total < this.init_delay { return; }
    if !m.made(24021).is_empty() { this.round_over = (); return; }
    let some = min(pack.len, 5);
    if this.round_over == () { this.round_over = this.total; }
    // The first one of all does not wait.
    if this.sent == true && this.total - this.round_over < m.fixed_of("baekho", 8 + some) { return; }
    this.sent = true;
    this.round_over = ();
    let more = if some > 2 { m.fixed_of("baekho", 4 + some) } else { 0 };
    me.make(24021, me.tuned("bh thunder x offset"), 0, me.tuned("bh thunder z offset"), #{
        by: m, percent: this.percent * (100 + more) / 100,
    });
}

fn over(me) {
    switch me.stage {
        0 | 4 => me.enter(1),
        2 => me.enter(3),
        5 => me.done(),
        _ => {}
    }
}

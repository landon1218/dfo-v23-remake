// The spirit hunter's arrow (30570). `[int data]`: how often it leaves a shadow behind, its speed, and how often its way
// is worked out anew. That it then turns to its nearest enemy is a guess.
fn tick(me) {
    if me.every(me.number(0)) { me.effect(0, -1); }
    if me.age < 100 || !me.every(me.number(2)) { return; }
    let best = ();
    let far = 400.0;
    for foe in me.foes_round(400) {
        let away = abs(foe.x - me.x) + abs(foe.y - me.y);
        if away < far && (foe.x - me.x) * me.ahead > 0 { best = foe; far = away; }
    }
    if best == () { return; }
    let time = max(0.2, (best.x - me.x) * me.ahead / 600.0);
    me.gravity(0);
    me.move_at(600, max(-me.number(1), min(me.number(1), (best.y - me.y) / time)), 0);
}

// The eye that an Evil Eye sends off (30302). It follows whom it is nearest to and can be struck down. Its speed, and that
// it is gone after eight seconds, is a guess.
fn start(me) { me.wear(0, 1); me.wear(1, -1); me.toughen(1); me.last(8000); }
fn tick(me) {
    let foes = me.foes_round(900);
    if foes.is_empty() { me.move_at(130, 0, 0); return; }
    let foe = foes[0];
    let away = [(foe.x - me.x) * me.ahead, foe.y - me.y];
    let far = max(1.0, sqrt(away[0] * away[0] + away[1] * away[1]));
    me.move_at(away[0] / far * 130, away[1] / far * 130, max(-60, min(60, foe.z + 50 - me.z)));
}
fn hit(me, foe) { me.done(); }
fn hurt(me, foe) { me.done(); }
fn over(me) { me.done(); }

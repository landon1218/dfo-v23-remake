// Furious Blache: a swamp that eats the ghosts around it and grows until he rises.

fn start(me) {
    me.stop();
    me.armor("super");
    if me.stage == 0 {
        me.play("etc", 87);
        let ms = me.casting_ms / me.cast_speed;
        me.within(ms);
        me.casting(ms);
        return;
    }
    me.play("etc", 88);
    me.effect("blache/smash", 1);
    // What the ghosts around are worth to him.
    let weight = 0.0;
    let eaten = [];
    for pair in [[20011, 9], [20012, 10], [20013, 11], [20040, 12]] {
        for ghost in me.made(pair[0]) {
            weight += me.fixed(pair[1]);
            eaten.push([ghost.x, ghost.y, 60]);
            ghost.done();
        }
    }
    if me.boosted("keiga") || me.boosted("ghost step") || me.lingers("kalla") { eaten.push([me.x, me.y, 100]); }
    if me.boosted("keiga") { weight += me.fixed(13); }
    if me.boosted("ghost step") { weight += me.fixed(14); }
    if me.lingers("kalla") { weight += me.fixed(15); }
    let part = max(0.0, min(1.0, (weight - me.fixed(7)) / (me.fixed(8) - me.fixed(7))));
    me.make(20053, me.tuned("blc x offset"), -1, 0, #{
        ms: me.fixed(5) / (lerp(100, me.fixed(6), part, 1) / 100), reach: me.fixed(4) / 2, slow: me.info(0), miss: me.info(1),
        first: me.info(3), last: lerp(me.info(4), me.info(5), part, 1), wit: me.info(2), wit_ms: me.fixed(1), most: me.fixed(3),
        eaten: eaten, shares: [1.0, 1.0, me.fixed(16) / 100, me.fixed(17) / 100],
    });
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }

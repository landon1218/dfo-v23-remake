// Blood Memory: everyone near who bleeds makes stronger and surer.
fn buff_tick(me) {
    if !me.every(300) { return; }
    let n = 0;
    for other in me.foes_round(me.fixed(0) / 2) + me.friends_round(me.fixed(0) / 2) {
        if other != me && other.suffers("bleeding") { n += 1; }
    }
    n = min(n, me.fixed(1));
    if n == 0 { return me.unboost("blood memory"); }
    me.boost("blood memory", 1000, #{ strength: me.info(1) * n, hit_rate: me.info(2) * n });
}

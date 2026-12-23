// Its explosion (51100).
fn start(me) {
    for n in 0..4 { me.effect(n, if n < 2 { -1 } else { 1 }); }
    me.burst("common/hiteffect/particle/firehitparticlelight.ptl", 0, 0, 20);
    me.shake(5, 300);
}

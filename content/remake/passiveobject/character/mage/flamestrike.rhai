// The fire of Fire Pillar (23023): a burning ring first, then the pillar (client 00659080).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 0);
        me.effect(1, 1);
        me.sound("FLAMES_FIRECIRCLE");
        return;
    }
    let path = "passiveobject/character/mage/animation/flamestrike/";
    me.play("etc", 2);
    me.effect(3, 10);
    me.effect(path + "dust-normal", -2);
    me.effect(path + "dust-dodge", -1);
    me.scene(path + "gbla-normal", 0, -1, 0);
    me.scene(path + "gbla-dodge", 0, -1, 0);
    for n in 1..=2 { me.burst("passiveobject/character/mage/particle/flamestrikeparticle-" + n + ".ptl", 0, 0, 0); }
    me.sound("FLAMES_EXPLOSION");
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }

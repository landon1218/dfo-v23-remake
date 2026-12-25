// Raging Light Dragon: a long dragon of Nen that she steers with the direction keys; head, body and tail strike again
// and again. Columns: 0-2 damage of the head, each part of the body and the tail, 3 how long it flies, 4 its size in
// percent. Fixed: 0 how far from her before it fades, 2-7 its speeds straight, aslant and turning (across, in depth),
// 8 how often it follows the keys, 9 its parts with the tail, 10 time between strikes. She holds her pose, unstoppable, as long as it flies; it ends
// if she is made to leave it.
fn start(me) {
    me.play("etc", 78);
    me.stop();
    me.effect("lightningdragon/start-back", -1);
    me.effect("lightningdragon/character", 1);
    me.effect("lightningdragon/start-front", 2);
    me.sound("NEN_DRAGONATK_START");
    me.sound("NEN_DRAGONATK_LOOP");
    this.made = false;
}

fn frame(me, n) {
    if this.made || n < 4 { return; }
    this.made = true;
    me.make(21041, 0, 0, 0, #{
        power: me.info(0), body: me.info(1), tail: me.info(2), life: me.info(3), size: me.info(4),
        every: me.fixed(10), turns: me.fixed(8), far: me.fixed(0), parts: me.fixed(9),
        speeds: [[me.fixed(2), me.fixed(3)], [me.fixed(4), me.fixed(5)], [me.fixed(6), me.fixed(7)]],
    });
    me.sound("FT_NEN_DRAGON");
    me.sound("NEN_DRAGONATK_SHOT");
}
fn tick(me) {
    me.stop();
    if this.made && me.age > 600 && me.made(21041).len == 0 { me.done(); }
}

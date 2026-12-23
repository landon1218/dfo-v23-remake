// The poisonous spider (421): a cloud of poison (`[int data]`: its level) and a web.
fn buff_tick(me) {
    this.begins(me);
    switch me.attack_number {
        0 => {
            if this.at(me, 0) { me.effect("monster/spider/spiderpoisonani/ef_gas", 1); }
            if this.at(me, 2) { me.make(48003, 40, 1, 0); }
        }
        1 => {
            if this.at(me, 0) { me.effect("monster/spider/spiderpoisonani/ef_spitout", 1); }
            if this.at(me, 2) { me.fling("monster/spider/particle/poisonweb.ptl", 30017, 60, 1, 25); }
        }
        _ => {}
    }
}

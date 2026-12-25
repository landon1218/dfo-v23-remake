// Neutral Chaser: the last blow of her chain of basic attacks makes one. It also keeps in mind whom she struck last, for
// Chaser Launcher, and how long ago.
fn buff_hit(me, foe) {
    me.remember("struck", foe.id);
    me.remember("struck ago", 0);
    if me.lingers("chaserautocreate") { return; }
    if me.doing("attack") && me.attack_number == 2 && this.blow != me.combo {
        this.gain_chaser(me, 0, foe);
        this.rest = 200;
    }
}

fn buff_tick(me) { me.remember("struck ago", me.recall("struck ago") + 1000.0 / 60); }

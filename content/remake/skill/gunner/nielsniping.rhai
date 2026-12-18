// Neil the Sniper: radios off-screen sniper support firing up to 5 high-caliber stunning shots (22246) at enemies.
// Columns: 0 power, 1 stun chance (0.1%), 2 stun lv, 3 stun ms. Fixed: 1 shots (5), 2 min interval (800), 3 max ms (10000).
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 34);
        me.stop();
        me.last(me.fixed(8));
        this.left = me.fixed(1).to_int();
        this.next = 0.0;
        return;
    }
    me.play("waiting");
    me.stop();
    me.last(min(me.fixed(3), 5500));
    me.make(22245, 180, 0, 50, #{ life: min(me.fixed(3), 5500) });
}

fn tick(me) {
    if me.stage != 1 { return; }
    if this.left > 0 && me.age >= this.next {
        this.left -= 1;
        this.next = me.age + max(450, me.fixed(2));
        let foes = me.foes_round(520);
        let dx = 180.0;
        let dy = 0.0;
        if foes.len > 0 {
            let f = foes[this.left % foes.len];
            dx = (f.x - me.x) * me.ahead;
            dy = f.y - me.y;
        }
        me.make(22246, dx, dy, 20, #{
            power: me.info(0),
            stun: [me.info(1) / 10, me.info(2), me.info(3)],
        });
        me.shake(8, 200);
        if this.left <= 0 {
            for s in me.made(22245) { s.fade(0); }
            me.done();
        }
    }
}

fn over(me) {
    if me.stage == 0 {
        me.enter(1);
    } else {
        for s in me.made(22245) { s.fade(0); }
        me.done();
    }
}

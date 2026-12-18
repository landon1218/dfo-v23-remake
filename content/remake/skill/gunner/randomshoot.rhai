// Wild Shot / Gun Dance: spins rapidly spraying bullets in all directions around the Ranger.
// Columns: 0 percent, 1 base shots (12), 2 max shots (20). Fixed: 0 base interval (250).
// Gunner etc motion 15 (RandomShoot.ani).
const USE = ["again"];

fn start(me) {
    me.play("etc", 15);
    me.stop();
    me.armor("super");
    this.fired = 0;
    this.limit = me.info(1);
    this.gap = max(80, me.fixed(0) * 0.5);
    this.next = 60.0;
    this.voice(me, "GN_RANDOMSHOT", "FG_RANDOMSHOT_01");
}

fn tick(me) {
    if me.pressed("skill") || me.pressed("attack") {
        this.limit = min(me.info(2), this.limit + 1);
        this.gap = max(65, this.gap - 10);
    }
    if me.age >= this.next {
        this.fired += 1;
        this.next += this.gap;
        if this.fired % 2 == 0 { me.turn_round(); }
        me.shoot("level", #{ percent: me.info(0), sudden: 6 });
        if this.fired >= this.limit { me.done(); }
    }
}

fn over(me) { me.set_frame(0); }

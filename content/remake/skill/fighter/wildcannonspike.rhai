// Wild Cannon Spike: from the air, dive and carry enemies down, drag them along the ground and blow them up with a stone
// struck out of the earth. Columns: 0 and 1 landing on the carried and the others, 2 and 3 dragging, 4 and 5 the stone,
// 6 and 7 when it breaks, 8 and 9 sizes. Fixed: 0 blows while dragging, 1 and 2 drag speed, 3-6 dive speeds, 7 lowest
// height to use it from.
const USE = ["air", "not standing"];

fn ready(me) { me.z >= me.fixed(7) }

fn start(me) {
    switch me.stage {
        0 => {
            me.play("etc", 70);
            me.strike(36);
            me.move_at(me.fixed(3), 0, me.fixed(5));
            me.gravity(0);
            me.wear("wildcannonspike/body_fire", 1);
            me.sound("FT_WILD_CANNON");
            this.carried = [];
        }
        1 => {
            me.stop();
            me.play("etc", 71);
            me.drop("wildcannonspike/body_fire");
            me.effect("wildcannonspike/boom", 1);
            me.effect("wildcannonspike/boom_glow", 2);
            me.shake(8, 200);
            for foe in this.carried { this.thump(me, foe, me.info(0)); }
            me.make(21034, 0, 0, 0, #{ power: me.info(1), size: me.info(8), spare: this.first() });
        }
        2 => {
            me.play("etc", 72);
            me.strike(37);
            me.power(me.info(3));
            me.slide(me.fixed(1), me.fixed(2));
            this.drags = 0;
        }
        _ => {
            me.stop();
            me.play("etc", 73);
            me.make(21038, 55, -1, 0, #{ power: me.info(5), last: me.info(7), size: me.info(9), spare: this.first() });
        }
    }
}

fn first() { if this.carried.len > 0 { this.carried[0] } else { () } }

fn thump(me, foe, power) {
    if !foe.alive { return; }
    me.strike(37);
    me.power(power);
    me.hit(foe);
    me.disarm();
}

fn hit(me, foe) {
    if me.stage == 0 && me.hold(foe, 50, 0, 0) {
        this.carried.push(foe);
        me.pose(foe, "damage", 0);
        me.invincible(60000);
    }
}

fn tick(me) {
    if me.stage == 0 {
        let s = me.age / 1000;
        me.move_at(me.fixed(3) + me.fixed(4) * s, 0, me.fixed(5) + me.fixed(6) * s);
        return;
    }
    for foe in this.carried { if foe.alive { me.hold(foe, 50, 0, 0); me.pose(foe, "damage", 0); } }
    if me.stage == 2 && me.frame < 6 && me.every(me.ms_until(6) / me.fixed(0)) && this.drags < me.fixed(0) {
        this.drags += 1;
        for foe in this.carried { this.thump(me, foe, me.info(2)); }
        me.strike(37);
        me.power(me.info(3));
        me.again();
    }
}

fn frame(me, n) {
    if me.stage != 3 { return; }
    if n == 3 { for foe in this.carried { this.thump(me, foe, me.info(4)); } }
    if n == 14 {
        for foe in this.carried {
            this.thump(me, foe, me.info(6));
            me.throw_off(foe, 300, 300);
        }
        this.carried = [];
    }
}

fn land(me) { if me.stage == 0 { me.enter(1); } }

fn over(me) {
    switch me.stage {
        0 => {}
        1 => me.enter(2),
        2 => me.enter(3),
        _ => me.done(),
    }
}

fn leave(me) {
    me.drop("wildcannonspike/body_fire");
    me.invincible(if this.carried.len > 0 { 500 } else { 0 });
}

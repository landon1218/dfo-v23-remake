// Ashe Fork: down out of the air, sword first. The deeper the fall, the harder the blow; from high enough
// the ground splashes. Masters of the great sword strike twice more on the way.
const USE = ["air", "not standing"];

fn start(me) {
    me.play("jump attack");
    me.set_frame(me.frames - 1);
    me.pause();
    me.strike(10);
    me.percent(me.info(0));
    this.from = me.z;
    me.sound("SKYRADE_SWING");
    me.move_at(0, 0, 0);
    me.gravity(0);
}

fn tick(me) {
    if me.after(200) {
        me.gravity(1600);
        me.move_at(470, 0, -500);
        me.wear("jumpattackhold", 1);
        this.more = if this.master_of(me, 3, "heavyswordmastery", 1) { me.fixed_of("heavyswordmastery", 4) } else { 0 };
        this.next = me.age;
    }
    if this.more != () && this.more > 0 && me.age >= this.next {
        this.more -= 1;
        this.next += me.fixed_of("heavyswordmastery", 3);
        me.again();
        me.percent(me.info_of("heavyswordmastery", 7));
    }
}

fn hit(me, foe) {
    if this.more != () && this.master_of(me, 3, "heavyswordmastery", 1) { return; }
    let fall = this.from - foe.z - foe.height;
    if fall > me.fixed(0) {
        let more = min(me.fixed(2), (fall - me.fixed(0)) / 100 * me.fixed(1));
        me.percent(me.info(0) * (1 + more / 100));
    }
}

fn land(me) {
    me.stop();
    if this.from >= me.fixed(3) {
        me.make(20016, 60, 0, 1, #{ power: me.info(1), size: me.info(2) });
        me.shake(4, 200);
    }
    me.resume();
    me.last(me.age + 200);
}

fn over(me) { if !me.in_air { me.done(); } }
fn leave(me) { me.drop("jumpattackhold"); }

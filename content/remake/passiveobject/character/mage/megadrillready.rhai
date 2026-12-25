// The Mega Drill coming down (23052). It unfolds in the air and falls when it is whole; that moment is a guess.
const ANI = "passiveobject/character/mage/animation/megadrill/";

fn start(me) {
    me.play("etc", 0);
    if this.roll > 0 {
        let kind = if this.roll == 2 { "great" } else { "success" };
        me.effect(global::ANI + "appeardrill" + kind, 1);
        me.effect(global::ANI + "appearglow" + kind, 1);
    }
    me.sound("MEGA_DRILL_STARTING");
    me.gravity(0);
}

fn tick(me) { if me.age > 480 && this.falls != true { this.falls = true; me.move_at(this.fly[0], 0, this.fly[1]); } }

fn land(me) {
    if this.landed == true { return; }
    this.landed = true;
    me.stop();
    me.make(23053, 0, 0, 0, #{ power: this.crash });
    if this.roll > 0 { return; }
    me.make(23051, 0, 0, 0, #{ power: this.blast });
    me.shake(9, 300);
    me.done();
}

fn over(me) { me.done(); }

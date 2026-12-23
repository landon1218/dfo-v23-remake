// Hilgave with the flag (7): a bolt of fire as Hilgave's own (his table: at frame 2 from 20, 0, 60), or three at once.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 0 && this.at(me, 2) {
        this.bolt(me, "center");
    } else if n == 1 && this.at(me, 3) {
        for way in ["center", "left", "right"] { this.bolt(me, way); }
    }
}

fn bolt(me, way) { me.fling("passiveobject/common/particle/firemissilegero" + way + ".ptl", 30049, 20, 0, 60); }

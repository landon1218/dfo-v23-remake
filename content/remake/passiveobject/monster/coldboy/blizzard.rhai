// Ice that Cold Boy lets fall (30510). `[int data]`: how hard the large, middling and small pieces hit; those at 0 only
// look like it. It has no motion of its own, so how near it has to be to hit follows from the boxes of its pictures.
fn start(me) {
    let size = this.size ?? 0;
    let name = "passiveobject/monster/coldboy/ani/blizzard_" + ["big", "middle", "small"][size];
    me.wear(name, 1);
    me.wear(name + "_effect", 1);
    me.gravity(0);
    me.move_at(0, 0, -(this.speed ?? 800));
    me.strike_as("stand", 0);
    me.power(me.number(size));
    me.last(3000);
}
fn tick(me) {
    let size = this.size ?? 0;
    if me.number(size) > 0 && me.z < 90 {
        for foe in me.foes(50, 45, 25) { if foe.z < me.z + 80 { me.hit_once(foe); } }
    }
    if !this.is_down(me) { return; }
    me.burst("passiveobject/monster/coldboy/particle/blizzard_part_small.ptl", 0, 0, 5);
    if size == 0 { me.shake(3, 150); }
    me.done();
}
fn over(me) { me.done(); }

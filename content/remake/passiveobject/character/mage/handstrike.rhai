// Whoever Palm Blast sends flying (23029): it goes along with them and strikes whoever they run into. After a fully
// charged one they bounce off a wall, which hurts, and hit the floor. `this`: foe, percent, wall (percent, or 0).
fn start(me) { me.last(2500); }

fn tick(me) {
    let foe = this.foe;
    if foe == () || foe.hp <= 0 { return me.done(); }
    me.shift_to(foe.x, foe.y);
    me.set_height(foe.z + 30);
    if me.age < 50 { return; }
    if !foe.flung || foe.bounced {
        if this.wall_hit == true {
            me.strike(1);
            me.percent(this.wall);
            me.hit(foe);
        }
        return me.done();
    }
    if this.wall > 0 && foe.blocked && this.wall_hit != true {
        this.wall_hit = true;
        me.strike(0);
        me.percent(this.wall);
        me.hit(foe);
        foe.scene("character/mage/effect/animation/handhit1", 0, 0, 40);
        me.shake(5, 200);
        me.throw_off(foe, -this.bounce, this.lift);
        return;
    }
    if this.wall_hit == true { return; }
    for other in me.foes_round(55) {
        if other.id != foe.id && (other.z - foe.z).abs() < 80 { me.hit_once(other); }
    }
}

fn over(me) { me.done(); }

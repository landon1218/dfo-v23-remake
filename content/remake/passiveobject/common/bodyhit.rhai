// Goes along with someone thrown, whose body hurts all that it meets; walls and the ground hurt it as well.
fn start(me) {
    me.equip(this);
    me.size(100);
    this.met = [];
}

fn tick(me) {
    let foe = this.foe;
    if !foe.alive || foe.held || !foe.lies || me.age > 5000 { return me.done(); }
    me.shift_to(foe.x, foe.y);
    me.set_height(foe.z);
    if foe.flung && foe.blocked && this.wall != () && this.wall > 0 {
        me.strike(0);
        me.power(this.wall);
        this.wall = 0;
        me.hit(foe);
        me.throw_off(foe, -this.back, this.up);
        me.strike("passiveobject/common/attackinfo/bodyhit.atk");
        me.equip(this);
        return;
    }
    if foe.bounced || !foe.flung {
        if this.floor != () && this.floor > 0 {
            me.strike(1);
            me.power(this.floor);
            me.hit(foe);
            if this.splash > 0 { me.make(21003, 0, 0, 0, #{ power: this.splash, spare: foe, size: this.size }); }
        }
        return me.done();
    }
    if this.power == () || this.power <= 0 { return; }
    for other in me.foes(40, 40, 50) {
        if other != foe && foe.touches(other) { me.hit_once(other); }
    }
}

// It goes with the body, not with its picture.
fn over(me) {}

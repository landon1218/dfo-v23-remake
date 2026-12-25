// A blow of the Monk's shadow (24007): it strikes whom he struck, if that one is still near. Its maker gives power, near
// and prey.
fn start(me) {
    me.strike(0);
    me.power(this.power);
    let foe = this.prey;
    if foe.alive && abs(foe.x - me.x) <= this.near && abs(foe.y - me.y) <= this.near { me.hit_once(foe); }
    me.done();
}

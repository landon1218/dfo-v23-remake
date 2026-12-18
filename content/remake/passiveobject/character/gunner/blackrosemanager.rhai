// Black Rose squad controller (22229): follows the Spitfire and fires shotgun (22234), rifle (22235), and grenade (22236) barrages.
fn start(me) {
    me.last(this.life);
}

fn tick(me) {
    if me.master != () {
        me.shift_to(me.master.x - me.master.ahead * 65, me.master.y);
        me.face(me.master.left);
    }
    if me.every(450) {
        me.make(22235, 30, -15, 65, #{ power: this.rifle1 });
        me.make(22235, 30, 15, 60, #{ power: this.rifle2 });
    }
    if me.every(1000) {
        me.make(22234, 35, 0, 62, #{ power: this.shotgun, stun: this.stun });
    }
    if me.every(1400) {
        me.make(22236, 35, 0, 72, #{ power: this.grenade });
    }
}

fn over(me) { me.done(); }

// Hand Grenade: it explodes where it lands or whom it hits. How it flies is our guess.
fn start(me) { me.move_at(300, 0, 250); me.gravity(900); }

fn land(me) { this.explode(me); }
fn hit(me, foe) { this.explode(me); }

fn explode(me) {
    if this.over == true { return; }
    this.over = true;
    me.make(60007, 0, 0, 1 - me.z);
    me.disarm();
    me.stop();
    me.size(0);
    me.fade(100);
}

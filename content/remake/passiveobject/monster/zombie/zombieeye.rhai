// An eye that the undead throw (30004). It bursts at whom it hits (30005), or after a while.
fn start(me) { me.wear(0, 1); if this.blow != () { me.strike(this.blow); } }
fn hit(me, foe) { me.done(); }
fn leave(me) { me.make(30005, 0, 0, -me.z); }

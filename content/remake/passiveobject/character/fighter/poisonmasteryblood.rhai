// A drop of Deadly Blood's poisoned blood on the ground.
fn start(me) { me.status("poison", this.poison); }
fn tick(me) { if me.every(1000) { me.again(); } }
fn over(me) {}

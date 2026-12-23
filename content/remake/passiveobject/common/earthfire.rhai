// Fire on the ground (40003).
fn start(me) { this.burn(me); }
fn tick(me) { this.go_on_burning(me); }
fn over(me) { me.done(); }

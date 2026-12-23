// The Goblin Assassin throws these up into the air (30080), and they come down again elsewhere (30081).
fn start(me) { me.gravity(0); me.move_at(this.x ?? 0, 0, 900); me.last(450); }
fn over(me) { me.done(); }

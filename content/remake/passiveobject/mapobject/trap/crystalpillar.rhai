// A crystal ball on a pillar (1035) shines until it is broken.
fn start(me) { me.wear(1, 1); }
fn tick(me) { if me.worn > 0 && this.out != true { this.out = true; me.drop(1); } }
fn over(me) { }

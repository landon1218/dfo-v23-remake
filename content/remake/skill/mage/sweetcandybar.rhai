// Lollipop: for a while, and for so many brews and machines, they succeed more often. It floats beside her as long.
// Columns: 0 how long, 1 how many, 2 how much more likely in 0.1%. Fixed: 0 rest after.
fn start(me) {
    if !this.cast(me, 3, 4, 0, 0, me.fixed(0)) { return me.sound("WZ_SWEET_CANDYBAR"); }
    me.sound("SWEETCANDYBAR_CREATE");
    me.remember("lollipop_left", me.info(1));
    me.linger(me.info(0));
}

fn buff_start(me) {
    me.effect("sweetcandybar/start", 1, -40, -70);
    for name in ["candy-normal", "candy-dodge", "powder"] { me.wear("sweetcandybar/" + name, 1, -40, -70); }
    this.left = me.recall("lollipop_left");
}

fn buff_tick(me) {
    let left = me.recall("lollipop_left");
    if left < this.left { me.effect("sweetcandybar/powder", 1, 0, -20); }
    this.left = left;
    if left <= 0 { me.stop_lingering(); }
}

fn buff_end(me) {
    me.remember("lollipop_left", 0);
    for name in ["candy-normal", "candy-dodge", "powder"] { me.drop("sweetcandybar/" + name); }
    me.effect("sweetcandybar/end", 1, -40, -70);
    me.sound("SWEETCANDYBAR_DISAPPEARANCE");
}

fn over(me) { this.after_cast(me); }

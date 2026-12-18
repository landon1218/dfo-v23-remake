// Ice Walls: five walls of ice round where she stands, which strike as they come up. Until they break or melt, those
// between them and further out are slow. Columns: 0 percent, 1 how long they stand, 2 what they withstand, 3-4 slower
// moves and attacks in 0.1%. Fixed: 0 rest after, 1-2 diameters of the slow ring inside and outside, 3 how high it
// reaches, 4 percent damage they take from fire. Source: state 0xa of the Mage's skill code, skill 0x38.
fn start(me) {
    if !this.cast(me, 2, 1, 0, 0, me.fixed(0)) { return; }
    this.eb_mark(me, 1);
    me.sound("WZ_CHILLINGF");
    for old in me.made(23021) { old.fade(0); }
    me.make(23021, 0, 0, 0, #{ percent: this.mastered(me, "wallofice", 1, me.info(0)) });
}

fn tick(me) { this.gather(me); }

fn over(me) { this.after_cast(me); }

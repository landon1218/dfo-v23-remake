// Chaser Press: gathers all active Chasers and slams them into the ground for a giant explosion (23030).
// Columns: 0 damage % of combined chasers. Fixed: 0 base size (50%), 1 size added per chaser (6%).
fn start(me) {
    me.play("etc", 8);
    me.stop();
    let total = 0.0;
    let count = 0;
    for id in [23002, 23003, 23004, 23005, 23006, 23037] {
        for orb in me.made(id) {
            total += max(250.0, orb.recall("power"));
            orb.fade(0);
            count += 1;
        }
    }
    if count == 0 {
        total = max(250.0, me.info_of("chaserdefault", 1));
        count = 1;
    }
    this.blast_power = total * me.info(0) / 100.0;
    this.blast_size = me.fixed(0) + count * me.fixed(1);
    this.slammed = false;
}

fn frame(me, n) {
    if this.slammed || n < 3 { return; }
    this.slammed = true;
    me.shake(9, 300);
    me.make(23030, 80, 0, 10, #{ power: this.blast_power, size: this.blast_size });
}

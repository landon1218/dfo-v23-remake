// Chaser Generator: generates a Chaser immediately and periodically over its duration, plus on hits.
// Columns: 0 duration ms, 1 big chaser chance (0.1%), 2-4 hit chances, 5 auto generation interval ms.
fn start(me) {
    if !this.cast(me, 2, 4, 0, 0, 250) {
        return;
    }
    this.gen_one(me);
    me.linger(me.info(0));
}

fn gen_one(me) {
    let kinds = [0, 1, 2, 3, 4];
    let names = ["chaserdefault", "chaserfire", "chaserwater", "chaserdark", "chaserlight"];
    let known = [];
    for k in kinds {
        if me.level_of(names[k]) > 0 { known.push(k); }
    }
    if known.len > 0 {
        this.spawn_chaser(me, known[me.pick(known.len)]);
    }
}

fn buff_tick(me) {
    if me.every(max(500, me.info(5))) { this.gen_one(me); }
}

fn buff_hit(me, foe) {
    if me.chance(me.info(2) / 10) { this.gen_one(me); }
}

fn over(me) { this.after_cast(me); }

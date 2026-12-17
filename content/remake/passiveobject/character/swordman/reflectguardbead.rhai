// Ghost Orb's orb: strikes again and again, and bursts once it has struck often enough.
fn start(me) {
    this.struck = 0;
    this.ends = false;
    me.move_at(180, 0, 0);
}

fn hit(me, foe) {
    this.struck += 1;
    me.scene("reflectguardbead/damage", 0, 0, 0);
    if this.struck >= this.most {
        me.make(20048, 0, 0, 0, #{ percent: this.blast, size: this.blast_size });
        me.done();
    }
}

fn tick(me) {
    if me.every(this.every) { me.again(); }
    if !this.ends && me.age >= this.life - 300 {
        this.ends = true;
        me.play("etc", 0);
    }
}

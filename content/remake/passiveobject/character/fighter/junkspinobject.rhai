// A piece of junk from Junk Spin, flung in an arc; it breaks where it lands.
fn start(me) {
    if this.kind > 0 { me.play("etc", (this.kind - 1).to_int()); }
    me.equip(this);
    me.status("poison", this.poison);
    me.move_at(this.flight[0], this.flight[1], this.flight[2]);
    me.gravity(1200);
}

fn land(me) { me.done(); }
fn over(me) {}

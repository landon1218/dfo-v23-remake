// The gust: flies ahead, or aside if a key is held.
fn start(me) {
    let way = this.way * 0.01745;
    me.move_at(500 * way.cos(), 500 * way.sin(), 0);
    me.wear(0, -1);
    me.wear(1, -2);
}

fn hit(me, foe) { foe.scene("passiveobject/character/swordman/animation/illusionslashwavehit", 0, 1, 50); }
fn tick(me) { if me.every(this.life / this.hits) { me.again(); } }
fn over(me) {}

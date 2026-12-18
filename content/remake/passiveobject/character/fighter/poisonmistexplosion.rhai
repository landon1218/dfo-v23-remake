// The burst of Poison Mist: it strikes again and again, up to so many times on each enemy.
fn start(me) { this.times = 0; }
fn tick(me) {
    if this.times + 1 < this.hits && me.every(me.ms_until(99) / this.hits) { this.times += 1; me.again(); }
}

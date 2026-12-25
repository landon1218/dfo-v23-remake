// A shot of a Sparrow (22256). It flies as `[etc motion]` 0, and its box is that of the motion it has where it gets to.
fn start(me) {
    me.play("etc", 0);
    me.move_at(this.way[0], this.way[1], this.way[2]);
    me.last(this.time);
}

fn over(me) {
    if this.there == true { return me.done(); }
    this.there = true;
    me.move_at(0, 0, 0);
    me.play("waiting");
    me.last(me.age + 80);
}

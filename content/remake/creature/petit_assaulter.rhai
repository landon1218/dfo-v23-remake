// Monster Transformation: `[int data]` has the monsters it can become, and for how long. It is as strong as the
// creature is grown.
fn start(me) {
    let kinds = this.numbers.len - 1;
    this.kind = this.numbers[me.pick(kinds)];
    let owner = me.master;
    owner.summon(this.kind, this.level, (me.x - owner.x) * owner.ahead, me.y - owner.y, this.numbers[kinds]);
    me.last(this.numbers[kinds]);
    me.size(0);
}

fn tick(me) { if me.age > 500 && me.every(500) && me.master.made(this.kind).len == 0 { me.done(); } }

fn over(me) { me.done(); }

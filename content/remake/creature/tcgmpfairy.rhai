// The card game's fairy: `[int data]` has for how long, and by how much its owner is stronger.
fn start(me) {
    me.master.boost("card fairy", this.numbers[0], #{ intelligence: this.numbers[1] });
    me.effect(0, 1);
}

// The Tau Assaulter (13). Attack 1 is a tackle: it gets ready for as long as the first of its `[int data]` says and runs.
// What the other two numbers are is unknown; how fast and how far it runs is a guess.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number == 1 && this.charge(me, #{ wait: me.number(0), run: 1, from: 350, to: 550, ms: 900 }) { me.done(); }
}

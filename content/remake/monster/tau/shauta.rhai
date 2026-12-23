// Shauta (15). Attack 1 is a tackle as the Tau Assaulter's, 2 and 3 strike the ground so that it shakes (30053, 30054).
// `[int data]`: how long it gets ready; what the second number is is unknown. How fast and how far it runs is a guess.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 1 && this.charge(me, #{ wait: me.number(0), run: 1, from: 400, to: 650, ms: 900 }) { me.done(); }
    if n >= 2 && this.at(me, 4) {
        me.make(if n == 2 { 30053 } else { 30054 }, 60, 1, 0);
        me.shake(if n == 2 { 5 } else { 8 }, 400);
    }
}

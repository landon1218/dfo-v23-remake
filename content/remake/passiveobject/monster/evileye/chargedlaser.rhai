// The large beam of the Evil Eye (30301), made of pieces a hundred wide. It strikes again after so many ms (`[int data]`).
fn start(me) {
    me.effect(0, -1);
    for n in 0..9 { for end in ["xor", ""] { me.effect("passiveobject/monster/evileye/ani/chargedlasertile" + end, 0, n * 100, 0); } }
    me.shake(3, 600);
}
fn tick(me) { if me.every(me.number(0)) { me.again(); } }

// The beam of a small eye (30304), straight up, made of pieces eighty high. It strikes again after so many ms (`[int data]`).
fn start(me) {
    me.effect(0, -1);
    for n in 0..12 { for end in ["xor", ""] { me.effect("passiveobject/monster/evileye/ani/smallchargedlasertile" + end, 0, 0, n * -80); } }
}
fn tick(me) { if me.every(me.number(0)) { me.again(); } }

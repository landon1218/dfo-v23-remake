// The Laser Cannon's beam (30036), made of pieces a hundred wide. It strikes again after so many ms (`[int data]`).
fn start(me) { for n in 0..9 { me.effect("passiveobject/monster/vehicle/ani/chargedlasertile", 0, n * 100, 0); } me.shake(3, 600); }
fn tick(me) { if me.every(me.number(0)) { me.again(); } }

// The barriers of Vilmark (832, 833) burn and burst. `[int data]` from 7 on: how long they burn. 832: how long it stands, and
// the level of the explosion. 833: which monster must be gone, the level, and how long before it first looks.
const USE = "own pictures";
fn start(me) { if me.stage == 1 { me.play("etc", 0); } }

fn tick(me) {
    if me.stage == 1 {
        if me.age < me.number(7) { return; }
        me.make(40005, 0, 0, 0, #{ level: me.number(9) });
        me.done();
        return;
    }
    let falls = if me.index == 832 { me.age >= me.number(8) } else { me.age >= me.number(10) && me.present(me.number(8)) == 0 };
    if falls { me.enter(1); }
}

fn over(me) { }

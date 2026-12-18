// Chaser Launcher: fires the oldest orbiting Chaser at an enemy in front of her and triggers its Chaser buff.
const USE = ["attack", "skill"];

fn ready(me) {
    for id in [23002, 23003, 23004, 23005, 23006, 23037] {
        if me.made(id).len > 0 { return true; }
    }
    false
}

fn start(me) {
    for id in [23037, 23002, 23003, 23004, 23005, 23006] {
        let list = me.made(id);
        if list.len > 0 {
            let orb = list[0];
            orb.remember("launch", 1);
            break;
        }
    }
    me.done();
}

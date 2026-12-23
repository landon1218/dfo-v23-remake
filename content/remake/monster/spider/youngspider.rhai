// Mini Marpisa (430), the brood on the tower's tenth floor. Attack 0 is a leap at somebody; the box that bites is in the
// pictures of standing (`[etc motion]` 0), the blow is the attack's. How far it leaps and how long it bites is a guess, and
// what the two numbers of `[int data]` are is unknown.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number != 0 { return; }
    if this.part == 0 {
        if this.at(me, 0) { this.leap(me, 60, 0.25); }
        // Its one picture would be over before it is down.
        if !this.lands(me) { me.set_frame(0); return; }
        this.part = 1;
        this.time = 0.0;
        me.play("etc", 0);
        me.strike_as("attack", 0);
    } else if this.time > 300 {
        me.done();
    }
}

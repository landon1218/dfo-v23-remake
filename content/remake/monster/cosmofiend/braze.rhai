// Blaze (1050), whom the gates in the Sky Tower hold. His attacks were code: only their motions, their blows, what they
// make and the numbers in his `[int data]` are the original's. When each part of a motion takes effect is a guess.
fn home() { "monster/cosmofiend/animation_braze/" }

fn buff_start(me) {
    this.now = -1;
    this.vengeance = 0.0;
    me.speak(0);
}

fn buff_tick(me) {
    let home = home();
    if this.vengeance > 0 {
        this.vengeance -= 1000.0 / 60;
        if this.vengeance <= 0 { me.no_outline(); }
    }
    // No more of the great stars while three of them still stand there.
    if me.every(500) && me.made(30503).len >= 3 { me.rest(2, 1000); }
    let n = me.attack_number;
    if n != this.now {
        this.now = n;
        this.done = 0;
        if n == 2 {
            me.speak(3);
            me.effect(home + "ef_shootingstar_hand", 1);
        } else if n == 3 {
            me.speak(2);
            me.effect(home + "ef_fireballcasting", 1);
        } else if n == 4 {
            me.speak(4);
            me.effect(home + "ef_shoutfire_hand", 1);
        }
    }
    let f = me.frame;
    if n == 1 {
        this.dash(me, f);
    } else if n == 2 && f == 2 && this.done == 0 {
        this.done = 1;
        let foe = me.target;
        let x = if foe == () { 150 } else { (foe.x - me.x) * me.ahead };
        let y = if foe == () { 0 } else { foe.y - me.y };
        me.make(30500, x - 250, y, 500);
    } else if n == 3 && f >= 2 && f % 2 == 0 && this.done < f {
        this.done = f;
        me.make(30502, 50, 1, 45);
    } else if n == 4 && f == 5 && this.done == 0 {
        this.done = 1;
        me.effect(home + "ef_shoutfire_down", -1);
        me.effect(home + "ef_shoutfire_up", 1);
        me.shake(5, 300);
        // Whoever strikes him now suffers as much.
        this.vengeance = 15000.0;
        me.outline([255, 70, 0]);
    }
}

fn dash(me, f) {
    if f >= 2 && f <= 6 || f >= 8 { me.slide(700, 0); } else { me.slide(0, 0); }
    if f == 8 && this.done == 0 {
        this.done = 1;
        me.again();
    }
}

fn buff_hurt(me, foe, amount) {
    if this.vengeance > 0 && foe != me && amount > 0 { me.wound(foe, amount); }
}

fn buff_end(me) { me.speak(1); }

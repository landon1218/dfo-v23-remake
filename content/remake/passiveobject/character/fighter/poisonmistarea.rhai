// The cloud of Poison Mist: it poisons the enemies in it and hides the friends in it, until it bursts or fades.
fn start(me) { me.last(this.time); }

fn tick(me) {
    if me.recall("burst") > 0 { return me.done(); }
    let wide = this.wide;
    if me.every(1000) {
        for foe in me.foes(wide / 2, wide / 2, wide / 5) {
            if foe.z <= this.high { me.afflict(foe, "poison", this.poison); }
        }
    }
    for friend in me.friends(wide / 2, wide / 2, wide / 5) {
        if friend.z <= this.high { friend.hide(100); }
    }
}

fn over(me) { me.done(); }

// The cloud of Poison Mist: it poisons the enemies in it and hides the friends in it, until it bursts or fades.
fn start(me) { me.last(this.time); }

fn tick(me) {
    if me.recall("burst") > 0 { return me.done(); }
    let wide = this.wide;
    // Big clouds rise here and there, small ones between them.
    if me.every(130) { this.puff(me, "smallsmoke", 1, me.random(0, this.high / 2)); }
    if me.every(260) { this.puff(me, "bigsmokebottom", 1, 0); }
    if me.age < this.time - 2500 && (me.age < 30 || me.every(700)) { this.puff(me, "bigsmokeair" + (1 + me.pick(2)), 2, me.random(10, 50)); }
    if me.every(1000) {
        for foe in me.foes(wide / 2, wide / 2, wide / 5) {
            if foe.z <= this.high { me.afflict(foe, "poison", this.poison); }
        }
    }
    for friend in me.friends(wide / 2, wide / 2, wide / 5) {
        if friend.z <= this.high { friend.hide(100); }
    }
}

fn puff(me, name, layer, up) {
    me.scene("poisonmist/" + name, me.random(-this.wide * 0.4, this.wide * 0.4), layer + me.random(-this.wide * 0.12, this.wide * 0.12), up);
}

fn over(me) { me.done(); }

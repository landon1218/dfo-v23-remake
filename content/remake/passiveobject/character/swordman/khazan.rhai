fn start(me) { this.ghost_start(me); }
fn over(me) { this.ghost_over(me); }

fn tick(me) {
    if me.stage > 1 || !me.every(250) { return; }
    for friend in me.friends_round(this.reach) { friend.boost("kazan", 500, #{ strength: this.strength, intelligence: this.wit }); }
}

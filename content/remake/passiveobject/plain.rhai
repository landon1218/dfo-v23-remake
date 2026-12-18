// Objects that skills make and that only play and strike. Their maker can give:
//   motion   a numbered motion instead of the first one, and attack: a numbered attack
//   layers   numbered motions over or under it: [[number, layer], ...]
//   every    strike again each so many ms, or hits: so many times while it plays
//   pieces   what flies about as it appears: four particle files that differ only in their number at the end
//   sound    heard as it appears, and shake: [power, ms]
fn start(me) {
    if this.motion != () { me.play("etc", this.motion); }
    if this.attack != () {
        me.strike(this.attack);
        me.equip(this);
    }
    for layer in this.layers ?? [] { me.effect(layer[0], layer[1]); }
    if this.hits != () && this.hits > 1 { this.every = me.ms_until(me.frames) / this.hits; }
    if this.pieces != () { for n in 1..=4 { me.burst(this.pieces + n + ".ptl", 0, 0, 0); } }
    if this.sound != () { me.sound(this.sound); }
    if this.shake != () { me.shake(this.shake[0], this.shake[1]); }
}

fn tick(me) {
    if this.every != () && me.every(this.every) { me.again(); }
}

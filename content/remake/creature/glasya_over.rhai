// Heaven's Rain: lasers in eight directions, each with an explosion where it ends. How far away that is is our guess.
fn start(me) { me.disarm(); me.effect(2, -1); me.effect(3, 1); }

fn tick(me) {
    if this.now(me, 800) {
        me.effect(4, 1);
        let dose = this.dose(this.numbers[1], 0);
        for way in [[1, 0], [0.7, 0.7], [0, 1], [-0.7, 0.7], [-1, 0], [-0.7, -0.7], [0, -1], [0.7, -0.7]] {
            me.make(60011, way[0] * 150, way[1] * 75, 1 - me.z, #{ dose: dose });
        }
    }
}

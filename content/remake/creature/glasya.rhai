// Saint Laser: balls of light in four directions, `[int data]` 0 above the ground.
fn start(me) { me.effect(0, 1); }

fn tick(me) {
    if this.now(me, 400) {
        let dose = this.dose(this.numbers[1], 0);
        for way in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            me.make(60010, 0, 0, this.numbers[0] - me.z, #{ way: way, dose: dose });
        }
    }
}

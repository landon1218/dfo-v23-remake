// The one of the Black Rose with the first rifle (22231).
fn start(me) {
    this.rose_start(me, #{
        file: "blackroserifle1", thing: 22235, at: 40, sound: "BL_RIFLE_001", voice: "ES",
        flashes: ["blackroserifleeffect1", "blackroserifleeffect2"],
    });
}

fn tick(me) { this.rose_tick(me); }
fn over(me) { this.rose_over(me); }

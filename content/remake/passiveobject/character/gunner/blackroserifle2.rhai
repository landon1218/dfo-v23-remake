// The one of the Black Rose with the second rifle (22232).
fn start(me) {
    this.rose_start(me, #{
        file: "blackroserifle2", thing: 22235, at: 40, sound: "BL_RIFLE_002", voice: "OL",
        flashes: ["blackroserifleeffect3", "blackroserifleeffect4"],
    });
}

fn tick(me) { this.rose_tick(me); }
fn over(me) { this.rose_over(me); }

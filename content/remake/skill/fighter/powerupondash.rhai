// Stampede: the further she runs, the stronger she gets, up to a point; it lasts a little after she stops.
// Columns: 0 strength for every 100 pixels, 1 how long it lasts. Fixed: 0 the furthest that counts.
fn passive(me) {}

fn buff_tick(me) {
    if this.ran == () { this.ran = 0.0; }
    if me.doing("run") {
        this.ran = min(me.fixed(0), this.ran + abs(me.speed) / 60);
        this.stopped = 0;
        if this.ran >= 100 && this.flares != true {
            this.flares = true;
            me.effect("powerupondash/dashnormal", 1);
            me.effect("powerupondash/dashfloor", -100);
            me.wear("powerupondash/maintain", -1);
        }
        me.boost("stampede", 0, #{ strength: me.info(0) * (this.ran / 100).floor() });
    } else if this.ran > 0 {
        this.stopped += 1000 / 60;
        if this.stopped >= me.info(1) {
            this.ran = 0.0;
            this.flares = false;
            me.drop("powerupondash/maintain");
            me.unboost("stampede");
        }
    }
}

// Rock Hurl: three stones that part ways.
fn tick(me) {
    if this.now(me, 300) {
        for way in -1..=1 { me.make(60003, 10, 0, this.numbers[0], #{ way: way }); }
    }
}

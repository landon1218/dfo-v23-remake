// Feather Wave: six feathers, three ahead and three behind, after `[int data]` 5.
fn tick(me) {
    if me.after(this.numbers[5]) {
        for way in 0..3 {
            for left in [me.left, !me.left] { me.make(60001, 0, 0, 0, #{ way: way, left: left }); }
        }
    }
}

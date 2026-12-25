// A part of the body of Raging Light Dragon, with lightning about it; its head moves it. Its maker gives spark.
fn start(me) { me.wear(this.spark, 1); }
fn tick(me) { if me.every(this.every) { me.again(); } }
fn over(me) {}

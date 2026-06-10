use btms::*;
use rand::prelude::*;

fn main() {
    let mut rng = rand::rng();
    let mut rlist: Vec<i32> = (0..20).map(|_| rng.random_range(0..1024)).collect();
    println!("{rlist:?}");
    // pairings(16);
    btms_weak(&mut rlist);

    println!("{rlist:?}");
    println!("sorted: {}", is_sorted(&rlist));
}

fn is_sorted<T: PartialOrd>(list: &[T]) -> bool {
    for i in 1..list.len() {
        if list[i] < list[i - 1] {
            return false;
        }
    }
    true
}

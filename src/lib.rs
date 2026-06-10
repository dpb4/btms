fn comp_swap<T: PartialOrd>(list: &mut [T], a: usize, b: usize) {
    if list[a] > list[b] {
        list.swap(a, b);
    }
}

fn comp_swap_checked<T: PartialOrd>(list: &mut [T], a: usize, b: usize) {
    if a < list.len() && b < list.len() && list[a] > list[b] {
        list.swap(a, b);
    }
}

fn flip_pairs(size: usize, height: usize) {
    println!("green {height}");
    for i in 0..size / 2 {
        let q = height * ((2 * i) / height);
        let tm = i % (height / 2);
        let gp = (q + tm, q + height - tm - 1);
        println!("[{}, {}]", gp.0, gp.1);
    }
}

fn shuffle_pairs(size: usize, height: usize) {
    println!("yellow {height}");
    for i in 0..size / 2 {
        let q = height * ((2 * i) / height);
        let tm = i % (height / 2);
        let yp = (q + tm, q + tm + height / 2);
        println!("[{}, {}]", yp.0, yp.1);
    }
}

pub fn pairings(size: usize) {
    assert!(size & (size - 1) == 0);

    let mut height = 2;

    while height <= size {
        // green pair
        flip_pairs(size, height);

        // yellow pairs
        let mut sub_height = height / 2;
        while sub_height > 1 {
            shuffle_pairs(size, sub_height);
            sub_height /= 2;
        }

        height *= 2;
    }
}

pub fn btms<T: PartialOrd>(list: &mut [T]) {
    let size = list.len();

    assert!(size & (size - 1) == 0);

    let mut height = 2;

    while height <= size {
        // println!("green @ height {height}");
        for i in 0..size / 2 {
            let q = height * ((2 * i) / height);
            let tm = i % (height / 2);

            // println!("g [{}, {}]", q + tm, q + height - tm - 1);
            comp_swap(list, q + tm, q + height - tm - 1);
        }

        let mut sub_height = height / 2;
        while sub_height > 1 {
            // println!("yellow @ sub height {sub_height}");
            for i in 0..size / 2 {
                let q = sub_height * ((2 * i) / sub_height);
                let tm = i % (sub_height / 2);

                // println!("y [{}, {}]", q + tm, q + tm + sub_height / 2);
                comp_swap(list, q + tm, q + tm + sub_height / 2);
            }
            sub_height /= 2;
        }
        height *= 2;
    }
}

pub fn btms_weak<T: PartialOrd>(list: &mut [T]) {
    let size = list.len();

    let mut height = 2;

    while height <= size {
        // println!("green @ height {height}");
        for i in 0..size / 2 {
            let q = height * ((2 * i) / height);
            let tm = i % (height / 2);

            // println!("g [{}, {}]", q + tm, q + height - tm - 1);
            comp_swap_checked(list, q + tm, q + height - tm - 1);
        }

        let mut sub_height = height / 2;
        while sub_height > 1 {
            // println!("yellow @ sub height {sub_height}");
            for i in 0..size / 2 {
                let q = sub_height * ((2 * i) / sub_height);
                let tm = i % (sub_height / 2);

                // println!("y [{}, {}]", q + tm, q + tm + sub_height / 2);
                comp_swap_checked(list, q + tm, q + tm + sub_height / 2);
            }
            sub_height /= 2;
        }
        height *= 2;
    }
}

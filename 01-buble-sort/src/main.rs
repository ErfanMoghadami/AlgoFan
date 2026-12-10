fn buble_sort(vec: &mut Vec<i32>) -> &mut Vec<i32> {
    let mut swapped = true;

    while swapped {
        swapped = false;
        for i in 0..vec.len() - 1 {
            if vec[i] > vec[i + 1] {
                vec.swap(i, i + 1);
                swapped = true;
            }
        }
    }
    return vec;
}

fn main() {
    let mut vec = vec![2, 1, 4, 6, 5, 8, 7];
    buble_sort(&mut vec);
    println!("{:?}", vec)
}

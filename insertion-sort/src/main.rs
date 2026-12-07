fn main() {
    let mut arr = vec![5, 2, 9, 1, 5, 6];
        let n = arr.len();
        sort(&mut arr, n);
        println!("{:?}", arr);
}

fn sort(arr: &mut Vec<i32>, n: usize) {
    for i in 1..n {
        let key = arr[i];

        let mut j: i32 = (i - 1) as i32;

        while j >= 0 && arr[j as usize] > key {
            j -= 1
        }
        arr[(j + 1) as usize] = key;
    }
}

fn main() {
    let mut arr = vec![5, 2, 9, 1, 5, 6];
    sort(&mut arr);
    println!("{:?}", arr);
}

fn sort(arr: &mut Vec<i32>) {
    for i in 1..arr.len() {
        let key = arr[i];
        // println!("{}", arr[i]);
        let mut j: i32 = (i - 1) as i32;
        println!("{}", i);

        while j >= 0 && arr[j as usize] > key {
            arr[(j + 1) as usize] = arr[j as usize];
            j -= 1
        }
        arr[(j + 1) as usize] = key;
    }
}

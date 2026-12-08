#[allow(dead_code)]

struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut answer: Vec<i32> = Vec::new();

        for i in 0..nums.len() {
            for j in (i + 1)..nums.len() {
                let x = nums[i] + nums[j];

                if x == target {
                    answer.push(i as i32);
                    answer.push(j as i32);
                    return answer;
                }
            }
        }

        answer
    }
}

fn main() {
    let nums = vec![2, 11, 7, 15];
    let target = 9;
    let javab = Solution::two_sum(nums, target);
    println!("{:?}", javab)
}

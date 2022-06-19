
fn main() {


mod solutions{
    use std::collections::HashSet;
    use std::hash::Hash;
    use std::vec;

    pub fn contains_duplicate(nums: Vec<i32>) -> bool {
        let mut hash_set: HashSet<i32> = HashSet::new();
        for num in nums {
            if hash_set.contains(&num) {return true;}
            hash_set.insert(num);
        }
        return false;
    }

    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut prev_diff: HashSet<i32> = HashSet::new();


        for (i, num) in nums.iter().enumerate() {
            let diff: i32 = target - num;
            if prev_diff.contains(&diff) {
                return vec![prev_diff.get(&diff).expect("failed"), i];
            }
            prev_diff.insert(i as i32);
        }
    }
    }
}
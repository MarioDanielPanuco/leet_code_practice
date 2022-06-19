
fn main() {

}


mod solutions{
    use std::collections::{HashMap, HashSet};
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
        let mut prev_diff: HashMap<i32, i32> = HashMap::new();

        for (i, num) in nums.iter().enumerate() {
            let i = i as i32;
            let diff: i32 = target - num;
            if let Some(&diff_index) = prev_diff.get(&diff) {
                return vec![diff_index as i32, i as i32];
            }
            prev_diff.insert(*num, i);
        }
        vec![]
    }

    pub fn is_anagram(s: String, t: String) -> bool {
        true
    }
}

#[cfg(test)]
mod tests{
    use crate::solutions;
    #[test]
    pub fn test_two_sum() {
        assert_eq!(solutions::two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
    }

    #[test]
    pub fn test_anagram() {
        assert_eq!(solutions::is_anagram(
                String::from("anagram"),
                String::from("nagaram")),
           true);

    }

    #[test]
    #[warn(dead_code)]
    pub fn test_contains_duplicate() {

    }
}
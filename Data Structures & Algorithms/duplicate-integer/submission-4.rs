impl Solution {
    pub fn has_duplicate(nums: Vec<i32>) -> bool {
    
        // let mut hash_set: HashSet<i32> = HashSet::new();
        let mut hash_set: HashSet<i32> = HashSet::with_capacity(nums.len());
        for value in &nums{
            let not_seen = hash_set.insert(*value);
            if !not_seen {
                return true ; 
            }
            
        }
        return false;

    }
}

pub struct Solution;

impl Solution {
    pub fn is_valid(s: String) -> bool {
        if s.len() % 2 != 0 {
            return false;
        }
        let mut stack = Vec::new();
        for c in s.chars() {
            if c == '(' || c == '{' || c == '[' {
                stack.push(c);
                continue;
            }
            if (stack.is_empty()) {
                return false;
            }
            let char = stack.pop().unwrap();

            if char == '(' && c != ')' {
                return false;

            } else if char == '{' && c != '}' {
                return false;

            } else if char == '[' && c != ']' {
                return false;
            }
        }
        stack.is_empty()
    }
}
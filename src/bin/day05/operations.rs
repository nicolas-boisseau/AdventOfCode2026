pub trait Operation {
    fn get_op_name(&self) -> String;
    fn apply(&self, input: usize) -> usize;
}

pub struct OpNumber {
    pub value: usize
}
impl Operation for OpNumber {
    fn get_op_name(&self) -> String {
        "OpNumber".to_string()
    }

    #[inline(never)]
    fn apply(&self, input: usize) -> usize {
        return (input.to_string() + self.value.to_string().as_str()).parse::<usize>().unwrap();
    }
}

pub struct OpMultiplier {
    pub value: usize
}
impl Operation for OpMultiplier {
    fn get_op_name(&self) -> String {
        "OpMultiplier".to_string()
    }

    #[inline(never)]
    fn apply(&self, input: usize) -> usize {
        return input * self.value;
    }
}

pub struct OpDivider {
    pub value: usize
}

impl Operation for OpDivider {
    fn get_op_name(&self) -> String {
        "OpDivider".to_string()
    }

    #[inline(never)]
    fn apply(&self, input: usize) -> usize {
        return input / self.value;
    }
}

pub struct OpReplacer {
    pub to_replace: usize,
    pub value: usize
}

impl Operation for OpReplacer {
    fn get_op_name(&self) -> String {
        "OpReplacer".to_string()
    }

    #[inline(never)]
    fn apply(&self, input: usize) -> usize {
        let s = input.to_string();
        s.replace(self.to_replace.to_string().as_str(), self.value.to_string().as_str()).parse::<usize>().unwrap()
    }
}

pub struct OpOctal {}
impl Operation for OpOctal {
    fn get_op_name(&self) -> String {
        "OpOctal".to_string()
    }

    #[inline(never)]
    fn apply(&self, input: usize) -> usize {
        //  replaces the displayed value with the digits of its octal representation
        let octal_str = format!("{:o}", input);
        octal_str.parse::<usize>().unwrap()
    }
}

pub struct OpBksp {}
impl Operation for OpBksp {
    fn get_op_name(&self) -> String {
        "OpBksp".to_string()
    }

    #[inline(never)]
    fn apply(&self, input: usize) -> usize {
        let s = input.to_string();
        if s.len() <= 1 {
            return 0;
        }
        s[..s.len()-1].parse::<usize>().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number() {
        let op = OpNumber { value: 7 };
        assert_eq!(op.apply(0), 7);
        assert_eq!(op.apply(12), 127);
        assert_eq!(OpNumber { value: 0 }.apply(12), 120);
    }

    #[test]
    fn multiplier() {
        let op = OpMultiplier { value: 3 };
        assert_eq!(op.apply(0), 0);
        assert_eq!(op.apply(7), 21);
        assert_eq!(OpMultiplier { value: 0 }.apply(7), 0);
    }

    #[test]
    fn divider() {
        let op = OpDivider { value: 20 };
        assert_eq!(op.apply(4), 0);
        assert_eq!(op.apply(3), 0);
        assert_eq!(OpDivider { value: 2 }.apply(4), 2);
    }

    #[test]
    #[should_panic]
    fn divider_by_zero() {
        OpDivider { value: 0 }.apply(20);
    }

    #[test]
    fn replacer() {
        let op = OpReplacer { to_replace: 0, value: 5 };
        assert_eq!(op.apply(0), 5);
        assert_eq!(op.apply(1010), 1515);
        assert_eq!(op.apply(123), 123);
        assert_eq!(OpReplacer { to_replace: 1, value: 0 }.apply(12), 2);
    }

    #[test]
    fn octal() {
        let op = OpOctal {};
        assert_eq!(op.apply(0), 0);
        assert_eq!(op.apply(7), 7);
        assert_eq!(op.apply(8), 10);
        assert_eq!(op.apply(64), 100);
        assert_eq!(op.apply(123), 173);
        assert_eq!(op.apply(173), 255);
    }

    #[test]
    fn backspace() {
        let op = OpBksp {};
        assert_eq!(op.apply(0), 0);
        assert_eq!(op.apply(7), 0);
        assert_eq!(op.apply(123), 12);
        assert_eq!(op.apply(100), 10);
    }
}

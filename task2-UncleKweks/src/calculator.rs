///-------------------------------------------------------------------------------
///
/// This is your calculator implementation task 
/// to practice enums, structs, and methods.
/// 
/// Complete the implementation of the Calculator struct and its methods.
/// 
/// The calculator should support basic arithmetic 
/// operations (addition, subtraction, multiplication)
/// with overflow protection and maintain a history 
/// of operations.
/// 
/// Tasks:
/// 1. Implement the OperationType enum methods
/// 2. Implement the Operation struct constructor
/// 3. Implement all Calculator methods
/// 
///-------------------------------------------------------------------------------

#[derive(Clone)]
pub enum OperationType {
    Addition,
    Subtraction,
    Multiplication,
}

impl OperationType {
    pub fn get_sign(&self) -> &str {
        match self {
            OperationType::Addition => "+",
            OperationType::Subtraction => "-",
            OperationType::Multiplication => "*",
        }
    }

    pub fn perform(&self, x: i64, y: i64) -> Option<i64> {
        match self {
            OperationType::Addition => x.checked_add(y),
            OperationType::Subtraction => x.checked_sub(y),
            OperationType::Multiplication => x.checked_mul(y),
        }
    }
}

#[derive(Clone)]
pub struct Operation {
    pub first_num: i64,
    pub second_num: i64,
    pub operation_type: OperationType,
}

impl Operation {
    pub fn new(first_num: i64, second_num: i64, operation_type: OperationType) -> Self {
        Self { first_num, second_num, operation_type }
    }
}

pub struct Calculator {
    pub history: Vec<Operation>,
}

impl Calculator {
    pub fn new() -> Self {
        Self { history: Vec::new() }
    }

    pub fn addition(&mut self, x: i64, y: i64) -> Option<i64> {
        let operation = Operation::new(x, y, OperationType::Addition);
        if let Some(result) = operation.operation_type.perform(x, y) {
            self.history.push(operation);
            Some(result)
        } else {
            None
        }
    }

    pub fn subtraction(&mut self, x: i64, y: i64) -> Option<i64> {
        let operation = Operation::new(x, y, OperationType::Subtraction);
        if let Some(result) = operation.operation_type.perform(x, y) {
            self.history.push(operation);
            Some(result)
        } else {
            None
        }
    }

    pub fn multiplication(&mut self, x: i64, y: i64) -> Option<i64> {
        let operation = Operation::new(x, y, OperationType::Multiplication);
        if let Some(result) = operation.operation_type.perform(x, y) {
            self.history.push(operation);
            Some(result)
        } else {
            None
        }
    }

    pub fn show_history(&self) -> String {
        let mut output = String::new();
        for (index, op) in self.history.iter().enumerate() {
            if let Some(result) = op.operation_type.perform(op.first_num, op.second_num) {
                output.push_str(&format!(
                    "{}: {} {} {} = {}\n",
                    index,
                    op.first_num,
                    op.operation_type.get_sign(),
                    op.second_num,
                    result
                ));
            }
        }
        output
    }

    pub fn repeat(&mut self, operation_index: usize) -> Option<i64> {
        if let Some(op) = self.history.get(operation_index) {
            if let Some(result) = op.operation_type.perform(op.first_num, op.second_num) {
                let new_op = op.clone();
                self.history.push(new_op);
                Some(result)
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
    }
}

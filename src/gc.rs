// This is a simple garbage collector
// for the Lox language in Crafting Interpreters
use std::{alloc::{alloc, dealloc, Layout}, cell::Cell};

use crate::types::Value;

struct Object<T> {
    marked: Cell<bool>,
    value: T,
}

// I'm going to use a simple mark and sweep algorithm
struct GarbageCollector {
    stack: Vec<Object<Value>>
}


impl GarbageCollector {
    pub fn new() -> Self {
        GarbageCollector {
            stack: Vec::new(),
        }
    }

    // calls a closure that mutates the heap
    pub fn mutate(&mut self, f: impl FnOnce()) {
        // f();
    }

    pub fn collect_garbage(&self) {
    }

    fn mark_roots(&self) {
        for object in &self.stack {
            self.mark_object(object);
        }
    }

    fn mark_object(&self, object: &Object<Value>) {
        if object.marked.get() {
            return;
        }

        match object.value {
            Value::String(_) | Value::Function(_) | Value::Closure(_) => {
                object.marked.set(true);
            },
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gc() {
        let mut gc = GarbageCollector::new();
        gc.mutate(|| {
            let value = Value::Number(1.0);
            let object = Object {
                marked: Cell::new(false),
                value,
            };
            gc.stack.push(object);
        });
        gc.collect_garbage();
    }
}
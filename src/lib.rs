use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Priority of a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

/// A task in the queue.
#[derive(Debug, Clone)]
pub struct Task<T: Clone> {
    pub id: String,
    pub payload: T,
    pub priority: Priority,
    pub created_at: Instant,
    pub retries: u32,
    pub max_retries: u32,
}

/// A simple in-memory priority task queue.
pub struct TaskQueue<T: Clone> {
    queues: Vec<VecDeque<Task<T>>>,
}

impl<T: Clone> TaskQueue<T> {
    const PRIORITY_LEVELS: usize = 4;

    pub fn new() -> Self {
        let queues = (0..Self::PRIORITY_LEVELS)
            .map(|_| VecDeque::new())
            .collect();
        Self { queues }
    }

    pub fn enqueue(&mut self, task: Task<T>) {
        let idx = task.priority as usize;
        self.queues[idx].push_back(task);
    }

    pub fn dequeue(&mut self) -> Option<Task<T>> {
        for q in self.queues.iter_mut().rev() {
            if let Some(task) = q.pop_front() {
                return Some(task);
            }
        }
        None
    }

    pub fn len(&self) -> usize {
        self.queues.iter().map(|q| q.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T: Clone> Default for TaskQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

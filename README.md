# Task Queue

A Rust **priority task queue** with four priority levels and FIFO ordering within each level — the scheduling primitive for ordered work dispatch in concurrent systems.

## Why It Matters

Not all tasks are equally urgent. A heartbeat message must be processed before a log flush; a user request should be served before a background compaction. Priority queues solve this by ordering work by urgency. This implementation uses a multi-level FIFO approach (one queue per priority level) that guarantees **fairness within a priority**: two tasks at the same priority are processed in arrival order, not arbitrary heap order. This is the same pattern used in Linux's Completely Fair Scheduler (with more priority levels), Redis queues, and RabbitMQ priority queues.

## How It Works

### Multi-Level FIFO

```
Priority levels: [Low(0), Normal(1), High(2), Critical(3)]

Queue structure:
  Critical: [task_A] → [task_B] → ...
  High:     [task_C] → ...
  Normal:   [task_D] → [task_E] → [task_F] → ...
  Low:      [task_G] → ...
```

### Dequeue — O(levels)

Always dequeue from the highest non-empty priority level:

```
dequeue():
    for level in CRITICAL..LOW:    // high to low
        if queues[level] is not empty:
            return queues[level].pop_front()
    return None  // all empty
```

This is **strict priority**: a Critical task always preempts a Normal task. No fairness across levels unless the application adds rate-limiting.

### Enqueue — O(1)

```
enqueue(task):
    queues[task.priority].push_back(task)
```

`VecDeque` push is O(1) amortized.

### Task Structure

```
Task<T> {
    id: String,
    payload: T,
    priority: Priority,
    created_at: Instant,
    retries: u32,
    max_retries: u32,
}
```

The `retries` field supports dead-letter queue patterns: after `max_retries` failures, the task is moved to a DLQ instead of being re-enqueued.

### Complexity

| Operation | Time |
|-----------|------|
| enqueue | O(1) |
| dequeue | O(L) where L = priority levels (here, 4) |
| len | O(L) — sum across all levels |
| Space | O(n) |

### Compared to Alternatives

| Structure | Dequeue | Notes |
|-----------|---------|-------|
| This crate (multi-FIFO) | O(L) | Strict priority, FIFO within level |
| Binary heap | O(log n) | Priority queue, but no FIFO within level |
| Weighted fair queue | O(log n) | Proportional fairness across levels |
| Round-robin | O(1) | No priority distinction |

## Quick Start

```rust
use task_queue::{TaskQueue, Task, Priority};

fn main() {
    let mut queue: TaskQueue<String> = TaskQueue::new();

    queue.enqueue(Task {
        id: "log-flush".into(),
        payload: "flush /var/log/app.log".into(),
        priority: Priority::Low,
        created_at: std::time::Instant::now(),
        retries: 0,
        max_retries: 3,
    });

    queue.enqueue(Task {
        id: "heartbeat".into(),
        payload: "send heartbeat to cocapn".into(),
        priority: Priority::Critical,
        created_at: std::time::Instant::now(),
        retries: 0,
        max_retries: 5,
    });

    // Critical task is dequeued first
    let next = queue.dequeue().unwrap();
    assert_eq!(next.id, "heartbeat");
    assert_eq!(next.priority, Priority::Critical);
}
```

## API

### `TaskQueue<T: Clone>`
- `new()` — create empty queue
- `enqueue(task)` — add task to appropriate priority level
- `dequeue() -> Option<Task<T>>` — pop highest-priority, oldest task
- `len() / is_empty()` — total count across all levels

### `Task<T: Clone>`
- `id: String`, `payload: T`
- `priority: Priority`, `created_at: Instant`
- `retries: u32`, `max_retries: u32`

### `Priority`
- `Low(0)`, `Normal(1)`, `High(2)`, `Critical(3)`

## Architecture Notes

In SuperInstance, the task queue dispatches work to fleet ships. The Cocapn enqueues tasks with priorities derived from the γ + η = C conservation law: conservation violations (Critical) preempt normal exploitation work (Normal), which preempts background exploration (Low). The strict-priority ordering ensures fleet stability is always addressed before productive work. See [Architecture](https://github.com/SuperInstance/SuperInstance/blob/main/ARCHITECTURE.md).

## References

- Love, R. (2010). *Linux Kernel Development*, 3rd ed., Ch. 4 (Process Scheduling). Addison-Wesley.
- Tanenbaum, A. & Woodhull, A. (2014). *Operating Systems: Design and Implementation*, 3rd ed. (multi-level feedback queues).
- RabbitMQ. *Priority Queues*. rabbitmq.com/priority.html

## License

MIT

/// Task scheduler — manages burst session scheduling and context switching.
use crate::burst::Burst;

pub struct BurstScheduler {
    queue: std::collections::VecDeque<Burst>,
}

impl BurstScheduler {
    pub fn new() -> Self {
        Self { queue: std::collections::VecDeque::new() }
    }

    pub fn enqueue(&mut self, burst: Burst) {
        self.queue.push_back(burst);
    }

    pub fn next(&mut self) -> Option<Burst> {
        self.queue.pop_front()
    }

    pub fn pending_count(&self) -> usize {
        self.queue.len()
    }
}

impl Default for BurstScheduler {
    fn default() -> Self { Self::new() }
}

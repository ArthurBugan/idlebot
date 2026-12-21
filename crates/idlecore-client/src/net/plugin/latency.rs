use super::*;

#[derive(Debug, Clone)]
pub struct LatencyWindow {
    pub(super) samples: VecDeque<f32>,
    pub(super) max: usize,
}

impl Default for LatencyWindow {
    fn default() -> Self {
        Self {
            samples: VecDeque::new(),
            max: 60,
        }
    }
}

impl LatencyWindow {
    pub fn push_ms(&mut self, ms: f32) {
        if self.samples.len() == self.max {
            self.samples.pop_front();
        }
        self.samples.push_back(ms);
    }

    pub fn avg_ms(&self) -> Option<f32> {
        if self.samples.is_empty() {
            return None;
        }
        Some(self.samples.iter().sum::<f32>() / self.samples.len() as f32)
    }

    pub fn sample_count(&self) -> usize {
        self.samples.len()
    }

    #[cfg(test)]
    pub fn latest_ms(&self) -> Option<f32> {
        self.samples.back().copied()
    }
}

#[derive(Resource, Default)]
pub struct ServerLatency {
    pub window: LatencyWindow,
    pub(super) request_sent_at: Option<Instant>,
}

impl ServerLatency {
    pub fn note_request(&mut self) {
        self.request_sent_at = Some(Instant::now());
    }

    pub fn resolve(&mut self) -> Option<f32> {
        let sent = self.request_sent_at.take()?;
        let ms = sent.elapsed().as_secs_f32() * 1000.0;
        self.window.push_ms(ms);
        Some(ms)
    }
}

#[cfg(test)]
mod latency_tests {
    use super::*;

    #[test]
    fn window_averages_and_rolls_off() {
        let mut w = LatencyWindow {
            max: 3,
            ..Default::default()
        };
        w.push_ms(10.0);
        w.push_ms(20.0);
        w.push_ms(30.0);
        assert_eq!(w.sample_count(), 3);
        assert_eq!(w.avg_ms().unwrap(), 20.0);
        assert_eq!(w.latest_ms().unwrap(), 30.0);
        w.push_ms(60.0);
        assert_eq!(w.sample_count(), 3);
        assert_eq!(w.avg_ms().unwrap(), 110.0 / 3.0);
    }

    #[test]
    fn empty_window_has_no_avg() {
        let w = LatencyWindow::default();
        assert_eq!(w.avg_ms(), None);
        assert_eq!(w.latest_ms(), None);
    }

    #[test]
    fn resolve_requires_request() {
        let mut latency = ServerLatency::default();
        assert_eq!(latency.resolve(), None);
        latency.note_request();
        assert!(latency.resolve().is_some());
        assert_eq!(latency.resolve(), None);
        assert_eq!(latency.window.sample_count(), 1);
    }
}

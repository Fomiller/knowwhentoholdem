use std::hash::Hash;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Answer<A> {
    pub picked: A,
    pub correct: A,
    pub ms: f64,
}

impl<A: PartialEq> Answer<A> {
    pub fn right(&self) -> bool {
        self.picked == self.correct
    }
}

#[derive(Clone, Debug)]
pub struct Stats<A> {
    answers: Vec<Answer<A>>,
    streak: u32,
    best_streak: u32,
}

impl<A> Default for Stats<A> {
    fn default() -> Self {
        Stats {
            answers: Vec::new(),
            streak: 0,
            best_streak: 0,
        }
    }
}

impl<A: Copy + Eq + Hash> Stats<A> {
    pub fn record(&mut self, answer: Answer<A>) {
        if answer.right() {
            self.streak += 1;
            self.best_streak = self.best_streak.max(self.streak);
        } else {
            self.streak = 0;
        }
        self.answers.push(answer);
    }

    pub fn streak(&self) -> u32 {
        self.streak
    }

    pub fn best_streak(&self) -> u32 {
        self.best_streak
    }

    pub fn total(&self) -> usize {
        self.answers.len()
    }

    pub fn accuracy(&self) -> Option<f64> {
        accuracy(self.answers.iter())
    }

    pub fn median_ms(&self) -> Option<f64> {
        median(self.answers.iter().map(|a| a.ms).collect())
    }

    pub fn top_mistakes(&self, n: usize) -> Vec<(A, A, usize)> {
        let mut counts: Vec<(A, A, usize)> = Vec::new();
        for a in self.answers.iter().filter(|a| !a.right()) {
            match counts
                .iter_mut()
                .find(|(p, c, _)| *p == a.picked && *c == a.correct)
            {
                Some(entry) => entry.2 += 1,
                None => counts.push((a.picked, a.correct, 1)),
            }
        }
        counts.sort_by_key(|entry| std::cmp::Reverse(entry.2));
        counts.truncate(n);
        counts
    }

    pub fn by_correct(&self) -> Vec<(A, usize, f64, f64)> {
        let mut keys: Vec<A> = Vec::new();
        for a in &self.answers {
            if !keys.contains(&a.correct) {
                keys.push(a.correct);
            }
        }
        keys.into_iter()
            .map(|key| {
                let group: Vec<&Answer<A>> =
                    self.answers.iter().filter(|a| a.correct == key).collect();
                let acc = accuracy(group.iter().copied()).unwrap_or(0.0);
                let med = median(group.iter().map(|a| a.ms).collect()).unwrap_or(0.0);
                (key, group.len(), acc, med)
            })
            .collect()
    }
}

fn accuracy<'a, A: PartialEq + 'a>(answers: impl Iterator<Item = &'a Answer<A>>) -> Option<f64> {
    let (right, total) = answers.fold((0usize, 0usize), |(r, t), a| {
        (r + a.right() as usize, t + 1)
    });
    (total > 0).then(|| right as f64 / total as f64)
}

fn median(mut values: Vec<f64>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    Some(if values.len().is_multiple_of(2) {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(p: u8, c: u8, ms: f64) -> Answer<u8> {
        Answer {
            picked: p,
            correct: c,
            ms,
        }
    }

    #[test]
    fn empty_stats_have_no_accuracy_or_median() {
        let s = Stats::<u8>::default();
        assert_eq!(s.accuracy(), None);
        assert_eq!(s.median_ms(), None);
    }

    #[test]
    fn streak_resets_on_wrong_and_best_is_kept() {
        let mut s = Stats::default();
        for x in [a(1, 1, 1.), a(2, 2, 1.), a(1, 2, 1.), a(3, 3, 1.)] {
            s.record(x);
        }
        assert_eq!(s.streak(), 1);
        assert_eq!(s.best_streak(), 2);
    }

    #[test]
    fn median_odd_and_even() {
        let mut s = Stats::default();
        for ms in [300., 100., 200.] {
            s.record(a(1, 1, ms));
        }
        assert_eq!(s.median_ms(), Some(200.));
        s.record(a(1, 1, 400.));
        assert_eq!(s.median_ms(), Some(250.));
    }

    #[test]
    fn accuracy_counts_right_answers() {
        let mut s = Stats::default();
        s.record(a(1, 1, 1.));
        s.record(a(1, 2, 1.));
        assert_eq!(s.accuracy(), Some(0.5));
    }

    #[test]
    fn top_mistakes_sorted_by_count() {
        let mut s = Stats::default();
        for x in [a(1, 2, 1.), a(3, 4, 1.), a(3, 4, 1.), a(5, 5, 1.)] {
            s.record(x);
        }
        assert_eq!(s.top_mistakes(5), vec![(3, 4, 2), (1, 2, 1)]);
    }

    #[test]
    fn by_correct_groups_by_the_right_answer() {
        let mut s = Stats::default();
        for x in [a(1, 2, 100.), a(2, 2, 300.), a(4, 4, 50.)] {
            s.record(x);
        }
        assert_eq!(s.by_correct(), vec![(2, 2, 0.5, 200.), (4, 1, 1.0, 50.)]);
    }
}

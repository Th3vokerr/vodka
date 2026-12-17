//! Prune spill references even when promotion has no budget. Only hold strong
//! candidates when the mover can actually consume them this frame.

use std::sync::{Arc, Weak};

pub(super) enum State {
    Drop,
    Keep,
    Candidate,
}

pub(super) fn collect<T>(
    spills: &mut Vec<Weak<T>>,
    has_room: bool,
    mut classify: impl FnMut(&T) -> State,
) -> (Vec<Arc<T>>, usize) {
    let mut candidates = Vec::new();
    let mut count = 0;
    spills.retain(|weak| {
        let Some(copy) = weak.upgrade() else {
            return false;
        };
        match classify(&copy) {
            State::Drop => false,
            State::Keep => true,
            State::Candidate => {
                count += 1;
                if has_room {
                    candidates.push(copy);
                }
                true
            }
        }
    });
    (candidates, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_room_prunes_dead_and_ineligible_but_keeps_recent_and_idle_spills() {
        let recent = Arc::new(0);
        let idle = Arc::new(1);
        let ineligible = Arc::new(2);
        let dead = Weak::new();
        let mut spills = vec![
            dead,
            Arc::downgrade(&recent),
            Arc::downgrade(&idle),
            Arc::downgrade(&ineligible),
        ];
        let classify = |value: &i32| match value {
            0 => State::Candidate,
            1 => State::Keep,
            _ => State::Drop,
        };
        let (candidates, count) = collect(&mut spills, false, classify);
        assert_eq!(count, 1);
        assert_eq!(candidates.capacity(), 0);
        assert_eq!(spills.len(), 2);
        assert_eq!(Arc::strong_count(&recent), 1);

        // A later frame with room must still find the recent resource.
        let (candidates, count) = collect(&mut spills, true, classify);
        assert_eq!(count, 1);
        assert_eq!(candidates.len(), 1);
        assert!(Arc::ptr_eq(&candidates[0], &recent));
        assert_eq!(Arc::strong_count(&idle), 1);
        drop(candidates);
        drop(recent);
        let (candidates, count) = collect(&mut spills, true, classify);
        assert!(candidates.is_empty());
        assert_eq!(count, 0);
        assert_eq!(spills.len(), 1);
    }

    #[test]
    fn candidates_preserve_order_and_identity_with_room() {
        let copies: Vec<_> = (0..8).map(Arc::new).collect();
        let mut spills = copies.iter().map(Arc::downgrade).collect();
        let (candidates, count) = collect(&mut spills, true, |v| {
            if v % 2 == 0 {
                State::Candidate
            } else {
                State::Keep
            }
        });
        assert_eq!(count, 4);
        assert_eq!(spills.len(), 8);
        for (candidate, original) in candidates.iter().zip(copies.iter().step_by(2)) {
            assert!(Arc::ptr_eq(candidate, original));
        }
    }
}

//! Section 30.2: CPU profiling and flame graphs — folded stack representation,
//! inclusive vs. self (exclusive) CPU time accounting, and flame-graph span math.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// A single folded stack entry in Brendan Gregg's `a;b;c <count>` format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldedStack {
    pub frames: Vec<String>,
    pub samples: u64,
}

/// Inclusive (anywhere in stack) and self (leaf / on-CPU top of stack) counts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameStats {
    pub inclusive_samples: u64,
    pub self_samples: u64,
}

/// Parses Brendan Gregg's collapsed-stack format (`main;worker;crc32 42`).
pub fn parse_folded_stacks(text: &str) -> Vec<FoldedStack> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((stack_part, count_part)) = trimmed.rsplit_once(' ')
            && let Ok(samples) = count_part.trim().parse::<u64>()
        {
            let frames = stack_part
                .split(';')
                .filter(|f| !f.is_empty())
                .map(str::to_owned)
                .collect();
            out.push(FoldedStack { frames, samples });
        }
    }
    out
}

/// Aggregates inclusive and self sample counts per function symbol.
///
/// Notice the classic flame-graph reading rule:
/// - **Width** of a box = **inclusive** time (this function plus everything it calls).
/// - **Plateau** (uncovered top edge of a box) = **self** time (CPU samples landing
///   directly in this function's own instructions).
pub fn account_samples(stacks: &[FoldedStack]) -> (u64, BTreeMap<String, FrameStats>) {
    let mut total = 0_u64;
    let mut map: BTreeMap<String, FrameStats> = BTreeMap::new();

    for stack in stacks {
        total = total.saturating_add(stack.samples);
        // Count each unique frame in a stack once for inclusive time (avoiding
        // double-counting recursive calls).
        let mut seen_in_stack = Vec::with_capacity(stack.frames.len());
        for frame in &stack.frames {
            if !seen_in_stack.contains(&frame.as_str()) {
                seen_in_stack.push(frame.as_str());
                map.entry(frame.clone()).or_default().inclusive_samples += stack.samples;
            }
        }
        if let Some(leaf) = stack.frames.last() {
            map.entry(leaf.clone()).or_default().self_samples += stack.samples;
        }
    }

    (total, map)
}

/// Computes the fractional inclusive and self percentages for a named symbol.
pub fn symbol_percentages(
    total: u64,
    stats: &BTreeMap<String, FrameStats>,
    symbol: &str,
) -> (f64, f64) {
    if total == 0 {
        return (0.0, 0.0);
    }
    match stats.get(symbol) {
        Some(s) => (
            (s.inclusive_samples as f64) * 100.0 / (total as f64),
            (s.self_samples as f64) * 100.0 / (total as f64),
        ),
        None => (0.0, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_inclusive_width_from_self_plateau() {
        let folded = "\
main;naive_get;open 450
main;naive_get;read 210
main;naive_get;close 290
main;naive_get;crc32 50
";
        let stacks = parse_folded_stacks(folded);
        let (total, stats) = account_samples(&stacks);
        assert_eq!(total, 1_000);

        let (naive_inc, naive_self) = symbol_percentages(total, &stats, "naive_get");
        assert!((naive_inc - 100.0).abs() < 1e-6);
        assert!((naive_self - 0.0).abs() < 1e-6);

        let (open_inc, open_self) = symbol_percentages(total, &stats, "open");
        assert!((open_inc - 45.0).abs() < 1e-6);
        assert!((open_self - 45.0).abs() < 1e-6);
    }

    #[test]
    fn recursive_frame_is_not_double_counted_in_inclusive_total() {
        let folded = "main;walk;walk;walk;stat 100\n";
        let stacks = parse_folded_stacks(folded);
        let (total, stats) = account_samples(&stacks);
        let (walk_inc, walk_self) = symbol_percentages(total, &stats, "walk");
        assert!((walk_inc - 100.0).abs() < 1e-6);
        assert!((walk_self - 0.0).abs() < 1e-6);
    }
}

/// Proportional Item Allocation using the Hare-Niemeyer (Largest Remainder) Method.
/// Guarantees that SUM(allocated_total) == order_total down to the single Rupiah (Rp 0 discrepancy).
pub fn allocate_order_total(subtotals: &[i64], order_total: i64) -> Vec<i64> {
    let n = subtotals.len();
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![order_total];
    }

    let items_subtotal_sum: i64 = subtotals.iter().sum();

    // If subtotal sum is 0 (free items), distribute equally
    if items_subtotal_sum <= 0 {
        let base_share = order_total / (n as i64);
        let mut remainder = order_total - base_share * (n as i64);
        return (0..n)
            .map(|_| {
                let extra = if remainder > 0 {
                    remainder -= 1;
                    1
                } else {
                    0
                };
                base_share + extra
            })
            .collect();
    }

    // 1. Calculate integer floor share and exact remainder numerator
    let mut calculated: Vec<(usize, i64, f64)> = subtotals
        .iter()
        .enumerate()
        .map(|(idx, &sub)| {
            let exact_share = (sub as f64 * order_total as f64) / (items_subtotal_sum as f64);
            let floor_share = exact_share.floor() as i64;
            let fraction = exact_share - (floor_share as f64);
            (idx, floor_share, fraction)
        })
        .collect();

    // 2. Compute remainder
    let sum_floors: i64 = calculated.iter().map(|c| c.1).sum();
    let mut remainder = order_total - sum_floors;

    // 3. Sort by largest fraction descending
    calculated.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

    // 4. Distribute +1 to items with largest fractions
    let mut allocations = vec![0i64; n];
    for (idx, floor_share, _) in calculated {
        let extra = if remainder > 0 {
            remainder -= 1;
            1
        } else {
            0
        };
        allocations[idx] = floor_share + extra;
    }

    allocations
}

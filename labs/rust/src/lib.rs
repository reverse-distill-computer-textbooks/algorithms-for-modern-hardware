//! Deterministic models, not timing measurements.
#![deny(unsafe_op_in_unsafe_fn)]
use std::collections::BTreeMap;

pub const SCAN_INPUT: [u32; 9] = [u32::MAX, 2, 7, 1, 3, u32::MAX, 5, 0, 1];

pub fn span(deps: &[Vec<usize>], latencies: &[usize]) -> usize {
    assert_eq!(deps.len(), latencies.len());
    let mut ends = Vec::new();
    for (prev, cost) in deps.iter().zip(latencies) {
        ends.push(cost + prev.iter().map(|&i| ends[i]).max().unwrap_or(0));
    }
    ends.into_iter().max().unwrap_or(0)
}

pub fn effective_address(base: usize, index: usize, stride: usize) -> usize {
    base + index * stride
}

pub fn squares(input: &[i64]) -> Vec<i64> {
    let mut table = BTreeMap::new();
    for &x in input {
        table.entry(x).or_insert_with(|| x * x);
    }
    input.iter().map(|x| table[x]).collect()
}

pub fn speedup(part: f64, gain: f64) -> f64 {
    1.0 / (1.0 - part + part / gain)
}

pub fn sqrt_newton(a: f64) -> f64 {
    assert!((0.0..=1e100).contains(&a));
    if a == 0.0 {
        return 0.0;
    }
    // Normalize subnormal inputs before extracting the binary exponent.
    if a < f64::MIN_POSITIVE {
        return sqrt_newton(a * 2_f64.powi(54)) * 2_f64.powi(-27);
    }
    let exp = ((a.to_bits() >> 52) & 2047) as i32 - 1022;
    let mut x = 2_f64.powi(exp.div_euclid(2));
    for _ in 0..20 {
        let next = (x + a / x) * 0.5;
        if (next - x).abs() <= 1e-15 * next {
            return next;
        }
        x = next;
    }
    x
}

pub fn modpow(base: u64, mut exp: u64, modulus: u64) -> u64 {
    assert_ne!(modulus, 0);
    let m = u128::from(modulus);
    let mut b = u128::from(base) % m;
    let mut out = 1 % m;
    while exp != 0 {
        if exp & 1 == 1 {
            out = (out * b) % m;
        }
        b = (b * b) % m;
        exp >>= 1;
    }
    out as u64
}

pub fn misses(
    trace: impl IntoIterator<Item = usize>,
    block: usize,
    sets: usize,
    ways: usize,
) -> usize {
    assert!(block > 0 && sets > 0 && ways > 0);
    let mut cache = vec![Vec::new(); sets];
    let mut count = 0;
    for address in trace {
        let line = address / block;
        let group = &mut cache[line % sets];
        if let Some(i) = group.iter().position(|&tag| tag == line) {
            group.remove(i);
        } else {
            count += 1;
            if group.len() == ways {
                group.remove(0);
            }
        }
        group.push(line);
    }
    count
}

pub fn lane_sum(values: &[u32], width: usize) -> u32 {
    assert!(width > 0);
    let mut lanes = vec![0_u32; width];
    for (i, &x) in values.iter().enumerate() {
        let j = i % width;
        lanes[j] = lanes[j].wrapping_add(x);
    }
    lanes.into_iter().fold(0, u32::wrapping_add)
}

pub fn scalar_scan(x: &[u32]) -> Vec<u32> {
    let mut carry = 0_u32;
    x.iter()
        .map(|&v| {
            carry = carry.wrapping_add(v);
            carry
        })
        .collect()
}

pub fn lane_scan(x: &[u32], width: usize) -> Vec<u32> {
    let mut carry = 0_u32;
    let mut out = Vec::with_capacity(x.len());
    for chunk in x.chunks(width) {
        let mut local = chunk.to_vec();
        let mut delta = 1;
        while delta < local.len() {
            // Descending writes preserve all smaller indices for this stage.
            for i in (delta..local.len()).rev() {
                local[i] = local[i].wrapping_add(local[i - delta]);
            }
            delta *= 2;
        }
        out.extend(local.into_iter().map(|v| v.wrapping_add(carry)));
        carry = *out.last().unwrap();
    }
    out
}

/// Returns None if native execution is unavailable; use lane_scan as fallback.
pub fn native_scan(x: &[u32]) -> Option<Vec<u32>> {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: dispatch checks AVX2, including OS support for vector state.
        return Some(unsafe { scan_avx2(x) });
    }
    let _ = x;
    None
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn scan_avx2(x: &[u32]) -> Vec<u32> {
    use std::arch::x86_64::*;
    let mut out = vec![0; x.len()];
    let mut carry = 0_u32;
    let full = x.len() / 8 * 8;
    for i in (0..full).step_by(8) {
        // SAFETY: AVX2 was detected at dispatch. i..i+8 is in both slices,
        // and the load/store forms do not require aligned addresses.
        unsafe {
            let mut v = _mm256_loadu_si256(x.as_ptr().add(i).cast());
            v = _mm256_add_epi32(v, _mm256_slli_si256::<4>(v));
            v = _mm256_add_epi32(v, _mm256_slli_si256::<8>(v));
            let half_sums = _mm256_shuffle_epi32::<0xff>(v);
            // Zero the low half; copy the broadcast low-half sum to the high half.
            v = _mm256_add_epi32(v, _mm256_permute2x128_si256::<0x08>(half_sums, half_sums));
            v = _mm256_add_epi32(v, _mm256_set1_epi32(carry as i32));
            _mm256_storeu_si256(out.as_mut_ptr().add(i).cast(), v);
        }
        carry = out[i + 7];
    }
    for i in full..x.len() {
        carry = carry.wrapping_add(x[i]);
        out[i] = carry;
    }
    out
}

pub fn lower_bound(xs: &[i32], key: i32) -> usize {
    let (mut lo, mut hi) = (0, xs.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if xs[mid] < key {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

use modern_hardware_labs::*;

#[test]
fn dependencies_and_address() {
    assert_eq!(span(&[vec![], vec![], vec![0, 1]], &[5, 3, 2]), 7);
    assert_eq!(span(&[], &[]), 0);
    assert_eq!(effective_address(16, 3, 64), 208);
}

#[test]
fn precomputation_and_speedup() {
    assert_eq!(squares(&[0, -3, 0, 5, -3]), [0, 9, 0, 25, 9]);
    assert!((speedup(0.25, 2.0) - 8.0 / 7.0).abs() < 1e-15);
    assert_eq!(speedup(0.0, 100.0), 1.0);
}

#[test]
fn numerical_boundaries() {
    for x in [0.0_f64, 0.001, 2.0, 1e100, 1e-300, f64::from_bits(1)] {
        assert!((sqrt_newton(x) - x.sqrt()).abs() <= 1e-14 * x.sqrt());
    }
    assert_eq!(modpow(123, 0, 1), 0);
    assert_eq!(modpow(u64::MAX - 1, 2, u64::MAX), 1);
    assert_eq!(modpow(7, 13, 19), 7);
}

#[test]
fn small_cache_traces() {
    assert_eq!(misses([0, 16, 0, 16, 0, 16], 4, 4, 1), 6);
    assert_eq!(misses([0, 16, 0, 16, 0, 16], 4, 2, 2), 2);
    assert_eq!(misses([0, 4, 0, 8, 4], 4, 1, 2), 4);
}

#[test]
fn wrapping_and_tail() {
    let expected = [u32::MAX, 1, 8, 9, 12, 11, 16, 16, 17];
    assert_eq!(lane_scan(&SCAN_INPUT, 4), expected);
    assert_eq!(lane_scan(&SCAN_INPUT, 8), expected);
}

fn seeded() -> impl Iterator<Item = Vec<u32>> {
    let mut state = 0x2c4d_aa17_u32;
    (0..128).map(move |n| {
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                state
            })
            .collect()
    })
}

#[test]
fn lanes_match_scalar() {
    for x in seeded() {
        let want = scalar_scan(&x);
        for width in [2, 4, 8, 16] {
            assert_eq!(lane_scan(&x, width), want);
            assert_eq!(lane_sum(&x, width), want.last().copied().unwrap_or(0));
        }
    }
}

#[test]
fn avx2_matches_scalar_when_supported() {
    if native_scan(&[]).is_none() {
        eprintln!("Native AVX2 checks skipped on this host.");
        return;
    }
    for x in seeded() {
        assert_eq!(native_scan(&x).unwrap(), scalar_scan(&x));
        if !x.is_empty() {
            assert_eq!(native_scan(&x[1..]).unwrap(), scalar_scan(&x[1..]));
        }
    }
}

#[test]
fn verify_insertion_point() {
    for xs in [&[][..], &[1, 3, 3, 7], &[-9, -8, 0, 0, 0]] {
        for k in -10..10 {
            let i = lower_bound(xs, k);
            assert!(xs[..i].iter().all(|&x| x < k));
            assert!(xs[i..].iter().all(|&x| x >= k));
        }
    }
}

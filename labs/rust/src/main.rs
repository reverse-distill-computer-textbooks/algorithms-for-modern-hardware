use modern_hardware_labs::*;

fn joined(x: impl IntoIterator<Item = impl ToString>) -> String {
    x.into_iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn demo(n: usize) -> String {
    match n {
        1 | 3 => {
            let chain: Vec<_> = (0..16)
                .map(|i| if i == 0 { vec![] } else { vec![i - 1] })
                .collect();
            let four: Vec<_> = (0..16)
                .map(|i| if i < 4 { vec![] } else { vec![i - 4] })
                .collect();
            joined([
                if n == 1 {
                    four.len()
                } else {
                    span(&chain, &[1; 16])
                },
                span(&four, &[1; 16]),
            ])
        }
        2 => effective_address(1000, 6, 4).to_string(),
        4 => joined(squares(&[3, 5, 7])),
        5 => ((speedup(0.1, 2.0) * 1000.0).round() as u32).to_string(),
        6 => format!("{:.6}", sqrt_newton(2.0)),
        7 => modpow(7, 13, 19).to_string(),
        8 => joined([
            misses(0..8, 4, 1, 1),
            misses([0, 4, 1, 5, 2, 6, 3, 7], 4, 1, 1),
        ]),
        9 => joined([
            misses([0, 16, 0, 16, 0, 16], 4, 4, 1),
            misses([0, 16, 0, 16, 0, 16], 4, 1, 4),
        ]),
        10 => lane_sum(&(1..=8).collect::<Vec<_>>(), 3).to_string(),
        11 => {
            let x = lane_scan(&SCAN_INPUT, 4);
            assert_eq!(x, scalar_scan(&SCAN_INPUT));
            joined(x)
        }
        12 => joined([lower_bound(&[1, 3, 3, 7], 3), lower_bound(&[1, 3, 3, 7], 9)]),
        _ => panic!("chapter must be between 1 and 12"),
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.as_slice() == ["--avx2"] {
        match native_scan(&SCAN_INPUT) {
            Some(x) => {
                assert_eq!(x, scalar_scan(&SCAN_INPUT));
                println!("AVX2: {}", joined(x));
            }
            None => {
                println!("AVX2 unavailable");
                std::process::exit(77);
            }
        }
        return;
    }
    let chapters: Vec<usize> = if args.is_empty() {
        (1..=12).collect()
    } else {
        args.iter()
            .map(|x| x.parse().expect("chapter number"))
            .collect()
    };
    for n in chapters {
        println!("{n:02} {}", demo(n));
    }
}

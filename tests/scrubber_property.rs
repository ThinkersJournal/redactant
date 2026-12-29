// SPDX-License-Identifier: MIT OR Apache-2.0
//! `Scrubber::clean` against a reference that marks every match and merges the intervals by hand, over random secrets and
//! texts from a small alphabet, so that matches overlap, touch and nest often. A failure prints the seed, which `case`
//! turns back into the same input.

use redactant::{MIN_SECRET_LEN, PLACEHOLDER, Scrubber, Secret};

/// No character here changes under `Debug`, so a secret has one form to look for.
const ALPHABET: [char; 3] = ['a', 'b', 'é'];
const CASES: u64 = 20_000;

/// xorshift64: enough spread for test input, and no dependency.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn word(&mut self, min: usize, max: usize) -> String {
        let n = min + self.below(max - min + 1);
        (0..n)
            .map(|_| ALPHABET[self.below(ALPHABET.len())])
            .collect()
    }
}

/// Every occurrence of every secret as a byte interval; overlapping or touching intervals become one placeholder.
fn reference(secrets: &[String], text: &str) -> String {
    let mut found: Vec<(usize, usize)> = Vec::new();
    for s in secrets {
        for (start, _) in text.char_indices() {
            if text[start..].starts_with(s.as_str()) {
                found.push((start, start + s.len()));
            }
        }
    }
    found.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (start, end) in found {
        match merged.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    let mut out = String::new();
    let mut at = 0;
    for (start, end) in merged {
        out.push_str(&text[at..start]);
        out.push_str(PLACEHOLDER);
        at = end;
    }
    out.push_str(&text[at..]);
    out
}

fn case(seed: u64) {
    // An odd multiplier keeps every seed's state non-zero.
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let secrets: Vec<String> = (0..1 + rng.below(4))
        .map(|_| rng.word(MIN_SECRET_LEN, MIN_SECRET_LEN + 4))
        .collect();
    let mut scrubber = Scrubber::new();
    for s in &secrets {
        scrubber
            .register(&Secret::new(s.clone()))
            .expect("a usable secret");
    }
    // Random filler and whole secrets, so that matches are common.
    let mut text = String::new();
    for _ in 0..rng.below(8) {
        if rng.below(2) == 0 {
            text.push_str(&secrets[rng.below(secrets.len())]);
        } else {
            text.push_str(&rng.word(0, 5));
        }
    }
    assert_eq!(
        scrubber.clean(&text),
        reference(&secrets, &text),
        "seed={seed} secrets={secrets:?} text={text:?}"
    );
}

#[test]
fn clean_matches_the_interval_union() {
    (0..CASES).for_each(case);
}

#[test]
fn the_reference_merges_what_it_should() {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(
        reference(&s(&["aaab", "abbb"]), "x aaabbb y"),
        "x <redacted> y"
    );
    assert_eq!(
        reference(&s(&["aaaa"]), "aaaaaaaa b aaaa"),
        "<redacted> b <redacted>"
    );
}

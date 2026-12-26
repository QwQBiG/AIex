//! Separate fixed-size hex encoding from the cost of hashing in-memory data.

use std::fmt::Write as _;
use std::hint::black_box;

use bases::Base16Lower;
use ring::digest::{SHA256, SHA256_OUTPUT_LEN, digest};

const HEX_LEN: usize = SHA256_OUTPUT_LEN * 2;

fn per_byte(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn preallocated(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(HEX_LEN);
    for byte in bytes {
        write!(hex, "{byte:02x}").expect("writing to a String cannot fail");
    }
    hex
}

fn stack<'a>(bytes: &[u8], output: &'a mut [u8; HEX_LEN]) -> &'a str {
    Base16Lower::encode_into(bytes, output).expect("buffer fits the SHA256 digest")
}

fn check(bytes: &[u8]) {
    let expected = per_byte(bytes);
    assert_eq!(preallocated(bytes), expected);
    assert_eq!(Base16Lower::encode(bytes), expected);
    assert_eq!(stack(bytes, &mut [0; HEX_LEN]), expected);
}

pub(super) fn run() {
    let sample = digest(&SHA256, b"hex encoding");
    let bytes = sample.as_ref();
    check(bytes);
    super::compare(
        "hex_32b",
        &mut [
            ("format", &mut || {
                black_box(per_byte(black_box(bytes)));
            }),
            ("write", &mut || {
                black_box(preallocated(black_box(bytes)));
            }),
            ("bases", &mut || {
                black_box(Base16Lower::encode(black_box(bytes)));
            }),
            ("bases_stack", &mut || {
                black_box(stack(black_box(bytes), &mut [0; HEX_LEN]));
            }),
        ],
    );

    for (name, size) in [
        ("sha256_hex_64b", 64),
        ("sha256_hex_64kib", 64 * 1024),
        ("sha256_hex_1mib", 1024 * 1024),
    ] {
        let payload = vec![0x5a; size];
        check(digest(&SHA256, &payload).as_ref());
        let hash = || digest(&SHA256, black_box(payload.as_slice()));
        super::compare(
            name,
            &mut [
                ("format", &mut || {
                    black_box(per_byte(hash().as_ref()));
                }),
                ("bases", &mut || {
                    black_box(Base16Lower::encode(hash().as_ref()));
                }),
                ("bases_stack", &mut || {
                    black_box(stack(hash().as_ref(), &mut [0; HEX_LEN]));
                }),
            ],
        );
    }
}

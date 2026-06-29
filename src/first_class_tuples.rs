pub const REFERENCE_3_TUPLE: &[(&str, &str, &str)] = &[
    ("foo", "oof", "ofo"),
    ("bar", "rab", "arb"),
    ("baz", "zab", "abz"),
    ("qux", "xuq", "uqx"),
];

pub const REFERENCE_2_TUPLE: &[(&str, &str)] = &[
    ("foo", "oof"),
    ("bar", "rab"),
    ("baz", "zab"),
    ("qux", "xuq"),
];

pub const REFERENCE_1_TUPLE: &[(&str,)] = &[
    ("foo",),
    ("bar",),
    ("baz",),
    ("qux",),
    ("oof",),
    ("rab",),
    ("zab",),
    ("xuq",),
];

pub const REFERENCE_SLICE: &[&str] = &["foo", "bar", "baz", "qux", "oof", "rab", "zab", "xuq"];

pub mod by_fn;
pub mod by_impl;

#[macro_use]
pub mod by_macro;

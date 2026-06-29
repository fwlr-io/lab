///  `thru!(X::Y::foo, Z::bar, &random_fn)`
///
/// expands to a closure like
///
///  `|t|
///     (X::Y::foo(t.0), Z::bar(t.1), random_fn(&t.2))
///   `
macro_rules! thru {
        ($(
            $(& $([$($_:tt)* $b:tt])?)?
            $p:path
        ),+)  => {
            |t| (
                $(
                    $p(
                        $($($b)? &)?
                        t.${index()}
                    )
                ),+
            )
        };
    }

fn _demonstrate() {
    let _3tuple_macro_into_owned: Vec<(String, String, String)> = super::REFERENCE_3_TUPLE
        .into_iter()
        .map(thru!(Into::into, Into::into, Into::into))
        .collect();
    let _3tuple_macro_to_variety: Vec<_> = _3tuple_macro_into_owned
        .into_iter()
        .map(thru! {&str::to_uppercase, &String::capacity, String::into_bytes})
        .collect();

    let _2tuple_macro_into_owned: Vec<(String, String)> = super::REFERENCE_2_TUPLE
        .into_iter()
        .map(thru!(Into::into, Into::into))
        .collect();
    let _2tuple_macro_to_variety: Vec<_> = _2tuple_macro_into_owned
        .clone()
        .into_iter()
        .map(thru!(String::into_bytes, _arbitrary_op))
        .collect();
}
fn _arbitrary_op(s: String) -> f64 {
    s.char_indices()
        .fold(0.0f64, |acc, (i, c)| acc + ((c as u32 as f64) / i as f64))
}

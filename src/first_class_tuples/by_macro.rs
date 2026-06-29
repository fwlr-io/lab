use paste::paste;

/// Using the macro like so:
///
///     thru!(Bar::foo, &some_fn, *other_fn, &*baz)
///
/// will expand to a closure like so:
///
///     |(v0, v1, v2, v3)| {
///         ( Bar::foo(v0), some_fn(&v1), other_fn(*v2), baz(&*v3) )
///     }
///
macro_rules! thru {
            ($(
                $(& $([$($_b:tt)* $brw:tt])?)*
                $(* $([$($_s:tt)* $drf:tt])?)*
                $p:path
            ),+)  => {
                paste! {
                    |(
                        $(
                            ${ignore($p)}
                            [<v ${index()}>]
                        ),+
                    )| (
                        $(
                            $p(
                                $($($brw)? &)*
                                $($($drf)? *)*
                                [<v ${index()}>]
                            )
                        ),+
                    )
                }
            };
        }

fn _demonstrate() {
    let _3tuple_macro_into_owned: Vec<(String, String, String)> = super::REFERENCE_3_TUPLE
        .to_vec()
        .into_iter()
        .map(thru!(Into::into, Into::into, Into::into))
        .collect();
    let _3tuple_macro_into_owned: Vec<(String, String, String)> = super::REFERENCE_3_TUPLE
        .into_iter()
        .map(thru!(*Into::into, *Into::into, *Into::into))
        .collect();
    let _3tuple_macro_to_variety: Vec<(String, usize, Vec<u8>)> = _3tuple_macro_into_owned
        .into_iter()
        .map(thru! {&str::to_uppercase, &String::capacity, String::into_bytes})
        .collect();

    let _2tuple_macro_into_owned: Vec<(String, String)> = super::REFERENCE_2_TUPLE
        .to_vec()
        .into_iter()
        .map(thru!(Into::into, Into::into))
        .collect();
    let _2tuple_macro_to_variety: Vec<(Vec<u8>, f64)> = _2tuple_macro_into_owned
        .into_iter()
        .map(thru!(String::into_bytes, _arbitrary_op))
        .collect();
}
fn _arbitrary_op(s: String) -> f64 {
    s.char_indices()
        .fold(0.0f64, |acc, (i, c)| acc + ((c as u32 as f64) / i as f64))
}

/// The O.G.
///
///  `thru!(X::Y::foo, &Z::bar, *random_fn)`
///
/// expands to a closure like
///
///  `|t|
///     (X::Y::foo(t.0), Z::bar(&t.1), random_fn(*t.2))
///   `
macro_rules! _thru_tuple_field {
        ($(
            $(& $([$($_:tt)* $brw:tt])?)?
            $(* $([$($__:tt)* $drf:tt])?)?
            $p:path
        ),+)  => {
            |t| (
                $(
                    $p(
                        $($($brw)? &)?
                        $($($drf)? &)?
                        t.${index()}
                    )
                ),+
            )
        };
    }

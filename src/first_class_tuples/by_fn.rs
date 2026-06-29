pub fn spread_3<A, B, C, T, U, V>(
    (af, bf, cf): &(impl Fn(A) -> T, impl Fn(B) -> U, impl Fn(C) -> V),
) -> impl Fn((A, B, C)) -> (T, U, V) {
    |(ap, bp, cp): (A, B, C)| -> (T, U, V) { (af(ap), bf(bp), cf(cp)) }
}

pub fn spread_3_mut<A, B, C, T, U, V>(
    (mut af, mut bf, mut cf): (impl FnMut(A) -> T, impl FnMut(B) -> U, impl FnMut(C) -> V),
) -> impl FnMut((A, B, C)) -> (T, U, V) {
    move |(ap, bp, cp): (A, B, C)| -> (T, U, V) { (af(ap), bf(bp), cf(cp)) }
}

pub fn spread_2<A, Ap, Ar, B, Bp, Br>((af, bf): &(A, B)) -> impl Fn((Ap, Bp)) -> (Ar, Br)
where
    A: Fn(Ap) -> Ar + 'static,
    B: Fn(Bp) -> Br + 'static,
{
    |(ap, bp): (Ap, Bp)| -> (Ar, Br) { (af(ap), bf(bp)) }
}

pub fn spread_2_mut<A, Ap, Ar, B, Bp, Br>(
    (mut af, mut bf): (A, B),
) -> impl FnMut((Ap, Bp)) -> (Ar, Br)
where
    A: FnMut(Ap) -> Ar,
    B: FnMut(Bp) -> Br,
{
    move |(ap, bp): (Ap, Bp)| -> (Ar, Br) { (af(ap), bf(bp)) }
}

pub fn spread_2_once<A, Ap, Ar, B, Bp, Br>((af, bf): (A, B)) -> impl FnOnce((Ap, Bp)) -> (Ar, Br)
where
    A: FnOnce(Ap) -> Ar,
    B: FnOnce(Bp) -> Br,
{
    |(ap, bp): (Ap, Bp)| -> (Ar, Br) { (af(ap), bf(bp)) }
}

fn _demonstrate() {
    use super::{REFERENCE_2_TUPLE, REFERENCE_3_TUPLE};

    let verbose_vec_3tuple_owned: Vec<(String, String, String)> = REFERENCE_3_TUPLE
        .to_vec()
        .into_iter()
        .map(|(a, b, c)| [a.into(), b.into(), c.into()].into())
        .collect();
    let _func_vec_3tuple_owned: Vec<(String, String, String)> = REFERENCE_3_TUPLE
        .to_vec()
        .into_iter()
        .map(spread_3(&(str::to_string, str::to_string, str::to_string)))
        .collect();

    let _verbose_vec_3tuple_variety: Vec<_> = verbose_vec_3tuple_owned
        .clone()
        .into_iter()
        .map(|(a, b, c)| (a.to_uppercase(), b.capacity(), c.into_bytes()))
        .collect();

    let _func_vec_3tuple_variety: Vec<_> = verbose_vec_3tuple_owned
        .clone()
        .into_iter()
        .map(spread_3_mut((
            |s: String| str::to_uppercase(&*s),
            |s: String| String::capacity(&s),
            |s: String| String::into_bytes(s.into()),
        )))
        .collect();

    let _verbose_vec_2tuple: Vec<_> = REFERENCE_2_TUPLE
        .into_iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    let _func_vec_2tuple: Vec<(String, String)> = REFERENCE_2_TUPLE
        .to_vec()
        .into_iter()
        .map(spread_2(&(Into::into, Into::into)))
        .collect();

    let vec_1tuple_ref: Vec<_> = REFERENCE_2_TUPLE
        .to_vec()
        .into_iter()
        .map(|(a, _)| a)
        .collect();

    let _vec_1tuple_o: Vec<String> = vec_1tuple_ref.clone().into_iter().map(Into::into).collect();
}

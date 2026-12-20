//! Clang's vector extensions: what a `T __attribute__((vector_size(..)))` or `ext_vector_type` can do, besides the operators that `Vector` has.
//!
//! A vector lies in memory as an array of its lanes does, aligned to its size. Its lanes are `i64` where C++ has `long`.
//! A vector of N `bool` is a number whose lowest N bits are the lanes, as it is in C++'s memory.
//! What C++ leaves undefined for a lane has some value here: integers wrap, and a shift takes its amount modulo the width.
//! `__builtin_shufflevector` is `a.shuffle(b, [0, 9, ..])` or `a.swizzle([3, 2, ..])`. Rattle makes one instruction of it only if the list has literals.

pub use crate::lanes::*;

/// Functions by clang's names for them, without `__builtin_` and `elementwise_`.
macro_rules! functions {
    ($($(#[$doc:meta])* $name:ident($($a:ident: $A:ty),*) -> $R:ty where $Trait:ident = $body:expr;)*) => { $(
        $(#[$doc])*
        #[inline(always)]
        pub fn $name<V: $Trait>($($a: $A),*) -> $R {
            $body
        }
    )* };
}

functions! {
    /// A comparison gives -1 for true and 0 for false in each lane.
    eq(a: V, b: V) -> V::Truth where Numbers = a.eq(b);
    ne(a: V, b: V) -> V::Truth where Numbers = a.ne(b);
    lt(a: V, b: V) -> V::Truth where Numbers = a.lt(b);
    le(a: V, b: V) -> V::Truth where Numbers = a.le(b);
    gt(a: V, b: V) -> V::Truth where Numbers = b.lt(a);
    ge(a: V, b: V) -> V::Truth where Numbers = b.le(a);
    /// `mask ? a : b`: the lanes of `a` where the mask isn't zero.
    select(mask: V::Truth, a: V, b: V) -> V where Numbers = V::select(mask, a, b);
    /// A bit for each lane that isn't zero: the conversion to a vector of `bool`.
    bits(v: V) -> u64 where Numbers = v.bits();
    /// The top bit of each lane. For the result of a comparison that is what `bits` gives, with one instruction less.
    movemask(v: V) -> u64 where Truths = v.movemask();

    min(a: V, b: V) -> V where Numbers = a.min(b);
    max(a: V, b: V) -> V where Numbers = a.max(b);
    abs(v: V) -> V where Numbers = v.abs();
    /// `-v`, which `Vector` only has as an operator if its lanes are signed.
    neg(v: V) -> V where Numbers = v.neg();
    add_sat(a: V, b: V) -> V where Integers = a.add_sat(b);
    sub_sat(a: V, b: V) -> V where Integers = a.sub_sat(b);

    reduce_add(v: V) -> V::Lane where Integers = v.sum();
    reduce_mul(v: V) -> V::Lane where Integers = v.product();
    reduce_min(v: V) -> V::Lane where Integers = v.least();
    reduce_max(v: V) -> V::Lane where Integers = v.greatest();
    reduce_and(v: V) -> V::Lane where Integers = v.all_ones();
    reduce_or(v: V) -> V::Lane where Integers = v.any_ones();
    reduce_xor(v: V) -> V::Lane where Integers = v.odd_ones();
}

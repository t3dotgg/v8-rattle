// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-hash.h
// What libv8.so has in another form than src/compiler/turboshaft/fast_hash.rs, or alone.

use super::*;

impl<T: Copy> FastHashTuple<T> {
    #[inline]
    pub unsafe fn call_tuple_7<U: Copy>(self, v: *const T) -> usize
    where
        *const U: HashValueWithP,
        *const T: GetOperation<*const U, U>,
    {
        self.impl_tuple_0_5::<U>(v, rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn impl_tuple_0_5<U: Copy>(self, v: *const T, p2: integer_sequence_1) -> usize
    where
        *const U: HashValueWithP,
        *const T: GetOperation<*const U, U>,
    {
        fast_hash_combine_with_v_2::<U>(<*const T as GetOperation<*const U, U>>::get(v))
    }
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_tuple_10<T: Copy, U: Copy>(v: *const T) -> usize
where
    *const U: HashValueWithP,
    *const T: GetOperation<*const U, U>,
{
    fast_hash_combine_with_acc(fast_hash_combine(), rt::zeroed::<FastHashTuple<T>>().call_tuple_7::<U>(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_op_index_vector_tuple_8<Ts0: Copy, T: Copy>(
    v: *const ConstVector<OpIndex>,
    vs: *const Ts0,
) -> usize
where
    *const T: HashValueWithP,
    *const Ts0: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_tuple_10::<Ts0, T>(vs),
        rt::zeroed!(FastHashVector<ConstVector<OpIndex>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_with_v_opcode_tuple_2<Ts1: Copy, T: Copy>(
    v: *const Opcode,
    vs: *const ConstVector<OpIndex>,
    vs_2: *const Ts1,
) -> usize
where
    *const T: HashValueWithP,
    *const Ts1: GetOperation<*const T, T>,
{
    fast_hash_combine_with_acc(
        fast_hash_combine_with_v_op_index_vector_tuple_8::<Ts1, T>(vs, vs_2),
        rt::zeroed!(fast_hash<Opcode>).call_opcode(*v),
    )
}

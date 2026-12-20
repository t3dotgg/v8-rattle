// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-utils.h
// What libv8.so has in another form than src/base/template_utils.rs, or alone.

use super::*;
use crate::lib::tuple::{TupleInputMoveSmi, TupleNativeContextRegister, TupleRegisterRef, __tuple_leaf};

#[inline]
pub unsafe fn tuple_slice_impl_2__2<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
    p2: integer_sequence_2<usize>,
) -> V
where
    V: NewWithValueAndRegister<T, U, *mut T, *mut U>,
{
    <V as NewWithValueAndRegister<T, U, *mut T, *mut U>>::new(*get_copy_0(tpl), *get_copy_1(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_<T: Copy, U: Copy, V: Copy>(
    tpl: *const tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
    p2: integer_sequence_1,
) -> V
where
    V: NewWithValue<U, *mut U>,
{
    <V as NewWithValue<U, *mut U>>::new(*get_copy_1(tpl))
}

impl<V: Copy, T: Copy, U: Copy> TupleSliceImplNativeContext<V, 0>
    for *const tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>
where
    V: NewWithValueAndRegister<T, U, *mut T, *mut U>,
{
    #[inline(always)]
    unsafe fn tuple_slice_impl(tpl: Self, p2: integer_sequence_2<usize>) -> V {
        tuple_slice_impl_2__2::<T, U, V>(tpl, p2)
    }
}

#[inline]
pub unsafe fn tuple_drop_1_move_2<T: Copy, U: Copy, V: Copy>(
    tpl: *mut tuple_2<*mut T, *mut U, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut U>>,
) -> V
where
    V: NewWithValue<U, *mut U>,
{
    tuple_slice_impl_1_(tpl, rt::zeroed!(integer_sequence_1))
}

rt::forward!(*mut TupleRegisterRef as TupleDrop<TupleRegisterRegister, 0>: tuple_drop(tpl: Self) -> TupleRegisterRegister = tuple_drop::<0, TupleRegisterRef, TupleRegisterRegister>);

rt::forward!(*mut TupleInputMoveSmi as TupleDrop<TupleInputSmi, 0>: tuple_drop(tpl: Self) -> TupleInputSmi = tuple_drop::<0, TupleInputMoveSmi, TupleInputSmi>);

rt::forward!(*mut TupleNativeContextRegister as TupleDrop<TupleRegister, 1>: tuple_drop(tpl: Self) -> TupleRegister = tuple_drop_1_move_2::<Handle<NativeContext>, Register, TupleRegister>);

impl<T: Copy> TupleDrop<TupleInput, 1>
    for *mut tuple_2<*mut T, *mut Input, __tuple_leaf<0, *mut T>, __tuple_leaf<1, *mut Input>>
{
    #[inline(always)]
    unsafe fn tuple_drop(tpl: Self) -> TupleInput { tuple_drop_1_move_2::<T, Input, TupleInput>(tpl) }
}

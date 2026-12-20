//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/integral_constant.h, third_party/libc++/src/include/__type_traits/invoke.h, third_party/libc++/src/include/__type_traits/is_same.h, third_party/libc++/src/include/__type_traits/make_transparent.h, third_party/libc++/src/include/__type_traits/make_unsigned.h, third_party/libc++/src/include/__type_traits/type_list.h
// What libv8.so has in another form than lib/type_traits.rs, or alone.

use super::*;
use crate::lib::algorithm::FindGenericClosureFnPtr;

pub trait CallWith3Args<
    T,
    U,
    V,
    W,
    _Args0,
    _Args1,
    _Args2,
    const N: u8,
    const M: u8,
    const K: u8,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
    X,
>: Sized
{
    unsafe fn call(this: *const Self, __args: T, __args_2: U, __args_3: V) -> W;
}

pub trait CallWithInner<T, U, inner_auto0, V>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, inner: U);
}

#[inline]
pub unsafe fn __invoke<T: Copy, U: Copy, V: Copy, const N: i32, W: Copy, const M: i32, const K: usize>(
    __args: *mut T,
    __args_2: U,
) where
    T: CallWithAlt<U, V, N, W, M, K>,
{
    <T as CallWithAlt<U, V, N, W, M, K>>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_7<
    _Args0: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    const N: u8,
    const M: u8,
    const K: u8,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
    T2: Copy,
>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
    __args_4: V,
) -> W
where
    _Args0: CallWith3Args<T, U, V, W, X, Y, Z, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, T2>,
{
    <_Args0 as CallWith3Args<T, U, V, W, X, Y, Z, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, T2>>::call(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_move_7<T: Copy, _Args0: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut T,
    __args: *mut _Args0,
    __args_2: U,
) where
    _Args0: CallWithInner<T, U, V, W>,
{
    <_Args0 as CallWithInner<T, U, V, W>>::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_find_generic_closure_fn(
    __args: *mut FindGenericClosureFnPtr,
    __args_2: Option<unsafe extern "C" fn(*mut Isolate)>,
) -> bool {
    FindGenericClosureFnPtr::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_identity_fn(
    __args: __identity,
    __args_2: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    __args.call_fn(__args_2)
}

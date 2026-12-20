// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googlemock/include/gmock/internal/gmock-internal-utils.h
// What libv8.so has in another form than third_party/googletest/src/googlemock/include/gmock/internal/gmock_internal_utils.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

pub unsafe fn apply_impl<T: Copy>(
    f: *const function_2<__policy_func<unsafe fn(*const __policy_storage) -> T>>,
    args: tuple_0,
    p3: integer_sequence_0<usize>,
) -> T {
    function_2::call(f)
}

pub unsafe fn apply_impl_tuple<Tuple: Copy, T: Copy>(
    f: *const function<__policy_func<unsafe fn(*const __policy_storage, T)>>,
    args: *mut Tuple,
    p3: integer_sequence_1,
) where
    *mut Tuple: Get<T>,
{
    function::call_2(f, *<*mut Tuple as Get<T>>::get(args));
}

pub unsafe fn apply_tuple_4<T: Copy>(
    f: *const function_2<__policy_func<unsafe fn(*const __policy_storage) -> T>>,
    args: tuple_0,
) -> T {
    apply_impl(f, args, rt::zeroed!(integer_sequence_0<usize>))
}

pub unsafe fn apply_isolate<Tuple: Copy, T: Copy, U: Copy>(
    f: *const function_4<__policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>>,
    args: *mut Tuple,
) -> U
where
    *const function_4<__policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>>: ApplyImpl_2<Tuple, U>,
{
    <*const function_4<__policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>> as ApplyImpl_2<
        Tuple,
        U,
    >>::apply_impl(f, args, rt::zeroed!(integer_sequence_2<usize>))
}

pub unsafe fn apply_tuple<Tuple: Copy, T: Copy>(
    f: *const function<__policy_func<unsafe fn(*const __policy_storage, T)>>,
    args: *mut Tuple,
) where
    *mut Tuple: Get<T>,
{
    apply_impl_tuple(f, args, rt::zeroed!(integer_sequence_1));
}

pub unsafe fn apply_tuple_2<Tuple: Copy, T: Copy, U: Copy>(
    f: *const function_5<__policy_func<unsafe fn(*const __policy_storage, *mut T, U)>>,
    args: *mut Tuple,
) where
    *const function_5<__policy_func<unsafe fn(*const __policy_storage, *mut T, U)>>: ApplyImplIdleTask<Tuple>,
{
    <*const function_5<__policy_func<unsafe fn(*const __policy_storage, *mut T, U)>> as ApplyImplIdleTask<Tuple>>::apply_impl(f, args, rt::zeroed!(integer_sequence_2<usize>));
}

impl<Tuple: Copy, U: Copy, T: Copy> ApplyIsolate<Tuple, U>
    for *const function_4<__policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>>
where
    Self: ApplyImpl_2<Tuple, U>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut Tuple) -> U { apply_isolate::<Tuple, T, U>(f, args) }
}

impl<Tuple: Copy, T: Copy> Apply<Tuple> for *const function<__policy_func<unsafe fn(*const __policy_storage, T)>>
where
    *mut Tuple: Get<T>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut Tuple) { apply_tuple::<Tuple, T>(f, args) }
}

impl<Tuple: Copy, T: Copy, U: Copy> Apply<Tuple>
    for *const function_5<__policy_func<unsafe fn(*const __policy_storage, *mut T, U)>>
where
    Self: ApplyImplIdleTask<Tuple>,
{
    #[inline(always)]
    unsafe fn apply(f: Self, args: *mut Tuple) { apply_tuple_2::<Tuple, T, U>(f, args) }
}

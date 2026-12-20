//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/mutex.h, third_party/libc++/src/include/__mutex/once_flag.h
// What libv8.so has in another form than lib/mutex.rs, or alone.

use super::*;

pub unsafe fn __call_once_proxy_scopes_closure<T: Copy>(__vp: *mut rt::c_void)
where
    T: Call_2,
{
    let p = __vp as *mut __call_once_param<tuple_1_2<*mut T>>;
    __call_once_param::<tuple_1_2<*mut T>>::call(p);
}

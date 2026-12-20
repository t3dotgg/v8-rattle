//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/exceptions.h

use crate::imports::{std__ctor, std__dtor_15e62};
use crate::lib::__exception::exception::exception;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_alloc {
    pub base: exception,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_array_new_length {
    pub base: bad_alloc,
}

impl rt::Destroy for bad_array_new_length {
    #[inline(always)]
    unsafe fn destroy(this: *mut bad_array_new_length) { std__dtor_15e62(this) }
}

#[inline]
pub unsafe fn __throw_bad_array_new_length() {
    let thrown_1 = rt::exception::<bad_array_new_length>();
    std__ctor(thrown_1);
    rt::throw(
        thrown_1,
        &[rt::Kind(c"St20bad_array_new_length", 0), rt::Kind(c"St9bad_alloc", 0), rt::Kind(c"St9exception", 0)],
    );
    return rt::nothing();
}

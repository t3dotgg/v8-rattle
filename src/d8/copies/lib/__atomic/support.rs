//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support.h

pub mod c11;

use crate::src::d8::copies::lib::__atomic::support::c11::__cxx_atomic_base_impl_State;
use crate::src::d8::d8::Worker_State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_State {
    pub base: __cxx_atomic_base_impl_State,
}

impl __cxx_atomic_impl_State {
    #[inline]
    pub unsafe fn new(__value: Worker_State) -> Self { Self { base: __cxx_atomic_base_impl_State::new(__value) } }
}

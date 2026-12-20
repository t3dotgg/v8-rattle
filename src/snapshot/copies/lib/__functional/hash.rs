//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/hash.h

use crate::src::copies::lib::__functional::hash::{__hash_impl_u16, hash_u16};
use crate::src::roots::roots::RootIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_RootIndex {
    pub _empty: u8,
}

impl __hash_impl_RootIndex {
    #[inline]
    pub unsafe fn call(self, __v: RootIndex) -> usize {
        (*(&mut rt::zeroed!(hash_u16) as *mut hash_u16 as *const __hash_impl_u16)).call(__v)
    }
}

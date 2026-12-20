// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/size.h

use crate::lib::array::array_0_2;
use crate::lib::iterator::{__wrap_iter, back_insert_iterator, reverse_iterator};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects::Object;
use crate::test_::shared::copies::lib::format::__output_buffer;

impl back_insert_iterator<__output_buffer> {
    #[inline]
    pub unsafe fn __get_container(self) -> *mut __output_buffer { self.container }
}

impl reverse_iterator<__wrap_iter<*mut i8>> {
    #[inline]
    pub unsafe fn sub(self, __n: isize) -> Self { Self::new(self.current.add(__n)) }
}

#[inline]
pub unsafe fn size(__c: array_0_2<DirectHandle<Object>>) -> usize { __c.size() }

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h
// What libv8.so has in another form than src/copies/lib/vector.rs, or alone.

use super::*;
use crate::lib::memory::__allocation_result;
use crate::lib::vector::VectorFn_4;

impl rt::Destroy for VectorFn_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFn_4) { VectorFn_4::destroy(&*this) }
}

impl VectorBool {
    ///  Allocate space for __n objects
    ///  throws length_error if __n > max_size()
    ///  throws (probably bad_alloc) if memory run out
    ///  Precondition:  __begin_ == __end_ == __cap_ == nullptr
    ///  Precondition:  __n > 0
    ///  Postcondition:  capacity() >= __n
    ///  Postcondition:  size() == 0
    #[inline]
    pub unsafe fn __vallocate(&self, __n: usize) {
        if __n > self.max_size() {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_mut::<usize, __allocation_result<Ptr<usize>>>(
            self.__begin.p().cast(),
            Self::__external_cap_to_internal(__n),
        );
        self.m().__begin = allocation.ptr;
        self.m().__size = 0;
        self.m().__cap = allocation.count;
    }
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h
// What libv8.so has in another form than src/copies/lib/vector.rs, or alone.

use super::*;
use crate::lib::memory::__allocation_result;
use crate::lib::tuple::TupleFlagPtr;
use crate::lib::vector::VectorFn_4;

impl vector<string, allocator<string>> {
    #[inline]
    pub unsafe fn pop_back_string(this: *mut Self) {
        rt::check!(!Self::empty_string(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<string>>::destroy::<_, (), 0>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1),
        );
        __vector_layout::__change_size(&raw mut (*this).__layout, -1);
    }
}

impl rt::Destroy for vector<TupleFlagPtr, allocator<TupleFlagPtr>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleFlagPtr, allocator<TupleFlagPtr>>) { vector::destroy(this) }
}

impl rt::Destroy for VectorFn_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFn_4) { VectorFn_4::destroy(this) }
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
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_mut::<_, __allocation_result<*mut usize>, _>(
            &raw mut (*this).__begin as *mut allocator<usize>,
            Self::__external_cap_to_internal(__n),
        );
        (*this).__begin = allocation.ptr;
        (*this).__size = 0;
        (*this).__cap = allocation.count;
    }
}

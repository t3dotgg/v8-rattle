// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::span::span_i8;
use crate::src::builtins::copies::lib::__memory::pointer_traits::to_address_DescriptorIndexNameValue;
use crate::src::builtins::copies::lib::array::array_i8_1024;
use crate::src::codegen::code_stub_assembler::PrototypeCheckAssembler_DescriptorIndexNameValue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_DescriptorIndexNameValue {
    pub __data_: *mut PrototypeCheckAssembler_DescriptorIndexNameValue,
    pub __size_: usize,
}

impl span_DescriptorIndexNameValue {
    #[inline]
    pub unsafe fn new_DescriptorIndexNameValue_ptr(
        __first: *mut PrototypeCheckAssembler_DescriptorIndexNameValue,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: to_address_DescriptorIndexNameValue(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_DescriptorIndexNameValue(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_i8 {
    #[inline]
    pub unsafe fn new_i8_1024(__arr: *mut array_i8_1024) -> Self {
        Self { __data_: array_i8_1024::data(__arr), __size_: 1024 }
    }
}

impl span_DescriptorIndexNameValue {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }

    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut PrototypeCheckAssembler_DescriptorIndexNameValue {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

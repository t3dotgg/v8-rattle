// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/initializer_list

use crate::test_::common::copies::lib::__utility::pair::pair_WasmValue_WasmValue;
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::test_::common::copies::src::heap::base::basic_slot_set::BasicSlotSet_8_EmptyBucketMode;
use crate::test_::inspector::task_runner::TaskRunner;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_EmptyBucketMode {
    pub __begin_: *const BasicSlotSet_8_EmptyBucketMode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_WasmValue_WasmValue {
    pub __begin_: *const pair_WasmValue_WasmValue,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_variant_WasmValue_PrintSymbol {
    pub __begin_: *const variant_WasmValue_PrintSymbol,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_TaskRunner_ptr {
    pub __begin_: *const *mut TaskRunner,
    pub __size_: usize,
}

impl initializer_list_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_TaskRunner_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_EmptyBucketMode {
    #[inline]
    pub unsafe fn begin(self) -> *const BasicSlotSet_8_EmptyBucketMode { self.__begin_ }
}

impl initializer_list_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_WasmValue_WasmValue { self.__begin_ }
}

impl initializer_list_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn begin(self) -> *const variant_WasmValue_PrintSymbol { self.__begin_ }
}

impl initializer_list_TaskRunner_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut TaskRunner { self.__begin_ }
}

impl initializer_list_EmptyBucketMode {
    #[inline]
    pub unsafe fn end(self) -> *const BasicSlotSet_8_EmptyBucketMode { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn end(self) -> *const pair_WasmValue_WasmValue { self.__begin_.add(self.__size_) }
}

impl initializer_list_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn end(self) -> *const variant_WasmValue_PrintSymbol { self.__begin_.add(self.__size_) }
}

impl initializer_list_TaskRunner_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut TaskRunner { self.__begin_.add(self.__size_) }
}

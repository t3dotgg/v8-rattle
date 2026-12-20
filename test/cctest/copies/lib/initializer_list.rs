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

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::include::v8_isolate::Isolate;
use crate::src::copies::lib::__utility::pair::pair_u32_i32;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition};
use crate::test_::cctest::cctest::CcTestExtensionId;
use crate::test_::cctest::test_api::TestHugeMagicCommentValueDoesNotOOM_Mode;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_e826 {
    pub __begin_: *const DefineNamedOwnICInterceptorConfig,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_CcTestExtensionId {
    pub __begin_: *const CcTestExtensionId,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Mode {
    pub __begin_: *const TestHugeMagicCommentValueDoesNotOOM_Mode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_u32_i32 {
    pub __begin_: *const pair_u32_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ScriptIdAndContext {
    pub __begin_: *const StackTrace_ScriptIdAndContext,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_CodeEntry_ptr {
    pub __begin_: *const *mut CodeEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_CodeEntryAndPosition {
    pub __begin_: *const CodeEntryAndPosition,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_fn {
    pub __begin_: *const Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>,
    pub __size_: usize,
}

impl initializer_list_CcTestExtensionId {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<CcTestExtensionId>(), __size_: 0 } }
}

impl initializer_list_ScriptIdAndContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<StackTrace_ScriptIdAndContext>(), __size_: 0 } }
}

impl initializer_list_e826 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_u32_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_CodeEntry_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_CodeEntryAndPosition {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_e826 {
    #[inline]
    pub unsafe fn begin(self) -> *const DefineNamedOwnICInterceptorConfig { self.__begin_ }
}

impl initializer_list_CcTestExtensionId {
    #[inline]
    pub unsafe fn begin(self) -> *const CcTestExtensionId { self.__begin_ }
}

impl initializer_list_Mode {
    #[inline]
    pub unsafe fn begin(self) -> *const TestHugeMagicCommentValueDoesNotOOM_Mode { self.__begin_ }
}

impl initializer_list_pair_u32_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_u32_i32 { self.__begin_ }
}

impl initializer_list_ScriptIdAndContext {
    #[inline]
    pub unsafe fn begin(self) -> *const StackTrace_ScriptIdAndContext { self.__begin_ }
}

impl initializer_list_CodeEntry_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut CodeEntry { self.__begin_ }
}

impl initializer_list_CodeEntryAndPosition {
    #[inline]
    pub unsafe fn begin(self) -> *const CodeEntryAndPosition { self.__begin_ }
}

impl initializer_list_fn {
    #[inline]
    pub unsafe fn begin(self) -> *const Option<unsafe fn(*mut Isolate) -> *mut rt::c_void> { self.__begin_ }
}

impl initializer_list_e826 {
    #[inline]
    pub unsafe fn end(self) -> *const DefineNamedOwnICInterceptorConfig { self.__begin_.add(self.__size_) }
}

impl initializer_list_CcTestExtensionId {
    #[inline]
    pub unsafe fn end(self) -> *const CcTestExtensionId { self.__begin_.add(self.__size_) }
}

impl initializer_list_Mode {
    #[inline]
    pub unsafe fn end(self) -> *const TestHugeMagicCommentValueDoesNotOOM_Mode { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_u32_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_u32_i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_ScriptIdAndContext {
    #[inline]
    pub unsafe fn end(self) -> *const StackTrace_ScriptIdAndContext { self.__begin_.add(self.__size_) }
}

impl initializer_list_CodeEntry_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut CodeEntry { self.__begin_.add(self.__size_) }
}

impl initializer_list_CodeEntryAndPosition {
    #[inline]
    pub unsafe fn end(self) -> *const CodeEntryAndPosition { self.__begin_.add(self.__size_) }
}

impl initializer_list_fn {
    #[inline]
    pub unsafe fn end(self) -> *const Option<unsafe fn(*mut Isolate) -> *mut rt::c_void> {
        self.__begin_.add(self.__size_)
    }
}

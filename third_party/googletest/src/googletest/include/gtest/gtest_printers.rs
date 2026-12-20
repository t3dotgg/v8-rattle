// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest-printers.h

use crate::lib::__memory::allocator::{allocator_i32, allocator_i8};
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::ios::ios_base;
use crate::lib::sstream::stringstream;
use crate::lib::string::{string, wstring};
use crate::lib::string_view::string_view;
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::__optional::optional::optional_f64;
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    op_eq_Frame_destroyer, op_eq_Func_destroyer, op_eq_Instance_destroyer, op_eq_Ref_destroyer, op_eq_Trap_destroyer,
    unique_ptr_Frame_destroyer, unique_ptr_Func_destroyer, unique_ptr_Instance_destroyer, unique_ptr_Ref_destroyer,
    unique_ptr_Trap_destroyer,
};
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::ImplicitCast__const_void_ptr;
use crate::third_party::googletest::src::googletest::src::gtest_printers::{
    PrintBytesInObjectTo, PrintStringTo, PrintWideStringTo, internal_PrintTo_u8_ostream_ptr_f6d5c,
};
use crate::third_party::wasm_api::wasm::{ExternKind, Frame, Func, Instance, Module, Mutability, Ref, Trap, ValKind};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintToString_i8_ptr, PrintTo_const_void_ptr,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::ImplicitCast__const_i8_ptr;

// Used to print an STL-style container when the user doesn't define
// a PrintTo() for it.
//
// NOTE: Since std::span does not have const_iterator until C++23, it would
// fail IsContainerTest before C++23. However, IsContainerTest only uses
// the presence of const_iterator to avoid treating iterators as containers
// because of iterator::iterator. Which means std::span satisfies the *intended*
// condition of IsContainerTest.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter {
    pub _empty: u8,
}

// Used to print a pointer that is neither a char pointer nor a member
// pointer, when the user doesn't define PrintTo() for it.  (A member
// variable pointer or member function pointer doesn't really point to
// a location in the address space.  Their representation is
// implementation-defined.  Therefore they will be printed as raw
// bytes.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionPointerPrinter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerPrinter {
    pub _empty: u8,
}

impl PointerPrinter {
    #[inline]
    pub unsafe fn PrintValue_SomeObject(p: *mut SomeObject, os: *mut ostream) {
        if p.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::op_shl_void_ptr(os, p as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn PrintValue_void(p: *mut rt::c_void, os: *mut ostream) {
        if p.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::op_shl_void_ptr(os, p);
        }
    }

    #[inline]
    pub unsafe fn PrintValue_Instance(p: *mut Instance, os: *mut ostream) {
        if p.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::op_shl_void_ptr(os, p as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn PrintValue_Module(p: *mut Module, os: *mut ostream) {
        if p.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::op_shl_void_ptr(os, p as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn PrintValue_Ref(p: *mut Ref, os: *mut ostream) {
        if p.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::op_shl_void_ptr(os, p as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn PrintValue_Trap(p: *mut Trap, os: *mut ostream) {
        if p.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            // T is not a function type.  We just call << to print p,
            // relying on ADL to pick up user-defined << for their pointer
            // types, if any.
            ostream::op_shl_void_ptr(os, p as *const rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamPrinter {
    pub _empty: u8,
}

impl StreamPrinter {
    #[inline]
    pub unsafe fn PrintValue_i32_void(value: i32, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_i32(os, value);
    }

    #[inline]
    pub unsafe fn PrintValue_isize_void(value: isize, os: *mut ostream) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_isize(os, value);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_u32_void_u32_ref_ostream_ptr_254_23f19(
        value: u32,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_u32(os, value);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_usize_void_usize_ref_ostream_ptr_254_d7724(
        value: usize,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_usize(os, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertibleToIntegerPrinter {
    pub _empty: u8,
}

impl ConvertibleToIntegerPrinter {
    // Since T has no << operator or PrintTo() but can be implicitly
    // converted to intmax_t, we print it as an intmax_t.
    //
    // Most likely T is an enum type (either named or unnamed), in which
    // case printing it as an integer is the desired behavior.  In case
    // T is not an enum, printing it as an integer is the best we can do
    // given that it has no user-defined printer.
    #[inline]
    pub unsafe fn PrintValue(value: isize, os: *mut ostream) { ostream::op_shl_isize(os, value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawBytesPrinter {
    pub _empty: u8,
}

impl RawBytesPrinter {
    // SFINAE on `sizeof` to make sure we have a complete type.
    #[inline]
    pub unsafe fn PrintValue_TimeDelta_8(value: *const TimeDelta, os: *mut ostream) {
        PrintBytesInObjectTo(value as *const u8, size_of::<TimeDelta>(), os);
    }

    #[inline]
    pub unsafe fn PrintValue_ExternKind_1(value: *const ExternKind, os: *mut ostream) {
        PrintBytesInObjectTo(value as *const u8, size_of::<ExternKind>(), os);
    }

    #[inline]
    pub unsafe fn PrintValue_Frame_1(value: *const Frame, os: *mut ostream) {
        PrintBytesInObjectTo(value as *const u8, size_of::<Frame>(), os);
    }

    #[inline]
    pub unsafe fn PrintValue_Func_1(value: *const Func, os: *mut ostream) {
        PrintBytesInObjectTo(value as *const u8, size_of::<Func>(), os);
    }

    #[inline]
    pub unsafe fn PrintValue_Instance_1(value: *const Instance, os: *mut ostream) {
        PrintBytesInObjectTo(value as *const u8, size_of::<Instance>(), os);
    }

    #[inline]
    pub unsafe fn PrintValue_Mutability_1(value: *const Mutability, os: *mut ostream) {
        PrintBytesInObjectTo(value as *const u8, size_of::<Mutability>(), os);
    }

    #[inline]
    pub unsafe fn PrintValue_Ref_1(value: *const Ref, os: *mut ostream) {
        PrintBytesInObjectTo(value as *const u8, size_of::<Ref>(), os);
    }

    #[inline]
    pub unsafe fn PrintValue_Trap_1(value: *const Trap, os: *mut ostream) {
        PrintBytesInObjectTo(value as *const u8, size_of::<Trap>(), os);
    }

    #[inline]
    pub unsafe fn PrintValue_ValKind_1(value: *const ValKind, os: *mut ostream) {
        PrintBytesInObjectTo(value as *const u8, size_of::<ValKind>(), os);
    }
}

// Select the best printer in the following order:
//  - Print containers (they have begin/end/etc).
//  - Print function pointers.
//  - Print object pointers.
//  - Print protocol buffers.
//  - Use the stream operator, if available.
//  - Print types convertible to intmax_t.
//  - Print types convertible to StringView, if available.
//  - Fallback to printing the raw bytes of the object.
pub unsafe fn PrintWithFallback_SomeObject_ptr(value: *mut SomeObject, os: *mut ostream) {
    PointerPrinter::PrintValue_SomeObject(value, os);
}

pub unsafe fn PrintWithFallback_i32(value: i32, os: *mut ostream) { StreamPrinter::PrintValue_i32_void(value, os); }

pub unsafe fn PrintWithFallback_isize(value: isize, os: *mut ostream) {
    StreamPrinter::PrintValue_isize_void(value, os);
}

pub unsafe fn PrintWithFallback_u32(value: u32, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_u32_void_u32_ref_ostream_ptr_254_23f19(value, os);
}

pub unsafe fn PrintWithFallback_usize(value: usize, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_usize_void_usize_ref_ostream_ptr_254_d7724(value, os);
}

pub unsafe fn PrintWithFallback_TimeDelta(value: *const TimeDelta, os: *mut ostream) {
    RawBytesPrinter::PrintValue_TimeDelta_8(value, os);
}

pub unsafe fn PrintWithFallback_void_ptr(value: *mut rt::c_void, os: *mut ostream) {
    PointerPrinter::PrintValue_void(value, os);
}

pub unsafe fn PrintWithFallback_ExternKind(value: *const ExternKind, os: *mut ostream) {
    RawBytesPrinter::PrintValue_ExternKind_1(value, os);
}

pub unsafe fn PrintWithFallback_Frame(value: *const Frame, os: *mut ostream) {
    RawBytesPrinter::PrintValue_Frame_1(value, os);
}

pub unsafe fn PrintWithFallback_Func(value: *const Func, os: *mut ostream) {
    RawBytesPrinter::PrintValue_Func_1(value, os);
}

pub unsafe fn PrintWithFallback_Instance_ptr(value: *mut Instance, os: *mut ostream) {
    PointerPrinter::PrintValue_Instance(value, os);
}

pub unsafe fn PrintWithFallback_Instance(value: *const Instance, os: *mut ostream) {
    RawBytesPrinter::PrintValue_Instance_1(value, os);
}

pub unsafe fn PrintWithFallback_Module_ptr(value: *mut Module, os: *mut ostream) {
    PointerPrinter::PrintValue_Module(value, os);
}

pub unsafe fn PrintWithFallback_Mutability(value: *const Mutability, os: *mut ostream) {
    RawBytesPrinter::PrintValue_Mutability_1(value, os);
}

pub unsafe fn PrintWithFallback_Ref_ptr(value: *mut Ref, os: *mut ostream) {
    PointerPrinter::PrintValue_Ref(value, os);
}

pub unsafe fn PrintWithFallback_Ref(value: *const Ref, os: *mut ostream) {
    RawBytesPrinter::PrintValue_Ref_1(value, os);
}

pub unsafe fn PrintWithFallback_Trap_ptr(value: *mut Trap, os: *mut ostream) {
    PointerPrinter::PrintValue_Trap(value, os);
}

pub unsafe fn PrintWithFallback_Trap(value: *const Trap, os: *mut ostream) {
    RawBytesPrinter::PrintValue_Trap_1(value, os);
}

pub unsafe fn PrintWithFallback_ValKind(value: *const ValKind, os: *mut ostream) {
    RawBytesPrinter::PrintValue_ValKind_1(value, os);
}

// The default case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_bool_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_i8_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_f64_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_f64_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_f64_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_f32_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_SomeObject_ptr_SomeObject_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_i32_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_i32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_i32_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_isize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_isize_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_nullopt_t_optional_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_mutrtcvoid_9971 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_mutrtcvoid_b947 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_mutrtcvoid_80c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_mutrtcvoid_77c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_mutrtcvoid_dee7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_mutrtcvoid_Instance_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_mutrtcvoid_Module_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_mutrtcvoid_Ref_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_mutrtcvoid_Trap_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_optional_f64_nullopt_t {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_f2d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_f487 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_bf3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_83a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_4df9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_u32_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_usize_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_usize_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_usize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_TimeDelta_TimeDelta {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_void_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_ExternKind_ExternKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_Instance_ptr_mutrtcvoid {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_Module_ptr_mutrtcvoid {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_Mutability_Mutability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_Ref_ptr_mutrtcvoid {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_Ref_ptr_Ref_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_Trap_ptr_mutrtcvoid {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_Trap_ptr_Trap_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_ValKind_ValKind {
    pub _empty: u8,
}

impl FormatForComparison_bool_bool {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const bool) { PrintToString_bool(ret, value); }
}

impl FormatForComparison_i8_i32 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const i8) { PrintToString_i8(ret, value); }
}

impl FormatForComparison_f64_f64 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const f64) { PrintToString_f64(ret, value); }
}

impl FormatForComparison_f64_i32 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const f64) { PrintToString_f64(ret, value); }
}

impl FormatForComparison_f64_usize {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const f64) { PrintToString_f64(ret, value); }
}

impl FormatForComparison_f32_f32 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const f32) { PrintToString_f32(ret, value); }
}

impl FormatForComparison_SomeObject_ptr_SomeObject_ptr {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut SomeObject) { PrintToString_SomeObject_ptr(ret, value); }
}

impl FormatForComparison_i32_i8 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const i32) { PrintToString_i32(ret, value); }
}

impl FormatForComparison_i32_f64 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const i32) { PrintToString_i32(ret, value); }
}

impl FormatForComparison_i32_i32 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const i32) { PrintToString_i32(ret, value); }
}

impl FormatForComparison_i32_isize {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const i32) { PrintToString_i32(ret, value); }
}

impl FormatForComparison_isize_i32 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const isize) { PrintToString_isize(ret, value); }
}

impl FormatForComparison_isize_isize {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const isize) { PrintToString_isize(ret, value); }
}

impl FormatForComparison_nullopt_t_optional_f64 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const nullopt_t) { PrintToString_nullopt_t(ret, value); }
}

impl FormatForComparison_mutrtcvoid_9971 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut rt::c_void) { PrintToString_mutrtcvoid(ret, value); }
}

impl FormatForComparison_mutrtcvoid_b947 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut rt::c_void) { PrintToString_mutrtcvoid(ret, value); }
}

impl FormatForComparison_mutrtcvoid_80c6 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut rt::c_void) { PrintToString_mutrtcvoid(ret, value); }
}

impl FormatForComparison_mutrtcvoid_77c9 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut rt::c_void) { PrintToString_mutrtcvoid(ret, value); }
}

impl FormatForComparison_mutrtcvoid_dee7 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut rt::c_void) { PrintToString_mutrtcvoid(ret, value); }
}

impl FormatForComparison_mutrtcvoid_Instance_ptr {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut rt::c_void) { PrintToString_mutrtcvoid(ret, value); }
}

impl FormatForComparison_mutrtcvoid_Module_ptr {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut rt::c_void) { PrintToString_mutrtcvoid(ret, value); }
}

impl FormatForComparison_mutrtcvoid_Ref_ptr {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut rt::c_void) { PrintToString_mutrtcvoid(ret, value); }
}

impl FormatForComparison_mutrtcvoid_Trap_ptr {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut rt::c_void) { PrintToString_mutrtcvoid(ret, value); }
}

impl FormatForComparison_optional_f64_nullopt_t {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const optional_f64) { PrintToString_optional_f64(ret, value); }
}

impl FormatForComparison_f2d5 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const unique_ptr_Frame_destroyer) {
        PrintToString_unique_ptr_Frame_destroyer(ret, value);
    }
}

impl FormatForComparison_f487 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const unique_ptr_Func_destroyer) {
        PrintToString_unique_ptr_Func_destroyer(ret, value);
    }
}

impl FormatForComparison_bf3e {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const unique_ptr_Instance_destroyer) {
        PrintToString_unique_ptr_Instance_destroyer(ret, value);
    }
}

impl FormatForComparison_83a1 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const unique_ptr_Ref_destroyer) {
        PrintToString_unique_ptr_Ref_destroyer(ret, value);
    }
}

impl FormatForComparison_4df9 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const unique_ptr_Trap_destroyer) {
        PrintToString_unique_ptr_Trap_destroyer(ret, value);
    }
}

impl FormatForComparison_u32_u32 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const u32) { PrintToString_u32(ret, value); }
}

impl FormatForComparison_u32_usize {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const u32) { PrintToString_u32(ret, value); }
}

impl FormatForComparison_usize_f64 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const usize) { PrintToString_usize(ret, value); }
}

impl FormatForComparison_usize_u32 {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const usize) { PrintToString_usize(ret, value); }
}

impl FormatForComparison_usize_usize {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const usize) { PrintToString_usize(ret, value); }
}

impl FormatForComparison_TimeDelta_TimeDelta {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const TimeDelta) { PrintToString_TimeDelta(ret, value); }
}

impl FormatForComparison_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut rt::c_void) { PrintToString_void_ptr(ret, value); }
}

impl FormatForComparison_ExternKind_ExternKind {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const ExternKind) { PrintToString_ExternKind(ret, value); }
}

impl FormatForComparison_Instance_ptr_mutrtcvoid {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut Instance) { PrintToString_Instance_ptr(ret, value); }
}

impl FormatForComparison_Module_ptr_mutrtcvoid {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut Module) { PrintToString_Module_ptr(ret, value); }
}

impl FormatForComparison_Mutability_Mutability {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const Mutability) { PrintToString_Mutability(ret, value); }
}

impl FormatForComparison_Ref_ptr_mutrtcvoid {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut Ref) { PrintToString_Ref_ptr(ret, value); }
}

impl FormatForComparison_Ref_ptr_Ref_ptr {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut Ref) { PrintToString_Ref_ptr(ret, value); }
}

impl FormatForComparison_Trap_ptr_mutrtcvoid {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut Trap) { PrintToString_Trap_ptr(ret, value); }
}

impl FormatForComparison_Trap_ptr_Trap_ptr {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const *mut Trap) { PrintToString_Trap_ptr(ret, value); }
}

impl FormatForComparison_ValKind_ValKind {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const ValKind) { PrintToString_ValKind(ret, value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_i8_ptr_string {
    pub _empty: u8,
}

impl FormatForComparison_i8_ptr_string {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *mut i8) { PrintToString_i8_ptr(ret, &raw const value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_const_i8_ptr_string {
    pub _empty: u8,
}

impl FormatForComparison_const_i8_ptr_string {
    #[inline]
    pub unsafe fn Format(ret: *mut string, value: *const i8) { PrintToString_const_i8_ptr(ret, &raw const value); }
}

// Formats a comparison assertion (e.g. ASSERT_EQ, EXPECT_LT, and etc)
// operand to be used in a failure message.  The type (but not value)
// of the other operand may affect the format.  This allows us to
// print a char* as a raw pointer when it is compared against another
// char* or void*, and print it as a C string when it is compared
// against an std::string object, for example.
//
// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
pub unsafe fn FormatForComparisonFailureMessage_bool_bool(ret: *mut string, value: *const bool, p2: *const bool) {
    FormatForComparison_bool_bool::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_i8_i32(ret: *mut string, value: *const i8, p2: *const i32) {
    FormatForComparison_i8_i32::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_f64_f64(ret: *mut string, value: *const f64, p2: *const f64) {
    FormatForComparison_f64_f64::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_f64_i32(ret: *mut string, value: *const f64, p2: *const i32) {
    FormatForComparison_f64_i32::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_f64_usize(ret: *mut string, value: *const f64, p2: *const usize) {
    FormatForComparison_f64_usize::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_f32_f32(ret: *mut string, value: *const f32, p2: *const f32) {
    FormatForComparison_f32_f32::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_SomeObject_ptr_SomeObject_ptr(
    ret: *mut string,
    value: *const *mut SomeObject,
    p2: *const *mut SomeObject,
) {
    FormatForComparison_SomeObject_ptr_SomeObject_ptr::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_i32_i8(ret: *mut string, value: *const i32, p2: *const i8) {
    FormatForComparison_i32_i8::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_i32_f64(ret: *mut string, value: *const i32, p2: *const f64) {
    FormatForComparison_i32_f64::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_i32_i32(ret: *mut string, value: *const i32, p2: *const i32) {
    FormatForComparison_i32_i32::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_i32_isize(ret: *mut string, value: *const i32, p2: *const isize) {
    FormatForComparison_i32_isize::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_isize_i32(ret: *mut string, value: *const isize, p2: *const i32) {
    FormatForComparison_isize_i32::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_isize_isize(ret: *mut string, value: *const isize, p2: *const isize) {
    FormatForComparison_isize_isize::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_nullopt_t_optional_f64(
    ret: *mut string,
    value: *const nullopt_t,
    p2: *const optional_f64,
) {
    FormatForComparison_nullopt_t_optional_f64::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_mutrtcvoid_4eaf(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const unique_ptr_Frame_destroyer,
) {
    FormatForComparison_mutrtcvoid_9971::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_mutrtcvoid_f15f(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const unique_ptr_Func_destroyer,
) {
    FormatForComparison_mutrtcvoid_b947::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_mutrtcvoid_0a71(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const unique_ptr_Instance_destroyer,
) {
    FormatForComparison_mutrtcvoid_80c6::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_mutrtcvoid_7d05(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const unique_ptr_Ref_destroyer,
) {
    FormatForComparison_mutrtcvoid_77c9::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_mutrtcvoid_67fe(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const unique_ptr_Trap_destroyer,
) {
    FormatForComparison_mutrtcvoid_dee7::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_mutrtcvoid_Instance_ptr(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const *mut Instance,
) {
    FormatForComparison_mutrtcvoid_Instance_ptr::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_mutrtcvoid_Module_ptr(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const *mut Module,
) {
    FormatForComparison_mutrtcvoid_Module_ptr::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_mutrtcvoid_Ref_ptr(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const *mut Ref,
) {
    FormatForComparison_mutrtcvoid_Ref_ptr::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_mutrtcvoid_Trap_ptr(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const *mut Trap,
) {
    FormatForComparison_mutrtcvoid_Trap_ptr::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_optional_f64_nullopt_t(
    ret: *mut string,
    value: *const optional_f64,
    p2: nullopt_t,
) {
    FormatForComparison_optional_f64_nullopt_t::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_9cba(
    ret: *mut string,
    value: *const unique_ptr_Frame_destroyer,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison_f2d5::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_922d(
    ret: *mut string,
    value: *const unique_ptr_Func_destroyer,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison_f487::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_a7a4(
    ret: *mut string,
    value: *const unique_ptr_Instance_destroyer,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison_bf3e::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_fc9f(
    ret: *mut string,
    value: *const unique_ptr_Ref_destroyer,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison_83a1::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_e0df(
    ret: *mut string,
    value: *const unique_ptr_Trap_destroyer,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison_4df9::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_u32_u32(ret: *mut string, value: *const u32, p2: *const u32) {
    FormatForComparison_u32_u32::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_u32_usize(ret: *mut string, value: *const u32, p2: *const usize) {
    FormatForComparison_u32_usize::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_usize_f64(ret: *mut string, value: *const usize, p2: *const f64) {
    FormatForComparison_usize_f64::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_usize_u32(ret: *mut string, value: *const usize, p2: *const u32) {
    FormatForComparison_usize_u32::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_usize_usize(ret: *mut string, value: *const usize, p2: *const usize) {
    FormatForComparison_usize_usize::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_TimeDelta_TimeDelta(
    ret: *mut string,
    value: *const TimeDelta,
    p2: *const TimeDelta,
) {
    FormatForComparison_TimeDelta_TimeDelta::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_void_ptr_void_ptr(
    ret: *mut string,
    value: *const *mut rt::c_void,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison_void_ptr_void_ptr::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_ExternKind_ExternKind(
    ret: *mut string,
    value: *const ExternKind,
    p2: *const ExternKind,
) {
    FormatForComparison_ExternKind_ExternKind::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Instance_ptr_mutrtcvoid(
    ret: *mut string,
    value: *const *mut Instance,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison_Instance_ptr_mutrtcvoid::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Module_ptr_mutrtcvoid(
    ret: *mut string,
    value: *const *mut Module,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison_Module_ptr_mutrtcvoid::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Mutability_Mutability(
    ret: *mut string,
    value: *const Mutability,
    p2: *const Mutability,
) {
    FormatForComparison_Mutability_Mutability::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Ref_ptr_mutrtcvoid(
    ret: *mut string,
    value: *const *mut Ref,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison_Ref_ptr_mutrtcvoid::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Ref_ptr_Ref_ptr(
    ret: *mut string,
    value: *const *mut Ref,
    p2: *const *mut Ref,
) {
    FormatForComparison_Ref_ptr_Ref_ptr::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Trap_ptr_mutrtcvoid(
    ret: *mut string,
    value: *const *mut Trap,
    p2: *const *mut rt::c_void,
) {
    FormatForComparison_Trap_ptr_mutrtcvoid::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_Trap_ptr_Trap_ptr(
    ret: *mut string,
    value: *const *mut Trap,
    p2: *const *mut Trap,
) {
    FormatForComparison_Trap_ptr_Trap_ptr::Format(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_ValKind_ValKind(
    ret: *mut string,
    value: *const ValKind,
    p2: *const ValKind,
) {
    FormatForComparison_ValKind_ValKind::Format(ret, value);
}

// Prints the given value using the << operator if it has one;
// otherwise prints the bytes in it.  This is what
// UniversalPrinter<T>::Print() does when PrintTo() is not specialized
// or overloaded for type T.
//
// A user can override this behavior for a class type Foo by defining
// an overload of PrintTo() in the namespace where Foo is defined.  We
// give the user this option as sometimes defining a << operator for
// Foo is not desirable (e.g. the coding style may prevent doing it,
// or there is already a << operator but it doesn't do what the user
// wants).
pub unsafe fn PrintTo_SomeObject_ptr(value: *mut SomeObject, os: *mut ostream) {
    PrintWithFallback_SomeObject_ptr(value, os);
}

pub unsafe fn PrintTo_i32(value: i32, os: *mut ostream) { PrintWithFallback_i32(value, os); }

pub unsafe fn PrintTo_isize(value: isize, os: *mut ostream) { PrintWithFallback_isize(value, os); }

pub unsafe fn PrintTo_u32(value: u32, os: *mut ostream) { PrintWithFallback_u32(value, os); }

pub unsafe fn PrintTo_usize(value: usize, os: *mut ostream) { PrintWithFallback_usize(value, os); }

pub unsafe fn PrintTo_TimeDelta(value: *const TimeDelta, os: *mut ostream) { PrintWithFallback_TimeDelta(value, os); }

pub unsafe fn PrintTo_void_ptr(value: *mut rt::c_void, os: *mut ostream) { PrintWithFallback_void_ptr(value, os); }

pub unsafe fn PrintTo_ExternKind(value: *const ExternKind, os: *mut ostream) {
    PrintWithFallback_ExternKind(value, os);
}

pub unsafe fn PrintTo_Frame(value: *const Frame, os: *mut ostream) { PrintWithFallback_Frame(value, os); }

pub unsafe fn PrintTo_Func(value: *const Func, os: *mut ostream) { PrintWithFallback_Func(value, os); }

pub unsafe fn PrintTo_Instance_ptr(value: *mut Instance, os: *mut ostream) {
    PrintWithFallback_Instance_ptr(value, os);
}

pub unsafe fn PrintTo_Instance(value: *const Instance, os: *mut ostream) { PrintWithFallback_Instance(value, os); }

pub unsafe fn PrintTo_Module_ptr(value: *mut Module, os: *mut ostream) { PrintWithFallback_Module_ptr(value, os); }

pub unsafe fn PrintTo_Mutability(value: *const Mutability, os: *mut ostream) {
    PrintWithFallback_Mutability(value, os);
}

pub unsafe fn PrintTo_Ref_ptr(value: *mut Ref, os: *mut ostream) { PrintWithFallback_Ref_ptr(value, os); }

pub unsafe fn PrintTo_Ref(value: *const Ref, os: *mut ostream) { PrintWithFallback_Ref(value, os); }

pub unsafe fn PrintTo_Trap_ptr(value: *mut Trap, os: *mut ostream) { PrintWithFallback_Trap_ptr(value, os); }

pub unsafe fn PrintTo_Trap(value: *const Trap, os: *mut ostream) { PrintWithFallback_Trap(value, os); }

pub unsafe fn PrintTo_ValKind(value: *const ValKind, os: *mut ostream) { PrintWithFallback_ValKind(value, os); }

#[inline]
pub unsafe fn PrintTo(c: i8, os: *mut ostream) {
    // When printing a plain char, we always treat it as unsigned.  This
    // way, the output won't be affected by whether the compiler thinks
    // char is signed or not.
    internal_PrintTo_u8_ostream_ptr_f6d5c(c as u8, os);
}

// Overloads for other simple built-in types.
#[inline]
pub unsafe fn PrintTo_bool(x: bool, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, if x { c"true".as_ptr() } else { c"false".as_ptr() });
}

// The default resolution used to print floating-point values uses only
// 6 digits, which can be confusing if a test compares two values whose
// difference lies in the 7th digit.  So we'd like to print out numbers
// in full precision.
// However if the value is something simple like 1.1, full will print a
// long string like 1.100000001 due to floating-point numbers not using
// a base of 10.  This routiune returns an appropriate resolution for a
// given floating-point number, that is, 6 if it will be accurate, or a
// max_digits10 value (full precision) if it won't,  for values between
// 0.0001 and one million.
// It does this by computing what those digits would be (by multiplying
// by an appropriate power of 10), then dividing by that power again to
// see if gets the original value back.
// A similar algorithm applies for values larger than one million; note
// that for those values, we must divide to get a six-digit number, and
// then multiply to possibly get the original value again.
pub unsafe fn AppropriateResolution_f64(mut val: f64) -> i32 {
    let full: i32 = 17;
    if val < 0.0 {
        val = -val;
    }
    if val < 1e06 {
        let mut mulfor6: f64 = 1e10;
        // Without these static casts, the template instantiation for float would
        // fail to compile when -Wdouble-promotion is enabled, as the arithmetic and
        // comparison logic would promote floats to doubles.
        if val >= 100000.0 {
            mulfor6 = 1.0;
        } else if val >= 10000.0 {
            mulfor6 = 1e1;
        } else if val >= 1000.0 {
            mulfor6 = 1e2;
        } else if val >= 100.0 {
            mulfor6 = 1e3;
        } else if val >= 10.0 {
            mulfor6 = 1e4;
        } else if val >= 1.0 {
            mulfor6 = 1e5;
        } else if val >= 0.1 {
            mulfor6 = 1e6;
        } else if val >= 0.01 {
            mulfor6 = 1e7;
        } else if val >= 0.001 {
            mulfor6 = 1e8;
        } else if val >= 0.0001 {
            mulfor6 = 1e9;
        }
        if rt::f64_to_i32(val * mulfor6 + 0.5) as f64 / mulfor6 == val {
            return 6;
        }
    } else if val < 1e10 {
        let mut divfor6: f64 = 1.0;
        if val >= 1e9 {
            divfor6 = 1e04;
        } else if val >= 1e8 {
            divfor6 = 1e03;
        } else if val >= 1e7 {
            divfor6 = 1e02;
        } else if val >= 1e6 {
            divfor6 = 1e01;
        }
        if rt::f64_to_i32(val / divfor6 + 0.5) as f64 * divfor6 == val {
            return 6;
        }
    }
    full
}

pub unsafe fn AppropriateResolution_f32(mut val: f32) -> i32 {
    let full: i32 = 9;
    if val < 0.0 {
        val = -val;
    }
    if val < 1e06 {
        let mut mulfor6 = 1e10f64 as f32;
        // Without these static casts, the template instantiation for float would
        // fail to compile when -Wdouble-promotion is enabled, as the arithmetic and
        // comparison logic would promote floats to doubles.
        if val >= 100000.0f64 as f32 {
            mulfor6 = 1.0f64 as f32;
        } else if val >= 10000.0f64 as f32 {
            mulfor6 = 1e1f64 as f32;
        } else if val >= 1000.0f64 as f32 {
            mulfor6 = 1e2f64 as f32;
        } else if val >= 100.0f64 as f32 {
            mulfor6 = 1e3f64 as f32;
        } else if val >= 10.0f64 as f32 {
            mulfor6 = 1e4f64 as f32;
        } else if val >= 1.0f64 as f32 {
            mulfor6 = 1e5f64 as f32;
        } else if val >= 0.1f64 as f32 {
            mulfor6 = 1e6f64 as f32;
        } else if val >= 0.01f64 as f32 {
            mulfor6 = 1e7f64 as f32;
        } else if val >= 0.001f64 as f32 {
            mulfor6 = 1e8f64 as f32;
        } else if val >= 0.0001f64 as f32 {
            mulfor6 = 1e9f64 as f32;
        }
        if rt::f32_to_i32(val * mulfor6 + 0.5f64 as f32) as f32 / mulfor6 == val {
            return 6;
        }
    } else if val < 1e10f64 as f32 {
        let mut divfor6 = 1.0f64 as f32;
        if val >= 1e9f64 as f32 {
            divfor6 = 1e04;
        } else if val >= 1e8f64 as f32 {
            divfor6 = 1e03;
        } else if val >= 1e7f64 as f32 {
            divfor6 = 1e02;
        } else if val >= 1e6f64 as f32 {
            divfor6 = 1e01;
        }
        if rt::f32_to_i32(val / divfor6 + 0.5f64 as f32) as f32 * divfor6 == val {
            return 6;
        }
    }
    full
}

#[inline]
pub unsafe fn PrintTo_f32(f: f32, os: *mut ostream) {
    let old_precision = ios_base::precision(rt::virtual_base::<ostream, ios_base>(os, -3));
    ios_base::precision_isize(rt::virtual_base::<ostream, ios_base>(os, -3), AppropriateResolution_f32(f) as isize);
    ostream::op_shl_f32(os, f);
    ios_base::precision_isize(rt::virtual_base::<ostream, ios_base>(os, -3), old_precision);
}

#[inline]
pub unsafe fn PrintTo_f64(d: f64, os: *mut ostream) {
    let old_precision = ios_base::precision(rt::virtual_base::<ostream, ios_base>(os, -3));
    ios_base::precision_isize(rt::virtual_base::<ostream, ios_base>(os, -3), AppropriateResolution_f64(d) as isize);
    ostream::op_shl_f64(os, d);
    ios_base::precision_isize(rt::virtual_base::<ostream, ios_base>(os, -3), old_precision);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn PrintTo_i8_ptr(s: *mut i8, os: *mut ostream) {
    crate::third_party::googletest::src::googletest::src::gtest_printers::PrintTo_i8_ptr(
        ImplicitCast__const_i8_ptr(s),
        os,
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_PrintTo_u8_ptr_ostream_ptr_fe65d(s: *const u8, os: *mut ostream) {
    PrintTo_const_void_ptr(ImplicitCast__const_void_ptr(s as *const rt::c_void), os);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_PrintTo_u8_ptr_ostream_ptr_d578b(s: *mut u8, os: *mut ostream) {
    PrintTo_const_void_ptr(ImplicitCast__const_void_ptr(s as *const rt::c_void), os);
}

#[inline]
pub unsafe fn PrintTo_string_ref(s: *const string, os: *mut ostream) { PrintStringTo(string::to_string_view(s), os); }

#[inline]
pub unsafe fn PrintTo_string_view(s: string_view, os: *mut ostream) { PrintStringTo(s, os); }

#[inline]
pub unsafe fn PrintTo_wstring_ref(s: *const wstring, os: *mut ostream) {
    PrintWideStringTo(wstring::to_wstring_view(s), os);
}

#[inline]
pub unsafe fn PrintTo_mutrtcvoid(p1: *mut rt::c_void, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(nullptr)".as_ptr());
}

#[inline]
pub unsafe fn VoidifyPointer(p: *const rt::c_void) -> *const rt::c_void { p }

pub unsafe fn PrintSmartPointer_Frame_d59d(ptr: *const unique_ptr_Frame_destroyer, os: *mut ostream, p3: i32) {
    if op_eq_Frame_destroyer(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        op_shl_char_traits_i8_i8_ptr(os, c"(nullptr)".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"(ptr = ".as_ptr()),
                VoidifyPointer((*ptr).get() as *const rt::c_void),
            ),
            c", value = ".as_ptr(),
        );
        UniversalPrinter_Frame::Print((*ptr).op_deref_Frame_ptr_0(), os);
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

pub unsafe fn PrintSmartPointer_Func_f854(ptr: *const unique_ptr_Func_destroyer, os: *mut ostream, p3: i32) {
    if op_eq_Func_destroyer(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        op_shl_char_traits_i8_i8_ptr(os, c"(nullptr)".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"(ptr = ".as_ptr()),
                VoidifyPointer((*ptr).get() as *const rt::c_void),
            ),
            c", value = ".as_ptr(),
        );
        UniversalPrinter_Func::Print((*ptr).op_deref_Func_ptr_0(), os);
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

pub unsafe fn PrintSmartPointer_Instance_7192(ptr: *const unique_ptr_Instance_destroyer, os: *mut ostream, p3: i32) {
    if op_eq_Instance_destroyer(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        op_shl_char_traits_i8_i8_ptr(os, c"(nullptr)".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"(ptr = ".as_ptr()),
                VoidifyPointer((*ptr).get() as *const rt::c_void),
            ),
            c", value = ".as_ptr(),
        );
        UniversalPrinter_Instance::Print((*ptr).op_deref_Instance_ptr_0(), os);
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

pub unsafe fn PrintSmartPointer_Ref_4cc2(ptr: *const unique_ptr_Ref_destroyer, os: *mut ostream, p3: i32) {
    if op_eq_Ref_destroyer(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        op_shl_char_traits_i8_i8_ptr(os, c"(nullptr)".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"(ptr = ".as_ptr()),
                VoidifyPointer((*ptr).get() as *const rt::c_void),
            ),
            c", value = ".as_ptr(),
        );
        UniversalPrinter_Ref::Print((*ptr).op_deref_Ref_ptr_0(), os);
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

pub unsafe fn PrintSmartPointer_Trap_36fd(ptr: *const unique_ptr_Trap_destroyer, os: *mut ostream, p3: i32) {
    if op_eq_Trap_destroyer(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        op_shl_char_traits_i8_i8_ptr(os, c"(nullptr)".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"(ptr = ".as_ptr()),
                VoidifyPointer((*ptr).get() as *const rt::c_void),
            ),
            c", value = ".as_ptr(),
        );
        UniversalPrinter_Trap::Print((*ptr).op_deref_Trap_ptr_0(), os);
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

pub unsafe fn PrintTo_Frame_destroyer(ptr: *const unique_ptr_Frame_destroyer, os: *mut ostream) {
    PrintSmartPointer_Frame_d59d(ptr, os, 0);
}

pub unsafe fn PrintTo_Func_destroyer(ptr: *const unique_ptr_Func_destroyer, os: *mut ostream) {
    PrintSmartPointer_Func_f854(ptr, os, 0);
}

pub unsafe fn PrintTo_Instance_destroyer(ptr: *const unique_ptr_Instance_destroyer, os: *mut ostream) {
    PrintSmartPointer_Instance_7192(ptr, os, 0);
}

pub unsafe fn PrintTo_Ref_destroyer(ptr: *const unique_ptr_Ref_destroyer, os: *mut ostream) {
    PrintSmartPointer_Ref_4cc2(ptr, os, 0);
}

pub unsafe fn PrintTo_Trap_destroyer(ptr: *const unique_ptr_Trap_destroyer, os: *mut ostream) {
    PrintSmartPointer_Trap_36fd(ptr, os, 0);
}

// Implements printing a non-reference type T by letting the compiler
// pick the right overload of PrintTo() for T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_SomeObject_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_mutrtcvoid {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_unique_ptr_Frame_destroyer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_unique_ptr_Func_destroyer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_unique_ptr_Instance_destroyer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_unique_ptr_Ref_destroyer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_unique_ptr_Trap_destroyer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_wstring {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_TimeDelta {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_ExternKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_Frame {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_Func {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_Instance_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_Instance {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_Module_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_Mutability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_Ref_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_Ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_Trap_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_Trap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_ValKind {
    pub _empty: u8,
}

impl UniversalPrinter_bool {
    // Note: we deliberately don't call this PrintTo(), as that name
    // conflicts with ::testing::internal::PrintTo in the body of the
    // function.
    #[inline]
    pub unsafe fn Print(value: bool, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_bool(value, os);
    }
}

impl UniversalPrinter_i8 {
    #[inline]
    pub unsafe fn Print(value: i8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo(value, os);
    }
}

impl UniversalPrinter_f64 {
    #[inline]
    pub unsafe fn Print(value: f64, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_f64(value, os);
    }
}

impl UniversalPrinter_f32 {
    #[inline]
    pub unsafe fn Print(value: f32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_f32(value, os);
    }
}

impl UniversalPrinter_SomeObject_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut SomeObject, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_SomeObject_ptr(value, os);
    }
}

impl UniversalPrinter_i32 {
    #[inline]
    pub unsafe fn Print(value: i32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_i32(value, os);
    }
}

impl UniversalPrinter_isize {
    #[inline]
    pub unsafe fn Print(value: isize, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_isize(value, os);
    }
}

impl UniversalPrinter_mutrtcvoid {
    #[inline]
    pub unsafe fn Print(value: *const *mut rt::c_void, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_mutrtcvoid(std::ptr::null_mut::<rt::c_void>(), os);
    }
}

impl UniversalPrinter_string {
    #[inline]
    pub unsafe fn Print(value: *const string, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_string_ref(value, os);
    }
}

impl UniversalPrinter_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn Print(value: *const unique_ptr_Frame_destroyer, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Frame_destroyer(value, os);
    }
}

impl UniversalPrinter_unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn Print(value: *const unique_ptr_Func_destroyer, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Func_destroyer(value, os);
    }
}

impl UniversalPrinter_unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn Print(value: *const unique_ptr_Instance_destroyer, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Instance_destroyer(value, os);
    }
}

impl UniversalPrinter_unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn Print(value: *const unique_ptr_Ref_destroyer, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Ref_destroyer(value, os);
    }
}

impl UniversalPrinter_unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn Print(value: *const unique_ptr_Trap_destroyer, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Trap_destroyer(value, os);
    }
}

impl UniversalPrinter_wstring {
    #[inline]
    pub unsafe fn Print(value: *const wstring, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_wstring_ref(value, os);
    }
}

impl UniversalPrinter_u32 {
    #[inline]
    pub unsafe fn Print(value: u32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_u32(value, os);
    }
}

impl UniversalPrinter_usize {
    #[inline]
    pub unsafe fn Print(value: usize, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_usize(value, os);
    }
}

impl UniversalPrinter_TimeDelta {
    #[inline]
    pub unsafe fn Print(value: *const TimeDelta, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_TimeDelta(value, os);
    }
}

impl UniversalPrinter_void_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut rt::c_void, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_void_ptr(value, os);
    }
}

impl UniversalPrinter_ExternKind {
    #[inline]
    pub unsafe fn Print(value: *const ExternKind, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ExternKind(value, os);
    }
}

impl UniversalPrinter_Frame {
    #[inline]
    pub unsafe fn Print(value: *const Frame, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Frame(value, os);
    }
}

impl UniversalPrinter_Func {
    #[inline]
    pub unsafe fn Print(value: *const Func, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Func(value, os);
    }
}

impl UniversalPrinter_Instance_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut Instance, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Instance_ptr(value, os);
    }
}

impl UniversalPrinter_Instance {
    #[inline]
    pub unsafe fn Print(value: *const Instance, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Instance(value, os);
    }
}

impl UniversalPrinter_Module_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut Module, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Module_ptr(value, os);
    }
}

impl UniversalPrinter_Mutability {
    #[inline]
    pub unsafe fn Print(value: *const Mutability, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Mutability(value, os);
    }
}

impl UniversalPrinter_Ref_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut Ref, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Ref_ptr(value, os);
    }
}

impl UniversalPrinter_Ref {
    #[inline]
    pub unsafe fn Print(value: *const Ref, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Ref(value, os);
    }
}

impl UniversalPrinter_Trap_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut Trap, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Trap_ptr(value, os);
    }
}

impl UniversalPrinter_Trap {
    #[inline]
    pub unsafe fn Print(value: *const Trap, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_Trap(value, os);
    }
}

impl UniversalPrinter_ValKind {
    #[inline]
    pub unsafe fn Print(value: *const ValKind, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_ValKind(value, os);
    }
}

// Printer for std::optional
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_optional_f64 {
    pub _empty: u8,
}

impl UniversalPrinter_optional_f64 {
    #[inline]
    pub unsafe fn Print(value: *const optional_f64, os: *mut ostream) {
        if !(*value).to_bool() {
            UniversalPrint_nullopt_t(nullopt, os);
        } else {
            op_shl_char_traits_i8(os, b'(' as i8);
            UniversalPrint_f64(*optional_f64::op_deref_const(value), os);
            op_shl_char_traits_i8(os, b')' as i8);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter_nullopt_t {
    pub _empty: u8,
}

impl UniversalPrinter_nullopt_t {
    #[inline]
    pub unsafe fn Print(p1: nullopt_t, os: *mut ostream) { op_shl_char_traits_i8_i8_ptr(os, c"(nullopt)".as_ptr()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_SomeObject_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_nullopt_t {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_mutrtcvoid {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_optional_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_unique_ptr_Frame_destroyer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_unique_ptr_Func_destroyer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_unique_ptr_Instance_destroyer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_unique_ptr_Ref_destroyer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_unique_ptr_Trap_destroyer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_TimeDelta {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_ExternKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_Instance_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_Module_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_Mutability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_Ref_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_Trap_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_ValKind {
    pub _empty: u8,
}

impl UniversalTersePrinter_bool {
    #[inline]
    pub unsafe fn Print(value: bool, os: *mut ostream) { UniversalPrint_bool(value, os); }
}

impl UniversalTersePrinter_i8 {
    #[inline]
    pub unsafe fn Print(value: i8, os: *mut ostream) { UniversalPrint_i8(value, os); }
}

impl UniversalTersePrinter_f64 {
    #[inline]
    pub unsafe fn Print(value: f64, os: *mut ostream) { UniversalPrint_f64(value, os); }
}

impl UniversalTersePrinter_f32 {
    #[inline]
    pub unsafe fn Print(value: f32, os: *mut ostream) { UniversalPrint_f32(value, os); }
}

impl UniversalTersePrinter_SomeObject_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut SomeObject, os: *mut ostream) { UniversalPrint_SomeObject_ptr(value, os); }
}

impl UniversalTersePrinter_i32 {
    #[inline]
    pub unsafe fn Print(value: i32, os: *mut ostream) { UniversalPrint_i32(value, os); }
}

impl UniversalTersePrinter_isize {
    #[inline]
    pub unsafe fn Print(value: isize, os: *mut ostream) { UniversalPrint_isize(value, os); }
}

impl UniversalTersePrinter_nullopt_t {
    #[inline]
    pub unsafe fn Print(value: nullopt_t, os: *mut ostream) { UniversalPrint_nullopt_t(value, os); }
}

impl UniversalTersePrinter_mutrtcvoid {
    #[inline]
    pub unsafe fn Print(value: *const *mut rt::c_void, os: *mut ostream) { UniversalPrint_mutrtcvoid(value, os); }
}

impl UniversalTersePrinter_optional_f64 {
    #[inline]
    pub unsafe fn Print(value: *const optional_f64, os: *mut ostream) { UniversalPrint_optional_f64(value, os); }
}

impl UniversalTersePrinter_unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn Print(value: *const unique_ptr_Frame_destroyer, os: *mut ostream) {
        UniversalPrint_unique_ptr_Frame_destroyer(value, os);
    }
}

impl UniversalTersePrinter_unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn Print(value: *const unique_ptr_Func_destroyer, os: *mut ostream) {
        UniversalPrint_unique_ptr_Func_destroyer(value, os);
    }
}

impl UniversalTersePrinter_unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn Print(value: *const unique_ptr_Instance_destroyer, os: *mut ostream) {
        UniversalPrint_unique_ptr_Instance_destroyer(value, os);
    }
}

impl UniversalTersePrinter_unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn Print(value: *const unique_ptr_Ref_destroyer, os: *mut ostream) {
        UniversalPrint_unique_ptr_Ref_destroyer(value, os);
    }
}

impl UniversalTersePrinter_unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn Print(value: *const unique_ptr_Trap_destroyer, os: *mut ostream) {
        UniversalPrint_unique_ptr_Trap_destroyer(value, os);
    }
}

impl UniversalTersePrinter_u32 {
    #[inline]
    pub unsafe fn Print(value: u32, os: *mut ostream) { UniversalPrint_u32(value, os); }
}

impl UniversalTersePrinter_usize {
    #[inline]
    pub unsafe fn Print(value: usize, os: *mut ostream) { UniversalPrint_usize(value, os); }
}

impl UniversalTersePrinter_TimeDelta {
    #[inline]
    pub unsafe fn Print(value: *const TimeDelta, os: *mut ostream) { UniversalPrint_TimeDelta(value, os); }
}

impl UniversalTersePrinter_void_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut rt::c_void, os: *mut ostream) { UniversalPrint_void_ptr(value, os); }
}

impl UniversalTersePrinter_ExternKind {
    #[inline]
    pub unsafe fn Print(value: *const ExternKind, os: *mut ostream) { UniversalPrint_ExternKind(value, os); }
}

impl UniversalTersePrinter_Instance_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut Instance, os: *mut ostream) { UniversalPrint_Instance_ptr(value, os); }
}

impl UniversalTersePrinter_Module_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut Module, os: *mut ostream) { UniversalPrint_Module_ptr(value, os); }
}

impl UniversalTersePrinter_Mutability {
    #[inline]
    pub unsafe fn Print(value: *const Mutability, os: *mut ostream) { UniversalPrint_Mutability(value, os); }
}

impl UniversalTersePrinter_Ref_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut Ref, os: *mut ostream) { UniversalPrint_Ref_ptr(value, os); }
}

impl UniversalTersePrinter_Trap_ptr {
    #[inline]
    pub unsafe fn Print(value: *mut Trap, os: *mut ostream) { UniversalPrint_Trap_ptr(value, os); }
}

impl UniversalTersePrinter_ValKind {
    #[inline]
    pub unsafe fn Print(value: *const ValKind, os: *mut ostream) { UniversalPrint_ValKind(value, os); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_const_i8_ptr {
    pub _empty: u8,
}

impl UniversalTersePrinter_const_i8_ptr {
    #[inline]
    pub unsafe fn Print(str_: *const i8, os: *mut ostream) {
        if str_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), str_, rt::zeroed!(allocator_i8));
                UniversalPrint_string(t_1.live(), os);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter_const_i32_ptr {
    pub _empty: u8,
}

impl UniversalTersePrinter_const_i32_ptr {
    #[inline]
    pub unsafe fn Print(str_: *const i32, os: *mut ostream) {
        if str_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
        } else {
            {
                rt::temp!(t_1, wstring);
                wstring::ctor_0(t_1.p(), str_, rt::zeroed!(allocator_i32));
                UniversalPrint_wstring(t_1.live(), os);
            }
        }
    }
}

// Prints a value using the type inferred by the compiler.  The
// difference between this and UniversalTersePrint() is that for a
// (const) char pointer, this prints both the pointer and the
// NUL-terminated string.
pub unsafe fn UniversalPrint_bool(value: bool, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_bool::Print(value, os);
}

pub unsafe fn UniversalPrint_i8(value: i8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_i8::Print(value, os);
}

pub unsafe fn UniversalPrint_f64(value: f64, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_f64::Print(value, os);
}

pub unsafe fn UniversalPrint_f32(value: f32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_f32::Print(value, os);
}

pub unsafe fn UniversalPrint_SomeObject_ptr(value: *mut SomeObject, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_SomeObject_ptr::Print(value, os);
}

pub unsafe fn UniversalPrint_i32(value: i32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_i32::Print(value, os);
}

pub unsafe fn UniversalPrint_isize(value: isize, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_isize::Print(value, os);
}

pub unsafe fn UniversalPrint_nullopt_t(value: nullopt_t, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_nullopt_t::Print(value, os);
}

pub unsafe fn UniversalPrint_mutrtcvoid(value: *const *mut rt::c_void, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_mutrtcvoid::Print(value, os);
}

pub unsafe fn UniversalPrint_optional_f64(value: *const optional_f64, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_optional_f64::Print(value, os);
}

pub unsafe fn UniversalPrint_string(value: *const string, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_string::Print(value, os);
}

pub unsafe fn UniversalPrint_unique_ptr_Frame_destroyer(value: *const unique_ptr_Frame_destroyer, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_unique_ptr_Frame_destroyer::Print(value, os);
}

pub unsafe fn UniversalPrint_unique_ptr_Func_destroyer(value: *const unique_ptr_Func_destroyer, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_unique_ptr_Func_destroyer::Print(value, os);
}

pub unsafe fn UniversalPrint_unique_ptr_Instance_destroyer(
    value: *const unique_ptr_Instance_destroyer,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_unique_ptr_Instance_destroyer::Print(value, os);
}

pub unsafe fn UniversalPrint_unique_ptr_Ref_destroyer(value: *const unique_ptr_Ref_destroyer, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_unique_ptr_Ref_destroyer::Print(value, os);
}

pub unsafe fn UniversalPrint_unique_ptr_Trap_destroyer(value: *const unique_ptr_Trap_destroyer, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_unique_ptr_Trap_destroyer::Print(value, os);
}

pub unsafe fn UniversalPrint_wstring(value: *const wstring, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_wstring::Print(value, os);
}

pub unsafe fn UniversalPrint_u32(value: u32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_u32::Print(value, os);
}

pub unsafe fn UniversalPrint_usize(value: usize, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_usize::Print(value, os);
}

pub unsafe fn UniversalPrint_TimeDelta(value: *const TimeDelta, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_TimeDelta::Print(value, os);
}

pub unsafe fn UniversalPrint_void_ptr(value: *mut rt::c_void, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_void_ptr::Print(value, os);
}

pub unsafe fn UniversalPrint_ExternKind(value: *const ExternKind, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_ExternKind::Print(value, os);
}

pub unsafe fn UniversalPrint_Instance_ptr(value: *mut Instance, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_Instance_ptr::Print(value, os);
}

pub unsafe fn UniversalPrint_Module_ptr(value: *mut Module, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_Module_ptr::Print(value, os);
}

pub unsafe fn UniversalPrint_Mutability(value: *const Mutability, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_Mutability::Print(value, os);
}

pub unsafe fn UniversalPrint_Ref_ptr(value: *mut Ref, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_Ref_ptr::Print(value, os);
}

pub unsafe fn UniversalPrint_Trap_ptr(value: *mut Trap, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_Trap_ptr::Print(value, os);
}

pub unsafe fn UniversalPrint_ValKind(value: *const ValKind, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_ValKind::Print(value, os);
}

pub unsafe fn PrintToString_bool(ret: *mut string, value: *const bool) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_bool::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_i8(ret: *mut string, value: *const i8) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_i8::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_const_i8_ptr(ret: *mut string, value: *const *const i8) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_const_i8_ptr::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_const_i32_ptr(ret: *mut string, value: *const *const i32) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_const_i32_ptr::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_f64(ret: *mut string, value: *const f64) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_f64::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_f32(ret: *mut string, value: *const f32) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_f32::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_SomeObject_ptr(ret: *mut string, value: *const *mut SomeObject) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_SomeObject_ptr::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_i32(ret: *mut string, value: *const i32) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_i32::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_isize(ret: *mut string, value: *const isize) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_isize::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_nullopt_t(ret: *mut string, value: *const nullopt_t) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_nullopt_t::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_mutrtcvoid(ret: *mut string, value: *const *mut rt::c_void) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_mutrtcvoid::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_optional_f64(ret: *mut string, value: *const optional_f64) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_optional_f64::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_unique_ptr_Frame_destroyer(ret: *mut string, value: *const unique_ptr_Frame_destroyer) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_unique_ptr_Frame_destroyer::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_unique_ptr_Func_destroyer(ret: *mut string, value: *const unique_ptr_Func_destroyer) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_unique_ptr_Func_destroyer::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_unique_ptr_Instance_destroyer(
    ret: *mut string,
    value: *const unique_ptr_Instance_destroyer,
) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_unique_ptr_Instance_destroyer::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_unique_ptr_Ref_destroyer(ret: *mut string, value: *const unique_ptr_Ref_destroyer) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_unique_ptr_Ref_destroyer::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_unique_ptr_Trap_destroyer(ret: *mut string, value: *const unique_ptr_Trap_destroyer) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_unique_ptr_Trap_destroyer::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_u32(ret: *mut string, value: *const u32) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_u32::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_usize(ret: *mut string, value: *const usize) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_usize::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_TimeDelta(ret: *mut string, value: *const TimeDelta) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_TimeDelta::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_void_ptr(ret: *mut string, value: *const *mut rt::c_void) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_void_ptr::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_ExternKind(ret: *mut string, value: *const ExternKind) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_ExternKind::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Instance_ptr(ret: *mut string, value: *const *mut Instance) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_Instance_ptr::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Module_ptr(ret: *mut string, value: *const *mut Module) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_Module_ptr::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Mutability(ret: *mut string, value: *const Mutability) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_Mutability::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Ref_ptr(ret: *mut string, value: *const *mut Ref) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_Ref_ptr::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_Trap_ptr(ret: *mut string, value: *const *mut Trap) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_Trap_ptr::Print(*value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_ValKind(ret: *mut string, value: *const ValKind) {
    rt::large!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_ValKind::Print(value, (ss as *mut u8).add(16) as *mut ostream);
    stringstream::str__const(ret, ss);
}

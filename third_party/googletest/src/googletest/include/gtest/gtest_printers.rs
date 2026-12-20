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

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_char_traits_i8_u8, ostream,
};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, op_eq};
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::ios::ios_base;
use crate::lib::sstream::stringstream;
use crate::lib::string::{basic_string, wstring};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_get_T_1094_2d401, __Cr_tuple_39ed7};
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform::Stack_StackSlot;
use crate::src::base::strong_alias::{StrongAlias, op_shl};
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::tnode::TNode;
use crate::src::common::globals::ScopeType;
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType, op_shl_Type_ref};
use crate::src::objects::objects::op_shl_Tagged_Object;
use crate::src::objects::tagged::{ReadOnly, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49, internal_Tagged_c7fbf};
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::googletest::src::googletest::src::gtest_printers::{
    PrintBytesInObjectTo, PrintStringTo, PrintWideStringTo, internal_PrintTo_u8_ostream_ptr_f6d5c,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::Slices;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintToString_Flags_Property_u8, PrintToString_ScopeType, PrintToString_StackSlot, PrintToString_Tagged_Object,
    PrintToString_Tagged_Smi, PrintToString_Type, PrintToString_Value, PrintToString_ValueType,
    PrintToString_Vector_const_i32, PrintToString_Vector_i32, PrintToString_const_u8_ptr, PrintToString_const_void_ptr,
    PrintToString_i16, PrintToString_i8_ptr, PrintToString_optional_usize, PrintToString_string,
    PrintToString_string_view, PrintToString_u16, PrintToString_u8, PrintToString_u8_ptr, PrintTo_const_void_ptr,
    UniversalPrint_u8, testing_PrintToString_fn_fn_ref_1230_32067, testing_PrintToString_fn_fn_ref_1230_9fb1f,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{DerivedGCed, GCed};
use rt::offset_of;

/// Used to print an STL-style container when the user doesn't define
/// a PrintTo() for it.
///
/// NOTE: Since std::span does not have const_iterator until C++23, it would
/// fail IsContainerTest before C++23. However, IsContainerTest only uses
/// the presence of const_iterator to avoid treating iterators as containers
/// because of iterator::iterator. Which means std::span satisfies the *intended*
/// condition of IsContainerTest.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter {
    pub _empty: u8,
}

impl ContainerPrinter {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_PrintValue_T_ostream_ptr_174_a5925<const N: usize>(
        container: *const __Cr_array_b7f31<u8, N>,
        os: *mut ostream,
    ) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(
            __Cr_array_b7f31::<u8, N>::begin_const(container).__i_,
            __Cr_array_b7f31::<u8, N>::end_const(container).__i_,
        ) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            UniversalPrint_u8(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }

    #[inline]
    pub unsafe fn internal_PrintValue_T_ostream_ptr_174_37fd1<T: Copy>(
        container: *const ZoneVector<*mut T>,
        os: *mut ostream,
    ) {
        let kMaxCount: usize = 32; // The maximum number of elements to print.
        op_shl_char_traits_i8(os, b'{' as i8);
        let mut count: usize = 0;
        for elem in rt::each(ZoneVector::<*mut T>::begin_const(container), ZoneVector::<*mut T>::end_const(container)) {
            if count > 0 {
                op_shl_char_traits_i8(os, b',' as i8);
                if count == kMaxCount {
                    // Enough has been printed.
                    op_shl_char_traits_i8_i8_ptr(os, c" ...".as_ptr());
                    break;
                }
            }
            op_shl_char_traits_i8(os, b' ' as i8);
            // We cannot call PrintTo(elem, os) here as PrintTo() doesn't
            // handle `elem` being a native array.
            internal_UniversalPrint_T_ostream_ptr_1190_3fe17::<T>(*elem, os);
            count = count.wrapping_add(1);
        }
        if count > 0 {
            op_shl_char_traits_i8(os, b' ' as i8);
        }
        op_shl_char_traits_i8(os, b'}' as i8);
    }
}

/// Used to print a pointer that is neither a char pointer nor a member
/// pointer, when the user doesn't define PrintTo() for it.  (A member
/// variable pointer or member function pointer doesn't really point to
/// a location in the address space.  Their representation is
/// implementation-defined.  Therefore they will be printed as raw
/// bytes.)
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
    pub unsafe fn internal_PrintValue_T_ostream_ptr_223_b4b83<T: Copy>(p: *mut T, os: *mut ostream) {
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
    pub unsafe fn internal_PrintValue_T_ostream_ptr_223_6d2ff<T: Copy>(p: *const T, os: *mut ostream) {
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamPrinter {
    pub _empty: u8,
}

impl StreamPrinter {
    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_fe863(
        value: u8,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_char_traits_i8_u8(os, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_563e3<T: Copy>(
        value: *const BasicCrossThreadPersistent<DerivedGCed, T>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_void_ptr(
            os,
            BasicCrossThreadPersistent::<DerivedGCed, T>::to_DerivedGCed_ptr(value) as *const rt::c_void,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_20d57<T: Copy>(
        value: *const BasicCrossThreadPersistent<GCed, T>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_void_ptr(os, BasicCrossThreadPersistent::<GCed, T>::to_GCed_ptr(value) as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_42b0b<
        T: Copy,
        U: Copy,
        V: Copy,
    >(
        value: *const BasicMember<T, U, V>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_void_ptr(os, <BasicMember<T, U, V>>::to_GCed_ptr(value) as *const rt::c_void);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_63bcb<T: Copy>(
        value: *const BasicPersistent<DerivedGCed, T>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_void_ptr(os, BasicPersistent::<DerivedGCed, T>::to_DerivedGCed_ptr(value) as *const rt::c_void);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_69759<T: Copy>(
        value: *const BasicPersistent<GCed, T>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_void_ptr(os, BasicPersistent::<GCed, T>::to_GCed_ptr(value) as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_c5329(
        value: i32,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_i32(os, value);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_8c6c7(
        value: isize,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_isize(os, value);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_bd879(
        value: u32,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_i32(os, value as i32);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_ebf61(
        value: Flags<u32>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_u32(os, value.to_u32());
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_19d91<T: Copy>(
        value: *const StrongAlias<T, u32>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl::<T>(os, value);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_a34a5<T: Copy>(
        value: TNode<T>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        ostream::op_shl_void_ptr(os, value.to_Node_ptr() as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_8df39<T: Copy>(
        value: internal_Tagged_c3d49<T>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_Tagged_Object(os, Tagged_Object::new_TaggedImpl_1_usize(value.base.base));
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_4a2a1<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_Tagged_Object(os, Tagged_Object::new_TaggedImpl_1_usize(value.base.base.base));
    }

    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_3365b<T: Copy>(
        value: *const T,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        op_shl_Type_ref(os, value as *const Type);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_68867<
        const N: usize,
    >(
        value: *const Slices<WordType<N>>,
        os: *mut ostream,
    ) {
        // Call streaming operator found by ADL, possibly with implicit conversions
        // of the arguments.
        crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::op_shl::<N>(os, value);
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
    /// Since T has no << operator or PrintTo() but can be implicitly
    /// converted to intmax_t, we print it as an intmax_t.
    ///
    /// Most likely T is an enum type (either named or unnamed), in which
    /// case printing it as an integer is the desired behavior.  In case
    /// T is not an enum, printing it as an integer is the best we can do
    /// given that it has no user-defined printer.
    #[inline]
    pub unsafe fn PrintValue(value: isize, os: *mut ostream) { ostream::op_shl_isize(os, value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawBytesPrinter {
    pub _empty: u8,
}

impl RawBytesPrinter {
    /// SFINAE on `sizeof` to make sure we have a complete type.
    #[inline]
    pub unsafe fn PrintValue<T: Copy>(value: *const T, os: *mut ostream) {
        // Load bearing cast to void* to support iOS
        PrintBytesInObjectTo(value as *const u8, size_of::<T>(), os);
    }
}

/// Select the best printer in the following order:
///  - Print containers (they have begin/end/etc).
///  - Print function pointers.
///  - Print object pointers.
///  - Print protocol buffers.
///  - Use the stream operator, if available.
///  - Print types convertible to intmax_t.
///  - Print types convertible to StringView, if available.
///  - Fallback to printing the raw bytes of the object.
pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_b2daf<T: Copy>(value: *mut T, os: *mut ostream) {
    PointerPrinter::internal_PrintValue_T_ostream_ptr_223_b4b83::<T>(value, os);
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_d2265<T: Copy>(value: *const T, os: *mut ostream) {
    RawBytesPrinter::PrintValue::<T>(value, os);
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_63315<T: Copy>(value: *const T, os: *mut ostream) {
    PointerPrinter::internal_PrintValue_T_ostream_ptr_223_6d2ff::<T>(value, os);
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_59671(value: u8, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_fe863(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_3ef6b<T: Copy>(
    value: *const BasicCrossThreadPersistent<DerivedGCed, T>,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_563e3::<T>(
        value, os,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_71f01<T: Copy>(
    value: *const BasicCrossThreadPersistent<GCed, T>,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_20d57::<T>(
        value, os,
    );
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_a44b1<T: Copy, U: Copy, V: Copy>(
    value: *const BasicMember<T, U, V>,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_42b0b::<T, U, V>(
        value, os,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_95aff<T: Copy>(
    value: *const BasicPersistent<DerivedGCed, T>,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_63bcb::<T>(
        value, os,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_3bb5f<T: Copy>(
    value: *const BasicPersistent<GCed, T>,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_69759::<T>(
        value, os,
    );
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_0a797(value: i32, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_c5329(value, os);
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_ee259(value: isize, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_8c6c7(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_43cf9<const N: usize>(
    value: *const __Cr_array_b7f31<u8, N>,
    os: *mut ostream,
) {
    ContainerPrinter::internal_PrintValue_T_ostream_ptr_174_a5925::<N>(value, os);
}

pub unsafe fn PrintWithFallback_u32(value: u32, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_u32_void_u32_ref_ostream_ptr_254_23f19(value, os);
}

pub unsafe fn PrintWithFallback_usize(value: usize, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_usize_void_usize_ref_ostream_ptr_254_d7724(value, os);
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_da99b(value: u32, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_bd879(value, os);
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_e6b41(value: Flags<u32>, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_ebf61(value, os);
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_066a5<T: Copy>(
    value: *const StrongAlias<T, u32>,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_19d91::<T>(
        value, os,
    );
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_5e1f3<T: Copy>(value: TNode<T>, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_a34a5::<T>(
        value, os,
    );
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_bce5f<T: Copy>(
    value: internal_Tagged_c3d49<T>,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_8df39::<T>(
        value, os,
    );
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_e0527<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_4a2a1::<T>(
        value, os,
    );
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_18d4d<T: Copy>(
    value: *const ZoneVector<*mut T>,
    os: *mut ostream,
) {
    ContainerPrinter::internal_PrintValue_T_ostream_ptr_174_37fd1::<T>(value, os);
}

pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_78bff<T: Copy>(value: *const T, os: *mut ostream) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_3365b::<T>(
        value, os,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintWithFallback_T_ostream_ptr_354_dcacb<const N: usize>(
    value: *const Slices<WordType<N>>,
    os: *mut ostream,
) {
    StreamPrinter::internal_stream_operator_without_lexical_name_lookup_PrintValue_T_ostream_ptr_254_68867::<N>(
        value, os,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn PrintWithFallback_fn_ref(value: Option<unsafe fn(*mut Visitor, *const rt::c_void)>, os: *mut ostream) {
    FunctionPointerPrinter::internal_PrintValue_fn_void_fn_ostream_ptr_209_32429(value, os);
}

pub unsafe fn PrintWithFallback_void_ptr(value: *mut rt::c_void, os: *mut ostream) {
    PointerPrinter::PrintValue_void(value, os);
}

// FormatForComparison<ToPrint, OtherOperand>::Format(value) formats a
// value of type ToPrint that is an operand of a comparison assertion
// (e.g. ASSERT_EQ).  OtherOperand is the type of the other operand in
// the comparison, and is used to help determine the best way to
// format the value.  In particular, when the value is a C string
// (char pointer) and the other operand is an STL string object, we
// want to format the C string as a string, since we know it is
// compared by value with the string object.  If the value is a char
// pointer but the other operand is not an STL string object, we don't
// know whether the pointer is supposed to point to a NUL-terminated
// string, and thus want to print it as a pointer to be safe.
//
// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

/// The default case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FormatForComparison_e6b9b {
    pub _empty: u8,
}

impl internal_FormatForComparison_e6b9b {
    #[inline]
    pub unsafe fn internal_Format_T_46ea9<T: Copy>(ret: *mut basic_string<i8>, value: *const *mut T) {
        testing_PrintToString_T_1230_e045f::<T>(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_32a01<ToPrint: Copy>(ret: *mut basic_string<i8>, value: *const ToPrint) {
        testing_PrintToString_T_1230_8bd81::<ToPrint>(ret, value);
    }

    #[inline]
    pub unsafe fn Format_bool_ref(ret: *mut basic_string<i8>, value: *const bool) { PrintToString_bool(ret, value); }

    #[inline]
    pub unsafe fn internal_Format_i8_ref_91559(ret: *mut basic_string<i8>, value: *const i8) {
        PrintToString_i8(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_6344d<T: Copy>(ret: *mut basic_string<i8>, value: *const *const T) {
        testing_PrintToString_T_1230_b400f::<T>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_u8_ptr_ref_dd7c5(ret: *mut basic_string<i8>, value: *const *const u8) {
        PrintToString_const_u8_ptr(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_void_ptr_ref_91a21(ret: *mut basic_string<i8>, value: *const *const rt::c_void) {
        PrintToString_const_void_ptr(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_c4c11(ret: *mut basic_string<i8>, value: *const u8) {
        testing_PrintToString_T_1230_f4de3(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_T_2026f<T: Copy>(
        ret: *mut basic_string<i8>,
        value: *const BasicCrossThreadPersistent<DerivedGCed, T>,
    ) {
        testing_PrintToString_T_1230_52415::<T>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_T_72a1b<T: Copy>(
        ret: *mut basic_string<i8>,
        value: *const BasicCrossThreadPersistent<GCed, T>,
    ) {
        testing_PrintToString_T_1230_1f121::<T>(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_b4e6d<T: Copy, U: Copy, V: Copy>(
        ret: *mut basic_string<i8>,
        value: *const BasicMember<T, U, V>,
    ) {
        testing_PrintToString_T_1230_b4d4f::<T, U, V>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_T_dd6b3<T: Copy>(
        ret: *mut basic_string<i8>,
        value: *const BasicPersistent<DerivedGCed, T>,
    ) {
        testing_PrintToString_T_1230_c20a5::<T>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_T_45903<T: Copy>(ret: *mut basic_string<i8>, value: *const BasicPersistent<GCed, T>) {
        testing_PrintToString_T_1230_9e1fd::<T>(ret, value);
    }

    #[inline]
    pub unsafe fn Format_f64_ref(ret: *mut basic_string<i8>, value: *const f64) { PrintToString_f64(ret, value); }

    #[inline]
    pub unsafe fn Format_i32_ref(ret: *mut basic_string<i8>, value: *const i32) {
        testing_PrintToString_T_1230_49503(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_a8923(ret: *mut basic_string<i8>, value: *const isize) {
        testing_PrintToString_T_1230_d274f(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_i16_ref(ret: *mut basic_string<i8>, value: *const i16) { PrintToString_i16(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_i8_ref_4fb7d(ret: *mut basic_string<i8>, value: *const i8) {
        crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::PrintToString_i8(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_T_377b9<const N: usize>(
        ret: *mut basic_string<i8>,
        value: *const __Cr_array_b7f31<u8, N>,
    ) {
        testing_PrintToString_T_1230_56ec9::<N>(ret, value);
    }

    #[inline]
    pub unsafe fn Format_nullopt_t_ref(ret: *mut basic_string<i8>, value: *const nullopt_t) {
        PrintToString_nullopt_t(ret, value);
    }

    #[inline]
    pub unsafe fn Format_mutrtcvoid_ref(ret: *mut basic_string<i8>, value: *const *mut rt::c_void) {
        PrintToString_mutrtcvoid(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_optional_usize_ref(ret: *mut basic_string<i8>, value: *const __Cr_optional_15d95<usize>) {
        PrintToString_optional_usize(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_10553<T: Copy>(ret: *mut basic_string<i8>, value: *const __Cr_optional_15d95<T>) {
        testing_PrintToString_T_1230_c9257::<T>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_string_ref(ret: *mut basic_string<i8>, value: *const basic_string<i8>) {
        PrintToString_string(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_string_view_ref(
        ret: *mut basic_string<i8>,
        value: *const basic_string_view<i8, char_traits_i8>,
    ) {
        PrintToString_string_view(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_86005<T: Copy, U: Copy>(
        ret: *mut basic_string<i8>,
        value: *const __Cr_unique_ptr_3dab3<T, U>,
    ) {
        testing_PrintToString_T_1230_3ff55::<T, U>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_u8_ptr_ref_887cf(ret: *mut basic_string<i8>, value: *const *mut u8) {
        PrintToString_u8_ptr(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_u8_ref(ret: *mut basic_string<i8>, value: *const u8) { PrintToString_u8(ret, value); }

    #[inline]
    pub unsafe fn internal_Format_u32_ref_1f357(ret: *mut basic_string<i8>, value: *const u32) {
        PrintToString_u32(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_usize_ref_bebdb(ret: *mut basic_string<i8>, value: *const usize) {
        PrintToString_usize(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_u16_ref(ret: *mut basic_string<i8>, value: *const u16) { PrintToString_u16(ret, value); }

    #[inline]
    pub unsafe fn internal_Format_T_9f8f5(ret: *mut basic_string<i8>, value: *const u32) {
        testing_PrintToString_T_1230_21667(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_39d97(ret: *mut basic_string<i8>, value: *const Flags<u32>) {
        testing_PrintToString_T_1230_0ceaf(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_Flags_Property_u8_ref(ret: *mut basic_string<i8>, value: *const Flags<u8>) {
        PrintToString_Flags_Property_u8(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_StackSlot_ref(ret: *mut basic_string<i8>, value: *const Stack_StackSlot) {
        PrintToString_StackSlot(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_07e9d<T: Copy>(ret: *mut basic_string<i8>, value: *const StrongAlias<T, u32>) {
        testing_PrintToString_T_1230_60b29::<T>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_Vector_const_i32_ref(ret: *mut basic_string<i8>, value: *const base_Vector_d161b<i32>) {
        PrintToString_Vector_const_i32(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_Vector_i32_ref(ret: *mut basic_string<i8>, value: *const base_Vector_02473<i32>) {
        PrintToString_Vector_i32(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_ScopeType_ref(ret: *mut basic_string<i8>, value: *const ScopeType) {
        PrintToString_ScopeType(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_b7ea5<T: Copy>(ret: *mut basic_string<i8>, value: *const internal_Tagged_c3d49<T>) {
        testing_PrintToString_T_1230_7cd19::<T>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_Tagged_Object_ref(ret: *mut basic_string<i8>, value: *const Tagged_Object) {
        PrintToString_Tagged_Object(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_db403<T: Copy>(
        ret: *mut basic_string<i8>,
        value: *const internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
    ) {
        testing_PrintToString_T_1230_ac377::<T>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_Tagged_Smi_ref(ret: *mut basic_string<i8>, value: *const Tagged_Smi) {
        PrintToString_Tagged_Smi(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_Value_ref(ret: *mut basic_string<i8>, value: *const IrOpcode_Value) {
        PrintToString_Value(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_T_124d7<ToPrint: Copy>(ret: *mut basic_string<i8>, value: *const ToPrint) {
        testing_PrintToString_T_1230_53b0f::<ToPrint>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_T_0a80f<const N: usize>(
        ret: *mut basic_string<i8>,
        value: *const Slices<WordType<N>>,
    ) {
        testing_PrintToString_T_1230_80e4d::<N>(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_Type_ref(ret: *mut basic_string<i8>, value: *const Type) { PrintToString_Type(ret, value); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_ValueType_ref(ret: *mut basic_string<i8>, value: *const ValueType) {
        PrintToString_ValueType(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_fn_ref_1ce9f(
        ret: *mut basic_string<i8>,
        value: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        testing_PrintToString_fn_fn_ref_1230_32067(ret, value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_fn_ref_e3c51(
        ret: *mut basic_string<i8>,
        value: *const Option<unsafe fn(*mut rt::c_void)>,
    ) {
        testing_PrintToString_fn_fn_ref_1230_9fb1f(ret, value);
    }

    #[inline]
    pub unsafe fn internal_Format_void_ptr_ref_e2055(ret: *mut basic_string<i8>, value: *const *mut rt::c_void) {
        PrintToString_void_ptr(ret, value);
    }

    #[inline]
    pub unsafe fn Format_f32_ref(ret: *mut basic_string<i8>, value: *const f32) { PrintToString_f32(ret, value); }

    #[inline]
    pub unsafe fn Format_optional_f64_ref(ret: *mut basic_string<i8>, value: *const __Cr_optional_15d95<f64>) {
        PrintToString_optional_f64(ret, value);
    }
}

/// Array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FormatForComparison_e8125<ToPrint, OtherOperand> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(ToPrint, OtherOperand)>,
}

pub type internal_FormatForComparison_i8_array_string_9bc0c =
    internal_FormatForComparison_e8125<[i8; 105], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_dc1a1 =
    internal_FormatForComparison_e8125<[i8; 10], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_5e076 =
    internal_FormatForComparison_e8125<[i8; 11], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_da1f9 =
    internal_FormatForComparison_e8125<[i8; 126], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_571af =
    internal_FormatForComparison_e8125<[i8; 12], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_e99f8 =
    internal_FormatForComparison_e8125<[i8; 13], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_bec13 =
    internal_FormatForComparison_e8125<[i8; 14], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_0a3ec =
    internal_FormatForComparison_e8125<[i8; 15], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_c8178 =
    internal_FormatForComparison_e8125<[i8; 161], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_view_3f2bd =
    internal_FormatForComparison_e8125<[i8; 16], basic_string_view<i8, char_traits_i8>>;

pub type internal_FormatForComparison_i8_array_string_72f04 =
    internal_FormatForComparison_e8125<[i8; 172], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_51ac6 =
    internal_FormatForComparison_e8125<[i8; 17], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_5bb90 =
    internal_FormatForComparison_e8125<[i8; 18], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_b6b22 =
    internal_FormatForComparison_e8125<[i8; 19], basic_string<i8>>;

pub type FormatForComparison_i8_array_const_i8_ptr = internal_FormatForComparison_e8125<[i8; 1], *const i8>;

pub type internal_FormatForComparison_i8_array_string_8fac4 =
    internal_FormatForComparison_e8125<[i8; 1], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_view_78c0b =
    internal_FormatForComparison_e8125<[i8; 1], basic_string_view<i8, char_traits_i8>>;

pub type internal_FormatForComparison_i8_array_string_7ed0a =
    internal_FormatForComparison_e8125<[i8; 20], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_34678 =
    internal_FormatForComparison_e8125<[i8; 21], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_0d121 =
    internal_FormatForComparison_e8125<[i8; 22], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_ec05a =
    internal_FormatForComparison_e8125<[i8; 23], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_f902d =
    internal_FormatForComparison_e8125<[i8; 24], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_30d4f =
    internal_FormatForComparison_e8125<[i8; 25], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_205d0 =
    internal_FormatForComparison_e8125<[i8; 26], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_c8db8 =
    internal_FormatForComparison_e8125<[i8; 27], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_06365 =
    internal_FormatForComparison_e8125<[i8; 28], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_3a0f9 =
    internal_FormatForComparison_e8125<[i8; 29], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_7ec5e =
    internal_FormatForComparison_e8125<[i8; 2], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_ec4fa =
    internal_FormatForComparison_e8125<[i8; 31], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_dbe0d =
    internal_FormatForComparison_e8125<[i8; 32], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_8605e =
    internal_FormatForComparison_e8125<[i8; 33], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_6a454 =
    internal_FormatForComparison_e8125<[i8; 35], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_d2316 =
    internal_FormatForComparison_e8125<[i8; 36], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_6a273 =
    internal_FormatForComparison_e8125<[i8; 37], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_077f9 =
    internal_FormatForComparison_e8125<[i8; 3], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_view_c54d4 =
    internal_FormatForComparison_e8125<[i8; 3], basic_string_view<i8, char_traits_i8>>;

pub type internal_FormatForComparison_i8_array_string_e9d64 =
    internal_FormatForComparison_e8125<[i8; 40], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_40ea4 =
    internal_FormatForComparison_e8125<[i8; 41], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_aee09 =
    internal_FormatForComparison_e8125<[i8; 42], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_e9869 =
    internal_FormatForComparison_e8125<[i8; 43], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_ef298 =
    internal_FormatForComparison_e8125<[i8; 44], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_d1826 =
    internal_FormatForComparison_e8125<[i8; 45], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_2b99b =
    internal_FormatForComparison_e8125<[i8; 46], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_8df94 =
    internal_FormatForComparison_e8125<[i8; 48], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_b2a8d =
    internal_FormatForComparison_e8125<[i8; 4], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_9390b =
    internal_FormatForComparison_e8125<[i8; 50], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_38fc1 =
    internal_FormatForComparison_e8125<[i8; 52], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_1e6aa =
    internal_FormatForComparison_e8125<[i8; 54], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_a5b01 =
    internal_FormatForComparison_e8125<[i8; 56], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_62b77 =
    internal_FormatForComparison_e8125<[i8; 57], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_ef82a =
    internal_FormatForComparison_e8125<[i8; 5], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_view_7a105 =
    internal_FormatForComparison_e8125<[i8; 5], basic_string_view<i8, char_traits_i8>>;

pub type internal_FormatForComparison_i8_array_string_019c6 =
    internal_FormatForComparison_e8125<[i8; 69], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_46812 =
    internal_FormatForComparison_e8125<[i8; 6], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_126b7 =
    internal_FormatForComparison_e8125<[i8; 70], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_235c1 =
    internal_FormatForComparison_e8125<[i8; 77], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_c6a20 =
    internal_FormatForComparison_e8125<[i8; 7], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_7dd21 =
    internal_FormatForComparison_e8125<[i8; 89], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_2c293 =
    internal_FormatForComparison_e8125<[i8; 8], basic_string<i8>>;

pub type internal_FormatForComparison_i8_array_string_view_6a2dc =
    internal_FormatForComparison_e8125<[i8; 8], basic_string_view<i8, char_traits_i8>>;

pub type internal_FormatForComparison_i8_array_string_5df06 =
    internal_FormatForComparison_e8125<[i8; 9], basic_string<i8>>;

pub type FormatForComparison_i32_array_const_i32_ptr = internal_FormatForComparison_e8125<[i32; 3], *const i32>;

pub type FormatForComparison_i32_array_i32_ptr = internal_FormatForComparison_e8125<[i32; 3], *mut i32>;

pub type FormatForComparison_u8_array_u8_ptr = internal_FormatForComparison_e8125<[u8; 17], *mut u8>;

pub type internal_FormatForComparison_u8_array_const_u8_ptr_92d3f =
    internal_FormatForComparison_e8125<[u8; 1], *const u8>;

pub type internal_FormatForComparison_u8_array_const_u8_ptr_6d5de =
    internal_FormatForComparison_e8125<[u8; 2], *const u8>;

pub type internal_FormatForComparison_u8_array_const_u8_ptr_484d0 =
    internal_FormatForComparison_e8125<[u8; 3], *const u8>;

pub type internal_FormatForComparison_u8_array_const_u8_ptr_2c011 =
    internal_FormatForComparison_e8125<[u8; 4], *const u8>;

pub type internal_FormatForComparison_u8_array_const_u8_ptr_b839b =
    internal_FormatForComparison_e8125<[u8; 5], *const u8>;

pub type internal_FormatForComparison_u8_array_const_u8_ptr_1f854 =
    internal_FormatForComparison_e8125<[u8; 6], *const u8>;

impl<const N: usize> internal_FormatForComparison_e8125<[i8; N], basic_string<i8>> {
    #[inline]
    pub unsafe fn internal_Format_i8_ptr_f31b5(ret: *mut basic_string<i8>, value: *const i8) {
        FormatForComparison_const_i8_ptr_string::Format(ret, value);
    }
}

impl<const N: usize, OtherOperand: Copy> internal_FormatForComparison_e8125<[i8; N], OtherOperand> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Format_i8_ptr_fff63(ret: *mut basic_string<i8>, value: *const i8) {
        internal_FormatForComparison_35d53::<OtherOperand>::Format(ret, value);
    }
}

impl<OtherOperand: Copy> internal_FormatForComparison_e8125<[i32; 3], OtherOperand> {
    #[inline]
    pub unsafe fn Format_i32_ptr(ret: *mut basic_string<i8>, value: *const i32) {
        internal_FormatForComparison_e6b9b::internal_Format_T_6344d::<i32>(ret, &raw const value);
    }
}

impl<const N: usize, OtherOperand: Copy> internal_FormatForComparison_e8125<[u8; N], OtherOperand> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format_u8_ptr(ret: *mut basic_string<i8>, value: *const u8) {
        internal_FormatForComparison_e6b9b::internal_Format_u8_ptr_ref_dd7c5(ret, &raw const value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FormatForComparison_ec469<OtherOperand> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<OtherOperand>,
}

impl<T: Copy> internal_FormatForComparison_ec469<*mut T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format(ret: *mut basic_string<i8>, value: *mut i8) {
        PrintToString_const_void_ptr(ret, &(value as *const rt::c_void));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FormatForComparison_35d53<OtherOperand> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<OtherOperand>,
}

impl<OtherOperand: Copy> internal_FormatForComparison_35d53<OtherOperand> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format(ret: *mut basic_string<i8>, value: *const i8) {
        PrintToString_const_void_ptr(ret, &(value as *const rt::c_void));
    }
}

pub type FormatForComparison_const_i8_ptr_string_view =
    internal_FormatForComparison_35d53<basic_string_view<i8, char_traits_i8>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_i8_ptr_string {
    pub _empty: u8,
}

impl FormatForComparison_i8_ptr_string {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Format(ret: *mut basic_string<i8>, value: *mut i8) { PrintToString_i8_ptr(ret, &raw const value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison_const_i8_ptr_string {
    pub _empty: u8,
}

impl FormatForComparison_const_i8_ptr_string {
    #[inline]
    pub unsafe fn Format(ret: *mut basic_string<i8>, value: *const i8) {
        PrintToString_const_i8_ptr(ret, &raw const value);
    }
}

/// Formats a comparison assertion (e.g. ASSERT_EQ, EXPECT_LT, and etc)
/// operand to be used in a failure message.  The type (but not value)
/// of the other operand may affect the format.  This allows us to
/// print a char* as a raw pointer when it is compared against another
/// char* or void*, and print it as a C string when it is compared
/// against an std::string object, for example.
///
/// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_403c5<T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *mut T,
    p2: U,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_46ea9::<T>(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_2a659<T1: Copy, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const T1,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_32a01::<T1>(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_bool_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const bool,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_bool_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_bb7e1<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *mut i8,
    p2: *const *mut T,
) {
    internal_FormatForComparison_ec469::<*mut T>::Format(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_i8_ref_T_465_f8613<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const i8,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_i8_ref_91559(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_i8_array_ref_string_ref_465<const N: usize>(
    ret: *mut basic_string<i8>,
    value: *const [i8; N],
    p2: *const basic_string<i8>,
) {
    internal_FormatForComparison_e8125::<[i8; N], basic_string<i8>>::internal_Format_i8_ptr_f31b5(
        ret,
        value as *const i8,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_i8_array_ref_T_465<const N: usize, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const [i8; N],
    p2: *const T2,
) {
    internal_FormatForComparison_e8125::<[i8; N], T2>::internal_Format_i8_ptr_fff63(ret, value as *const i8);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_f6457<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const i8,
    p2: *const T2,
) {
    internal_FormatForComparison_35d53::<T2>::Format(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_1868b<T: Copy, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *const T,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_6344d::<T>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_15985<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *const u8,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_u8_ptr_ref_dd7c5(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *const rt::c_void,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_void_ptr_ref_91a21(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_e151d<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const u8,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_c4c11(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_96d0f<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const BasicCrossThreadPersistent<DerivedGCed, T>,
    p2: *const BasicCrossThreadPersistent<GCed, T>,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_2026f::<T>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_66ecf<T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    value: *const BasicCrossThreadPersistent<GCed, T>,
    p2: U,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_72a1b::<T>(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_7fbcb<T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut basic_string<i8>,
    value: *const BasicMember<T, U, V>,
    p2: W,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_b4e6d::<T, U, V>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_5e549<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const BasicPersistent<DerivedGCed, T>,
    p2: *const BasicPersistent<GCed, T>,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_dd6b3::<T>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_dee53<T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    value: *const BasicPersistent<GCed, T>,
    p2: U,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_45903::<T>(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_f64_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const f64,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_f64_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_f32_f32(ret: *mut basic_string<i8>, value: *const f32, p2: *const f32) {
    internal_FormatForComparison_e6b9b::Format_f32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_i32_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const i32,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_i32_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_i32_array_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const [i32; 3],
    p2: *const T2,
) {
    internal_FormatForComparison_e8125::<[i32; 3], T2>::Format_i32_ptr(ret, value as *const i32);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_3bfab<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const isize,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_a8923(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_i16_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const i16,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_i16_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_i8_ref_T_465_3d12b<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const i8,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_i8_ref_4fb7d(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_44de3<const N: usize>(
    ret: *mut basic_string<i8>,
    value: *const __Cr_array_b7f31<u8, N>,
    p2: *const __Cr_array_b7f31<u8, N>,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_377b9::<N>(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_nullopt_t_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const nullopt_t,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_nullopt_t_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *mut rt::c_void,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_mutrtcvoid_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_optional_f64_nullopt_t(
    ret: *mut basic_string<i8>,
    value: *const __Cr_optional_15d95<f64>,
    p2: nullopt_t,
) {
    internal_FormatForComparison_e6b9b::Format_optional_f64_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_optional_usize_ref<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const __Cr_optional_15d95<usize>,
    p2: T,
) {
    internal_FormatForComparison_e6b9b::Format_optional_usize_ref(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_d78c5<T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    value: *const __Cr_optional_15d95<T>,
    p2: U,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_10553::<T>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_string_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const basic_string<i8>,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_string_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_string_view_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const basic_string_view<i8, char_traits_i8>,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_string_view_ref(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_T_mutrtcvoid_ref_465<T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    value: *const __Cr_unique_ptr_3dab3<T, U>,
    p2: *const *mut rt::c_void,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_86005::<T, U>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *mut u8,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_u8_ptr_ref_887cf(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_u8_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const u8,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_u8_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_u8_array_ref<const N: usize, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const [u8; N],
    p2: *const T2,
) {
    internal_FormatForComparison_e8125::<[u8; N], T2>::Format_u8_ptr(ret, value as *const u8);
}

pub unsafe fn FormatForComparisonFailureMessage_u32_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const u32,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_u32_ref_1f357(ret, value);
}

pub unsafe fn FormatForComparisonFailureMessage_usize_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const usize,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_usize_ref_bebdb(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_u16_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const u16,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_u16_ref(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_d99df<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const u32,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_9f8f5(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_1f887(
    ret: *mut basic_string<i8>,
    value: *const Flags<u32>,
    p2: *const Flags<u32>,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_39d97(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_Flags_Property_u8_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const Flags<u8>,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_Flags_Property_u8_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_StackSlot_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const Stack_StackSlot,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_StackSlot_ref(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_fae6f<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const StrongAlias<T, u32>,
    p2: *const StrongAlias<T, u32>,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_07e9d::<T>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_Vector_const_i32_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const base_Vector_d161b<i32>,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_Vector_const_i32_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_Vector_i32_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const base_Vector_02473<i32>,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_Vector_i32_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_ScopeType_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const ScopeType,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_ScopeType_ref(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_22d15<T: Copy, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const internal_Tagged_c3d49<T>,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_b7ea5::<T>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_Tagged_Object_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const Tagged_Object,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_Tagged_Object_ref(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_cbf3d<T: Copy, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_db403::<T>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_Tagged_Smi_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const Tagged_Smi,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_Tagged_Smi_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_Value_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const IrOpcode_Value,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_Value_ref(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_9291d<T1: Copy, T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const T1,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_124d7::<T1>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_FormatForComparisonFailureMessage_T_T_465_89c81<const N: usize>(
    ret: *mut basic_string<i8>,
    value: *const Slices<WordType<N>>,
    p2: *const WordType<N>,
) {
    internal_FormatForComparison_e6b9b::internal_Format_T_0a80f::<N>(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_Type_ref<const N: usize>(
    ret: *mut basic_string<i8>,
    value: *const Type,
    p2: *const FloatType<N>,
) {
    internal_FormatForComparison_e6b9b::Format_Type_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_ValueType_ref<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const ValueType,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::Format_ValueType_ref(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_fn_ref_fn_ref_465<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    p2: T,
) {
    internal_FormatForComparison_e6b9b::internal_Format_fn_ref_1ce9f(ret, value);
}

#[cfg(feature = "unittests")]
pub unsafe fn FormatForComparisonFailureMessage_fn_ref_T_465<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const Option<unsafe fn(*mut rt::c_void)>,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_fn_ref_e3c51(ret, value);
}

pub unsafe fn internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f<T2: Copy>(
    ret: *mut basic_string<i8>,
    value: *const *mut rt::c_void,
    p2: *const T2,
) {
    internal_FormatForComparison_e6b9b::internal_Format_void_ptr_ref_e2055(ret, value);
}

/// Prints the given value using the << operator if it has one;
/// otherwise prints the bytes in it.  This is what
/// UniversalPrinter<T>::Print() does when PrintTo() is not specialized
/// or overloaded for type T.
///
/// A user can override this behavior for a class type Foo by defining
/// an overload of PrintTo() in the namespace where Foo is defined.  We
/// give the user this option as sometimes defining a << operator for
/// Foo is not desirable (e.g. the coding style may prevent doing it,
/// or there is already a << operator but it doesn't do what the user
/// wants).
pub unsafe fn internal_PrintTo_T_ostream_ptr_492_aa231<T: Copy>(value: *mut T, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_b2daf::<T>(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_9f453<T: Copy>(value: *const T, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_d2265::<T>(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_b42d7<T: Copy>(value: *const T, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_63315::<T>(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_452e5(value: u8, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_59671(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintTo_T_ostream_ptr_492_35fa5<T: Copy>(
    value: *const BasicCrossThreadPersistent<DerivedGCed, T>,
    os: *mut ostream,
) {
    internal_PrintWithFallback_T_ostream_ptr_354_3ef6b::<T>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintTo_T_ostream_ptr_492_bbd53<T: Copy>(
    value: *const BasicCrossThreadPersistent<GCed, T>,
    os: *mut ostream,
) {
    internal_PrintWithFallback_T_ostream_ptr_354_71f01::<T>(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_fe4c1<T: Copy, U: Copy, V: Copy>(
    value: *const BasicMember<T, U, V>,
    os: *mut ostream,
) {
    internal_PrintWithFallback_T_ostream_ptr_354_a44b1::<T, U, V>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintTo_T_ostream_ptr_492_ec073<T: Copy>(
    value: *const BasicPersistent<DerivedGCed, T>,
    os: *mut ostream,
) {
    internal_PrintWithFallback_T_ostream_ptr_354_95aff::<T>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintTo_T_ostream_ptr_492_47f9d<T: Copy>(
    value: *const BasicPersistent<GCed, T>,
    os: *mut ostream,
) {
    internal_PrintWithFallback_T_ostream_ptr_354_3bb5f::<T>(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_edd59(value: i32, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_0a797(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_197b7(value: isize, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_ee259(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintTo_T_ostream_ptr_492_5dd1f<const N: usize>(
    value: *const __Cr_array_b7f31<u8, N>,
    os: *mut ostream,
) {
    internal_PrintWithFallback_T_ostream_ptr_354_43cf9::<N>(value, os);
}

pub unsafe fn PrintTo_u32(value: u32, os: *mut ostream) { PrintWithFallback_u32(value, os); }

pub unsafe fn PrintTo_usize(value: usize, os: *mut ostream) { PrintWithFallback_usize(value, os); }

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_aaf31(value: u32, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_da99b(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_6e799(value: Flags<u32>, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_e6b41(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_d0c7b<T: Copy>(value: *const StrongAlias<T, u32>, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_066a5::<T>(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_e2317<T: Copy>(value: TNode<T>, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_5e1f3::<T>(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_6fc51<T: Copy>(value: internal_Tagged_c3d49<T>, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_bce5f::<T>(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_43273<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
    os: *mut ostream,
) {
    internal_PrintWithFallback_T_ostream_ptr_354_e0527::<T>(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_70ddf<T: Copy>(value: *const ZoneVector<*mut T>, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_18d4d::<T>(value, os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_492_e473b<T: Copy>(value: *const T, os: *mut ostream) {
    internal_PrintWithFallback_T_ostream_ptr_354_78bff::<T>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_PrintTo_T_ostream_ptr_492_2f07d<const N: usize>(
    value: *const Slices<WordType<N>>,
    os: *mut ostream,
) {
    internal_PrintWithFallback_T_ostream_ptr_354_dcacb::<N>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn PrintTo_fn_ref(value: Option<unsafe fn(*mut Visitor, *const rt::c_void)>, os: *mut ostream) {
    PrintWithFallback_fn_ref(value, os);
}

pub unsafe fn PrintTo_void_ptr(value: *mut rt::c_void, os: *mut ostream) { PrintWithFallback_void_ptr(value, os); }

#[inline]
pub unsafe fn PrintTo(c: i8, os: *mut ostream) {
    // When printing a plain char, we always treat it as unsigned.  This
    // way, the output won't be affected by whether the compiler thinks
    // char is signed or not.
    internal_PrintTo_u8_ostream_ptr_f6d5c(c as u8, os);
}

/// Overloads for other simple built-in types.
#[inline]
pub unsafe fn PrintTo_bool(x: bool, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, if x { c"true".as_ptr() } else { c"false".as_ptr() });
}

/// The default resolution used to print floating-point values uses only
/// 6 digits, which can be confusing if a test compares two values whose
/// difference lies in the 7th digit.  So we'd like to print out numbers
/// in full precision.
/// However if the value is something simple like 1.1, full will print a
/// long string like 1.100000001 due to floating-point numbers not using
/// a base of 10.  This routiune returns an appropriate resolution for a
/// given floating-point number, that is, 6 if it will be accurate, or a
/// max_digits10 value (full precision) if it won't,  for values between
/// 0.0001 and one million.
/// It does this by computing what those digits would be (by multiplying
/// by an appropriate power of 10), then dividing by that power again to
/// see if gets the original value back.
/// A similar algorithm applies for values larger than one million; note
/// that for those values, we must divide to get a six-digit number, and
/// then multiply to possibly get the original value again.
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
            // 100,000 to 999,999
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
            // 1,000,000,000 to 9,999,999,999
            divfor6 = 1e04;
        } else if val >= 1e8 {
            // 100,000,000 to 999,999,999
            divfor6 = 1e03;
        } else if val >= 1e7 {
            // 10,000,000 to 99,999,999
            divfor6 = 1e02;
        } else if val >= 1e6 {
            // 1,000,000 to 9,999,999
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
            // 100,000 to 999,999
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
            // 1,000,000,000 to 9,999,999,999
            divfor6 = 1e04;
        } else if val >= 1e8f64 as f32 {
            // 100,000,000 to 999,999,999
            divfor6 = 1e03;
        } else if val >= 1e7f64 as f32 {
            // 10,000,000 to 99,999,999
            divfor6 = 1e02;
        } else if val >= 1e6f64 as f32 {
            // 1,000,000 to 9,999,999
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

#[inline]
pub unsafe fn PrintTo_i8_ptr(s: *mut i8, os: *mut ostream) {
    crate::third_party::googletest::src::googletest::src::gtest_printers::PrintTo_i8_ptr(s, os);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_PrintTo_u8_ptr_ostream_ptr_fe65d(s: *const u8, os: *mut ostream) {
    PrintTo_const_void_ptr(s as *const rt::c_void, os);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_PrintTo_u8_ptr_ostream_ptr_d578b(s: *mut u8, os: *mut ostream) {
    PrintTo_const_void_ptr(s as *const rt::c_void, os);
}

#[inline]
pub unsafe fn PrintTo_string_ref(s: *const basic_string<i8>, os: *mut ostream) {
    PrintStringTo(<basic_string<i8>>::to_string_view(s), os);
}

#[inline]
pub unsafe fn PrintTo_string_view(s: basic_string_view<i8, char_traits_i8>, os: *mut ostream) { PrintStringTo(s, os); }

#[inline]
pub unsafe fn PrintTo_wstring_ref(s: *const wstring, os: *mut ostream) {
    PrintWideStringTo(wstring::to_wstring_view(s), os);
}

#[inline]
pub unsafe fn PrintTo_mutrtcvoid(p1: *mut rt::c_void, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(nullptr)".as_ptr());
}

pub unsafe fn PrintSmartPointer<T: Copy, U: Copy>(ptr: *const __Cr_unique_ptr_3dab3<T, U>, os: *mut ostream, p3: i32) {
    if op_eq::<T, U>(*ptr, std::ptr::null_mut::<rt::c_void>()) {
        op_shl_char_traits_i8_i8_ptr(os, c"(nullptr)".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"(ptr = ".as_ptr()),
                (*ptr).get() as *const rt::c_void,
            ),
            c", value = ".as_ptr(),
        );
        internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_430ab::<T>((*ptr).op_deref(), os);
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

pub unsafe fn PrintTo_T_ostream_ptr_800<T: Copy, D: Copy>(ptr: *const __Cr_unique_ptr_3dab3<T, D>, os: *mut ostream) {
    PrintSmartPointer::<T, D>(ptr, os, 0);
}

pub unsafe fn internal_PrintTupleTo_T_integral_constant_usize_1_ostream_ptr_851_d83fd<T: Copy>(
    t: *const __Cr_tuple_39ed7<T>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_430ab::<T>(__Cr_get_T_1094_2d401::<T>(t), os);
}

pub unsafe fn internal_PrintTupleTo_T_integral_constant_usize_1_ostream_ptr_851_10e9b<T: Copy>(
    t: *const __Cr_tuple_39ed7<*mut T>,
    p2: integral_constant<usize>,
    os: *mut ostream,
) {
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<T>(*__Cr_get_T_1094_2d401::<*mut T>(t), os);
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_864_4feb3<Types0: Copy>(
    t: *const __Cr_tuple_39ed7<Types0>,
    os: *mut ostream,
) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    internal_PrintTupleTo_T_integral_constant_usize_1_ostream_ptr_851_d83fd::<Types0>(
        t,
        rt::zeroed!(integral_constant<usize>),
        os,
    );
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn internal_PrintTo_T_ostream_ptr_864_fb0f1<T: Copy>(t: *const __Cr_tuple_39ed7<*mut T>, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    internal_PrintTupleTo_T_integral_constant_usize_1_ostream_ptr_851_10e9b::<T>(
        t,
        rt::zeroed!(integral_constant<usize>),
        os,
    );
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

/// Overload for std::pair.
pub unsafe fn PrintTo_T_ostream_ptr_872(value: *const pair<i32, i32>, os: *mut ostream) {
    op_shl_char_traits_i8(os, b'(' as i8);
    // We cannot use UniversalPrint(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_17e77((*value).first, os);
    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_17e77((*value).second, os);
    op_shl_char_traits_i8(os, b')' as i8);
}

/// Implements printing a non-reference type T by letting the compiler
/// pick the right overload of PrintTo() for T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_UniversalPrinter_13655 {
    pub _empty: u8,
}

impl internal_UniversalPrinter_13655 {
    /// Note: we deliberately don't call this PrintTo(), as that name
    /// conflicts with ::testing::internal::PrintTo in the body of the
    /// function.
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_68c55<T: Copy>(value: *mut T, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_aa231::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_430ab<T: Copy>(value: *const T, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_9f453::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_8e44f<T: Copy>(value: *const T, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_b42d7::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_3d923(value: u8, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_452e5(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_53fd7<T: Copy>(
        value: *const BasicCrossThreadPersistent<DerivedGCed, T>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_35fa5::<T>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_4b60d<T: Copy>(
        value: *const BasicCrossThreadPersistent<GCed, T>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_bbd53::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_eeeff<T: Copy, U: Copy, V: Copy>(
        value: *const BasicMember<T, U, V>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_fe4c1::<T, U, V>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_24d59<T: Copy>(
        value: *const BasicPersistent<DerivedGCed, T>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_ec073::<T>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_1319d<T: Copy>(
        value: *const BasicPersistent<GCed, T>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_47f9d::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_17e77(value: i32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_edd59(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_c0033(value: isize, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_197b7(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_558c9<const N: usize>(
        value: *const __Cr_array_b7f31<u8, N>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_5dd1f::<N>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_61ad1(value: *const pair<i32, i32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_T_ostream_ptr_872(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_5cf45<T: Copy>(value: *const __Cr_tuple_39ed7<T>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_864_4feb3::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_4d725<T: Copy>(
        value: *const __Cr_tuple_39ed7<*mut T>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_864_fb0f1::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_b2489<T: Copy, U: Copy>(
        value: *const __Cr_unique_ptr_3dab3<T, U>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_T_ostream_ptr_800::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_37247(value: u32, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_aaf31(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_4957f(value: Flags<u32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_6e799(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_dc19f<T: Copy>(value: *const StrongAlias<T, u32>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_d0c7b::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_dada7<T: Copy>(value: TNode<T>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_e2317::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_4937b<T: Copy>(value: internal_Tagged_c3d49<T>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_6fc51::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_78469<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_43273::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_67e4b<T: Copy>(value: *const ZoneVector<*mut T>, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_70ddf::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_d7e71<T: Copy>(value: *const T, os: *mut ostream) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_e473b::<T>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_077f3<const N: usize>(
        value: *const Slices<WordType<N>>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        internal_PrintTo_T_ostream_ptr_492_2f07d::<N>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_fn_ref_ostream_ptr_99537(
        value: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        os: *mut ostream,
    ) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        PrintTo_fn_ref(value, os);
    }

    #[inline]
    pub unsafe fn Print_bool_ref(value: bool, os: *mut ostream) {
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

    #[inline]
    pub unsafe fn internal_Print_i8_ref_ostream_ptr_0de4f(value: i8, os: *mut ostream) {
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

    #[inline]
    pub unsafe fn Print_f64_ref(value: f64, os: *mut ostream) {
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

    #[inline]
    pub unsafe fn Print_f32_ref(value: f32, os: *mut ostream) {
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

    #[inline]
    pub unsafe fn Print_mutrtcvoid_ref(value: *const *mut rt::c_void, os: *mut ostream) {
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

    #[inline]
    pub unsafe fn Print_string_ref(value: *const basic_string<i8>, os: *mut ostream) {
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

    #[inline]
    pub unsafe fn Print_wstring_ref(value: *const wstring, os: *mut ostream) {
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

    #[inline]
    pub unsafe fn internal_Print_u32_ref_ostream_ptr_ff024(value: u32, os: *mut ostream) {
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

    #[inline]
    pub unsafe fn internal_Print_usize_ref_ostream_ptr_67c53(value: usize, os: *mut ostream) {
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

    #[inline]
    pub unsafe fn internal_Print_void_ptr_ref_ostream_ptr_55941(value: *mut rt::c_void, os: *mut ostream) {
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

/// Printer for std::optional
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_UniversalPrinter_b752d<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> internal_UniversalPrinter_b752d<__Cr_optional_15d95<T>> {
    #[inline]
    pub unsafe fn Print(value: *const __Cr_optional_15d95<T>, os: *mut ostream) {
        if !(*value).__Cr_to_bool_const_b2e93() {
            UniversalPrint_nullopt_t(nullopt, os);
        } else {
            op_shl_char_traits_i8(os, b'(' as i8);
            internal_UniversalPrint_T_ostream_ptr_1190_6190b::<T>(
                __Cr_optional_15d95::<T>::__Cr_op_deref_const_d5249(value),
                os,
            );
            op_shl_char_traits_i8(os, b')' as i8);
        }
    }
}

impl internal_UniversalPrinter_b752d<__Cr_optional_15d95<f64>> {
    #[inline]
    pub unsafe fn Print_optional_f64_ref(value: *const __Cr_optional_15d95<f64>, os: *mut ostream) {
        if !(*value).__Cr_to_bool_const_b2e93() {
            UniversalPrint_nullopt_t(nullopt, os);
        } else {
            op_shl_char_traits_i8(os, b'(' as i8);
            UniversalPrint_f64(*__Cr_optional_15d95::<f64>::__Cr_op_deref_const_d5249(value), os);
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

// Prints a value tersely: for a reference type, the referenced value
// (but not the address) is printed; for a (const) char pointer, the
// NUL-terminated string (but not the pointer) is printed.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter {
    pub _empty: u8,
}

impl UniversalTersePrinter {
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_8c875<T: Copy>(value: *mut T, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_3fe17::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_dbf15<T: Copy>(value: *const T, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_6190b::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_114ef<T: Copy>(value: *const T, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_902b7::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_9ea8d(value: u8, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_f9a4f(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_80e29<T: Copy>(
        value: *const BasicCrossThreadPersistent<DerivedGCed, T>,
        os: *mut ostream,
    ) {
        internal_UniversalPrint_T_ostream_ptr_1190_7a24d::<T>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_93d6d<T: Copy>(
        value: *const BasicCrossThreadPersistent<GCed, T>,
        os: *mut ostream,
    ) {
        internal_UniversalPrint_T_ostream_ptr_1190_1dcb7::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_38bef<T: Copy, U: Copy, V: Copy>(
        value: *const BasicMember<T, U, V>,
        os: *mut ostream,
    ) {
        internal_UniversalPrint_T_ostream_ptr_1190_dcdc5::<T, U, V>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_a19cb<T: Copy>(
        value: *const BasicPersistent<DerivedGCed, T>,
        os: *mut ostream,
    ) {
        internal_UniversalPrint_T_ostream_ptr_1190_f9649::<T>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_f2545<T: Copy>(
        value: *const BasicPersistent<GCed, T>,
        os: *mut ostream,
    ) {
        internal_UniversalPrint_T_ostream_ptr_1190_fd25b::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_7e1bb(value: i32, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_2a3ab(value: isize, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_19955(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_4e5af<const N: usize>(
        value: *const __Cr_array_b7f31<u8, N>,
        os: *mut ostream,
    ) {
        internal_UniversalPrint_T_ostream_ptr_1190_ca55d::<N>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_71e85<T: Copy>(value: *const __Cr_optional_15d95<T>, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_92de9::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_f0705<T: Copy, U: Copy>(
        value: *const __Cr_unique_ptr_3dab3<T, U>,
        os: *mut ostream,
    ) {
        internal_UniversalPrint_T_ostream_ptr_1190_d78e9::<T, U>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_ed0fd(value: u32, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_a8fc3(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_cd077(value: Flags<u32>, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_93d0d(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_b9ef9<T: Copy>(value: *const StrongAlias<T, u32>, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_d495d::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_ee595<T: Copy>(value: internal_Tagged_c3d49<T>, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_778c9::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_cf47b<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
        os: *mut ostream,
    ) {
        internal_UniversalPrint_T_ostream_ptr_1190_abf7b::<T>(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_9de45<T: Copy>(value: *const T, os: *mut ostream) {
        internal_UniversalPrint_T_ostream_ptr_1190_683b1::<T>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_T_ostream_ptr_38143<const N: usize>(
        value: *const Slices<WordType<N>>,
        os: *mut ostream,
    ) {
        internal_UniversalPrint_T_ostream_ptr_1190_4de61::<N>(value, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Print_fn_ref_ostream_ptr_e69f3(
        value: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        os: *mut ostream,
    ) {
        UniversalPrint_fn_ref(value, os);
    }

    #[inline]
    pub unsafe fn Print_bool_ref(value: bool, os: *mut ostream) { UniversalPrint_bool(value, os); }

    #[inline]
    pub unsafe fn internal_Print_i8_ref_ostream_ptr_ba96c(value: i8, os: *mut ostream) { UniversalPrint_i8(value, os); }

    #[inline]
    pub unsafe fn Print_f64_ref(value: f64, os: *mut ostream) { UniversalPrint_f64(value, os); }

    #[inline]
    pub unsafe fn Print_f32_ref(value: f32, os: *mut ostream) { UniversalPrint_f32(value, os); }

    #[inline]
    pub unsafe fn Print_nullopt_t_ref(value: nullopt_t, os: *mut ostream) { UniversalPrint_nullopt_t(value, os); }

    #[inline]
    pub unsafe fn Print_mutrtcvoid_ref(value: *const *mut rt::c_void, os: *mut ostream) {
        UniversalPrint_mutrtcvoid(value, os);
    }

    #[inline]
    pub unsafe fn Print_optional_f64_ref(value: *const __Cr_optional_15d95<f64>, os: *mut ostream) {
        UniversalPrint_optional_f64(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_u32_ref_ostream_ptr_67255(value: u32, os: *mut ostream) {
        UniversalPrint_u32(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_usize_ref_ostream_ptr_d4b5d(value: usize, os: *mut ostream) {
        UniversalPrint_usize(value, os);
    }

    #[inline]
    pub unsafe fn internal_Print_void_ptr_ref_ostream_ptr_c4410(value: *mut rt::c_void, os: *mut ostream) {
        UniversalPrint_void_ptr(value, os);
    }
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
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), str_, rt::zeroed!(allocator<i8>));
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
                wstring::ctor_0_i32_ptr(t_1.p(), str_, rt::zeroed!(allocator<i32>));
                UniversalPrint_wstring(t_1.live(), os);
            }
        }
    }
}

// Google Test - The Google C++ Testing and Mocking Framework
//
// This file implements a universal value printer that can print a
// value of any type T:
//
//   void ::testing::internal::UniversalPrinter<T>::Print(value, ostream_ptr);
//
// A user can teach this function how to print a class type T by
// defining either operator<<() or PrintTo() in the namespace that
// defines T.  More specifically, the FIRST defined function in the
// following list will be used (assuming T is defined in namespace
// foo):
//
//   1. foo::PrintTo(const T&, ostream*)
//   2. operator<<(ostream&, const T&) defined in either foo or the
//      global namespace.
// * Prefer AbslStringify(..) to operator<<(..), per https://abseil.io/tips/215.
// * Define foo::PrintTo(..) if the type already has AbslStringify(..), but an
//   alternative presentation in test results is of interest.
//
// However if T is an STL-style container then it is printed element-wise
// unless foo::PrintTo(const T&, ostream*) is defined. Note that
// operator<<() is ignored for container types.
//
// If none of the above is defined, it will print the debug string of
// the value if it is a protocol buffer, or print the raw bytes in the
// value otherwise.
//
// To aid debugging: when T is a reference type, the address of the
// value is also printed; when T is a (const) char pointer, both the
// pointer value and the NUL-terminated string it points to are
// printed.
//
// We also provide some convenient wrappers:
//
//   // Prints a value to a string.  For a (const or not) char
//   // pointer, the NUL-terminated string (but not the pointer) is
//   // printed.
//   std::string ::testing::PrintToString(const T& value);
//
//   // Prints a value tersely: for a reference type, the referenced
//   // value (but not the address) is printed; for a (const or not) char
//   // pointer, the NUL-terminated string (but not the pointer) is
//   // printed.
//   void ::testing::internal::UniversalTersePrint(const T& value, ostream*);
//
//   // Prints value using the type inferred by the compiler.  The difference
//   // from UniversalTersePrint() is that this function prints both the
//   // pointer and the NUL-terminated string for a (const or not) char pointer.
//   void ::testing::internal::UniversalPrint(const T& value, ostream*);
//
//   // Prints the fields of a tuple tersely to a string vector, one
//   // element for each field. Tuple support must be enabled in
//   // gtest-port.h.
//   std::vector<string> UniversalTersePrintTupleFieldsToStrings(
//       const Tuple& value);
//
// Known limitation:
//
// The print primitives print the elements of an STL-style container
// using the compiler-inferred type of *iter where iter is a
// const_iterator of the container.  When const_iterator is an input
// iterator but not a forward iterator, this inferred type may not
// match value_type, and the print output may be incorrect.  In
// practice, this is rarely a problem as for most containers
// const_iterator is a forward iterator.  We'll fix this if there's an
// actual need for it.  Note that this fix cannot rely on value_type
// being defined as many user-defined container types don't have
// value_type.

// IWYU pragma: private, include "gtest/gtest.h"
// IWYU pragma: friend gtest/.*
// IWYU pragma: friend gmock/.*

// Definitions in the internal* namespaces are subject to change without notice.
// DO NOT USE THEM IN USER CODE!

/// Prints a value using the type inferred by the compiler.  The
/// difference between this and UniversalTersePrint() is that for a
/// (const) char pointer, this prints both the pointer and the
/// NUL-terminated string.
pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_3fe17<T: Copy>(value: *mut T, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_68c55::<T>(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_6190b<T: Copy>(value: *const T, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_430ab::<T>(value, os);
}

pub unsafe fn UniversalPrint_bool(value: bool, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_bool_ref(value, os);
}

pub unsafe fn UniversalPrint_i8(value: i8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_i8_ref_ostream_ptr_0de4f(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_902b7<T: Copy>(value: *const T, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_8e44f::<T>(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_f9a4f(value: u8, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_3d923(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_7a24d<T: Copy>(
    value: *const BasicCrossThreadPersistent<DerivedGCed, T>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_53fd7::<T>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_1dcb7<T: Copy>(
    value: *const BasicCrossThreadPersistent<GCed, T>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_4b60d::<T>(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_dcdc5<T: Copy, U: Copy, V: Copy>(
    value: *const BasicMember<T, U, V>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_eeeff::<T, U, V>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_f9649<T: Copy>(
    value: *const BasicPersistent<DerivedGCed, T>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_24d59::<T>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_fd25b<T: Copy>(
    value: *const BasicPersistent<GCed, T>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_1319d::<T>(value, os);
}

pub unsafe fn UniversalPrint_f64(value: f64, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_f64_ref(value, os);
}

pub unsafe fn UniversalPrint_f32(value: f32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_f32_ref(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_3f3cd(value: i32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_17e77(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_19955(value: isize, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_c0033(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_ca55d<const N: usize>(
    value: *const __Cr_array_b7f31<u8, N>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_558c9::<N>(value, os);
}

pub unsafe fn UniversalPrint_nullopt_t(value: nullopt_t, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter_nullopt_t::Print(value, os);
}

pub unsafe fn UniversalPrint_mutrtcvoid(value: *const *mut rt::c_void, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_mutrtcvoid_ref(value, os);
}

pub unsafe fn UniversalPrint_optional_f64(value: *const __Cr_optional_15d95<f64>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_b752d::<__Cr_optional_15d95<f64>>::Print_optional_f64_ref(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_92de9<T: Copy>(
    value: *const __Cr_optional_15d95<T>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_b752d::<__Cr_optional_15d95<T>>::Print(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_9d097(value: *const pair<i32, i32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_61ad1(value, os);
}

pub unsafe fn UniversalPrint_string(value: *const basic_string<i8>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_string_ref(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_27115<T: Copy>(
    value: *const __Cr_tuple_39ed7<T>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_5cf45::<T>(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_78cab<T: Copy>(
    value: *const __Cr_tuple_39ed7<*mut T>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_4d725::<T>(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_d78e9<T: Copy, U: Copy>(
    value: *const __Cr_unique_ptr_3dab3<T, U>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_b2489::<T, U>(value, os);
}

pub unsafe fn UniversalPrint_wstring(value: *const wstring, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::Print_wstring_ref(value, os);
}

pub unsafe fn UniversalPrint_u32(value: u32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_u32_ref_ostream_ptr_ff024(value, os);
}

pub unsafe fn UniversalPrint_usize(value: usize, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_usize_ref_ostream_ptr_67c53(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_a8fc3(value: u32, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_37247(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_93d0d(value: Flags<u32>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_4957f(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_d495d<T: Copy>(
    value: *const StrongAlias<T, u32>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_dc19f::<T>(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_793d5<T: Copy>(value: TNode<T>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_dada7::<T>(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_778c9<T: Copy>(
    value: internal_Tagged_c3d49<T>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_4937b::<T>(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_abf7b<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_78469::<T>(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_789cb<T: Copy>(
    value: *const ZoneVector<*mut T>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_67e4b::<T>(value, os);
}

pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_683b1<T: Copy>(value: *const T, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_d7e71::<T>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_UniversalPrint_T_ostream_ptr_1190_4de61<const N: usize>(
    value: *const Slices<WordType<N>>,
    os: *mut ostream,
) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_077f3::<N>(value, os);
}

#[cfg(feature = "unittests")]
pub unsafe fn UniversalPrint_fn_ref(value: Option<unsafe fn(*mut Visitor, *const rt::c_void)>, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_fn_ref_ostream_ptr_99537(value, os);
}

pub unsafe fn UniversalPrint_void_ptr(value: *mut rt::c_void, os: *mut ostream) {
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    internal_UniversalPrinter_13655::internal_Print_void_ptr_ref_ostream_ptr_55941(value, os);
}

pub unsafe fn testing_PrintToString_T_1230_e045f<T: Copy>(ret: *mut basic_string<i8>, value: *const *mut T) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_8c875::<T>(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_8bd81<T: Copy>(ret: *mut basic_string<i8>, value: *const T) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_dbf15::<T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_bool(ret: *mut basic_string<i8>, value: *const bool) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_bool_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_i8(ret: *mut basic_string<i8>, value: *const i8) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_i8_ref_ostream_ptr_ba96c(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_const_i8_ptr(ret: *mut basic_string<i8>, value: *const *const i8) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_const_i8_ptr::Print(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_b400f<T: Copy>(ret: *mut basic_string<i8>, value: *const *const T) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_114ef::<T>(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_const_i32_ptr(ret: *mut basic_string<i8>, value: *const *const i32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter_const_i32_ptr::Print(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_f4de3(ret: *mut basic_string<i8>, value: *const u8) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_9ea8d(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

#[cfg(feature = "unittests")]
pub unsafe fn testing_PrintToString_T_1230_52415<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const BasicCrossThreadPersistent<DerivedGCed, T>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_80e29::<T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

#[cfg(feature = "unittests")]
pub unsafe fn testing_PrintToString_T_1230_1f121<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const BasicCrossThreadPersistent<GCed, T>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_93d6d::<T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_b4d4f<T: Copy, U: Copy, V: Copy>(
    ret: *mut basic_string<i8>,
    value: *const BasicMember<T, U, V>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_38bef::<T, U, V>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

#[cfg(feature = "unittests")]
pub unsafe fn testing_PrintToString_T_1230_c20a5<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const BasicPersistent<DerivedGCed, T>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_a19cb::<T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

#[cfg(feature = "unittests")]
pub unsafe fn testing_PrintToString_T_1230_9e1fd<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const BasicPersistent<GCed, T>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_f2545::<T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_f64(ret: *mut basic_string<i8>, value: *const f64) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_f64_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_f32(ret: *mut basic_string<i8>, value: *const f32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_f32_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_49503(ret: *mut basic_string<i8>, value: *const i32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_7e1bb(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_d274f(ret: *mut basic_string<i8>, value: *const isize) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_2a3ab(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

#[cfg(feature = "unittests")]
pub unsafe fn testing_PrintToString_T_1230_56ec9<const N: usize>(
    ret: *mut basic_string<i8>,
    value: *const __Cr_array_b7f31<u8, N>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_4e5af::<N>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_nullopt_t(ret: *mut basic_string<i8>, value: *const nullopt_t) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_nullopt_t_ref(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_mutrtcvoid(ret: *mut basic_string<i8>, value: *const *mut rt::c_void) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_mutrtcvoid_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_optional_f64(ret: *mut basic_string<i8>, value: *const __Cr_optional_15d95<f64>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::Print_optional_f64_ref(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_c9257<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const __Cr_optional_15d95<T>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_71e85::<T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_3ff55<T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    value: *const __Cr_unique_ptr_3dab3<T, U>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_f0705::<T, U>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_u32(ret: *mut basic_string<i8>, value: *const u32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_u32_ref_ostream_ptr_67255(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_usize(ret: *mut basic_string<i8>, value: *const usize) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_usize_ref_ostream_ptr_d4b5d(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_21667(ret: *mut basic_string<i8>, value: *const u32) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_ed0fd(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_0ceaf(ret: *mut basic_string<i8>, value: *const Flags<u32>) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_cd077(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_60b29<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const StrongAlias<T, u32>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_b9ef9::<T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_7cd19<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const internal_Tagged_c3d49<T>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_ee595::<T>(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_ac377<T: Copy>(
    ret: *mut basic_string<i8>,
    value: *const internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T>>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_cf47b::<T>(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn testing_PrintToString_T_1230_53b0f<T: Copy>(ret: *mut basic_string<i8>, value: *const T) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_9de45::<T>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

#[cfg(feature = "unittests")]
pub unsafe fn testing_PrintToString_T_1230_80e4d<const N: usize>(
    ret: *mut basic_string<i8>,
    value: *const Slices<WordType<N>>,
) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_T_ostream_ptr_38143::<N>(
        value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

pub unsafe fn PrintToString_void_ptr(ret: *mut basic_string<i8>, value: *const *mut rt::c_void) {
    rt::local!(ss, stringstream);
    stringstream::ctor(ss);
    let _ss = rt::guard(ss);
    UniversalTersePrinter::internal_Print_void_ptr_ref_ostream_ptr_c4410(
        *value,
        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    stringstream::str__const(ret, ss);
}

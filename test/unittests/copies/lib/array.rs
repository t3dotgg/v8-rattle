// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr};
use crate::lib::__utility::empty::__empty;
use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::lib::array::{array_i32_3, array_i32_4};
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::index::{OpIndex, V_Word32};
use crate::src::compiler::turboshaft::operations::Simd128UnaryOp_Kind;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::copies::lib::__algorithm::equal::equal_cd9a;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_MachineType_ptr, __wrap_iter_const_i32_ptr,
    __wrap_iter_const_i8_ptr_ptr, __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_u8_array;
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize_0_1, integer_sequence_usize_0_1_2_3_4, integer_sequence_usize_0_1_2_3_4_5,
    integer_sequence_usize_0_1_2_3_4_5_6,
};
use crate::src::copies::lib::array::{
    array_f32_4, array_f64_4, array_i32_10, array_i8_16, array_i8_21, array_isize_2, array_string_view_1, array_u8_16,
    array_u8_4, array_u8_8, array_usize_4,
};
use crate::src::handles::handles::{DirectHandle_Map, DirectHandle_Object};
use crate::src::regexp::regexp_ast::CharacterRange;
use crate::src::wasm::value_type::GenericKind;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::shared::copies::lib::array::{array_MachineType_0, array_MachineType_2};
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::compiler::run_variables_unittest::TestCase;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{TurboshaftBinop, TurboshaftComparison};
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_df47;
use crate::test_::unittests::copies::include::cppgc::visitor::EphemeronPair_EphemeronKey_EphemeronValue;
use crate::test_::unittests::copies::lib::__algorithm::equal::equal_2bf7;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_CompareEntry_ptr_c39c6, __Cr___wrap_iter_const_CompareEntry_ptr_d5130, __wrap_iter_4311,
    __wrap_iter_4e76, __wrap_iter_GCEpilogue_ptr, __wrap_iter_GenericKind_ptr, __wrap_iter_Kind_ptr,
    __wrap_iter_NonTrivial_i32_ptr, __wrap_iter_WasmOpcode_ptr, __wrap_iter_WasmValue_ptr, __wrap_iter_b11f,
    __wrap_iter_b422, __wrap_iter_const_GenericKind_ptr, __wrap_iter_const_TurboshaftComparison_ptr, __wrap_iter_f797,
    __wrap_iter_raw_view_ptr,
};
use crate::test_::unittests::copies::lib::__utility::integer_sequence::integer_sequence_usize_0_1_2_3_4_39ac;
use crate::test_::unittests::copies::lib::__utility::pair::{pair_CanonicalShuffle_d4ca, pair_CanonicalShuffle_d4f0};
use crate::test_::unittests::copies::src::compiler::persistent_map::{
    PersistentMap_i32_i32_FocusedTree, PersistentMap_i32_u32_bad_hash_FocusedTree,
};
use crate::test_::unittests::copies::src::wasm::function_body_decoder_impl::WasmFullDecoder_c1a8;
use crate::test_::unittests::heap::local_heap_unittest::GCEpilogue;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    TableOfRecentCompares_u16_CompareEntry, TableOfRecentCompares_u32_CompareEntry,
    TableOfRecentCompares_u8_CompareEntry, TableOfRecentCompares_usize_CompareEntry,
    TableOfRecentlyComparedBuffers_ComparedBufferEntry,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_1016 {
    pub __elems_: [i8; 1016],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_12 {
    pub __elems_: [i8; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_1 {
    pub __elems_: [i8; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_2048 {
    pub __elems_: [i8; 2048],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_3072 {
    pub __elems_: [i8; 3072],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_3 {
    pub __elems_: [i8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_4096 {
    pub __elems_: [i8; 4096],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_47 {
    pub __elems_: [i8; 47],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_4 {
    pub __elems_: [i8; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_7 {
    pub __elems_: [i8; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_80 {
    pub __elems_: [i8; 80],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_const_i8_ptr_4 {
    pub __elems_: [*const i8; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_e5f52 {
    pub __elems_: [*const PersistentMap_i32_i32_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_c08e1 {
    pub __elems_: [*const PersistentMap_i32_u32_bad_hash_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_100a {
    pub __elems_: [EphemeronPair_EphemeronKey_EphemeronValue; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_4c83 {
    pub __elems_: [BasicMember_df47; 16],
}

impl array_4c83 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                rt::local!(v_1, [BasicMember_df47; 16]);
                rt::construct_array(v_1 as *mut BasicMember_df47, 16usize, |e_2| *e_2 = BasicMember_df47::new());
                *v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_f64_2 {
    pub __elems_: [f64; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_f64_8 {
    pub __elems_: [f64; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_f32_16 {
    pub __elems_: [f32; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_f32_8 {
    pub __elems_: [f32; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_CompareEntry_4096 {
    pub __elems_: [TableOfRecentCompares_u8_CompareEntry; 4096],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_CompareEntry_1024 {
    pub __elems_: [TableOfRecentCompares_u32_CompareEntry; 1024],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_CompareEntry_512 {
    pub __elems_: [TableOfRecentCompares_usize_CompareEntry; 512],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_CompareEntry_2048 {
    pub __elems_: [TableOfRecentCompares_u16_CompareEntry; 2048],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ComparedBufferEntry_128 {
    pub __elems_: [TableOfRecentlyComparedBuffers_ComparedBufferEntry; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_fn_256 {
    pub __elems_: [Option<unsafe fn(*mut WasmFullDecoder_c1a8, WasmOpcode) -> i32>; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_11 {
    pub __elems_: [i32; 11],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_16 {
    pub __elems_: [i32; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_7 {
    pub __elems_: [i32; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_8 {
    pub __elems_: [i32; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_raw_view_16 {
    pub __elems_:
        [Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i16_16 {
    pub __elems_: [i16; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i16_8 {
    pub __elems_: [i16; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_32 {
    pub __elems_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_852e {
    pub __elems_: [pair_CanonicalShuffle_d4f0; 31],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_3a07 {
    pub __elems_: [pair_CanonicalShuffle_d4ca; 34],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_2 {
    pub __elems_: [string; 2],
}

impl rt::Destroy for array_string_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_string_2) { array_string_2::dtor(this) }
}

impl array_string_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut string, 2usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_3 {
    pub __elems_: [string; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_4 {
    pub __elems_: [string; 4],
}

impl rt::Destroy for array_string_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_string_4) { array_string_4::dtor(this) }
}

impl array_string_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut string, 4usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_7 {
    pub __elems_: [string; 7],
}

impl rt::Destroy for array_string_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_string_7) { array_string_7::dtor(this) }
}

impl array_string_7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut string, 7usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_unique_ptr_u8_array_17 {
    pub __elems_: [unique_ptr_u8_array; 17],
}

impl rt::Destroy for array_unique_ptr_u8_array_17 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_unique_ptr_u8_array_17) { array_unique_ptr_u8_array_17::dtor(this) }
}

impl array_unique_ptr_u8_array_17 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).__elems_ as *mut unique_ptr_u8_array, 17usize, |e_1| {
            *e_1 = unique_ptr_u8_array::new_default_delete_u8_array_0()
        });
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut unique_ptr_u8_array, 17usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_128 {
    pub __elems_: [u8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_13 {
    pub __elems_: [u8; 13],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_15 {
    pub __elems_: [u8; 15],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_19 {
    pub __elems_: [u8; 19],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_1 {
    pub __elems_: [u8; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_20 {
    pub __elems_: [u8; 20],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_21 {
    pub __elems_: [u8; 21],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_256 {
    pub __elems_: [u8; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_2 {
    pub __elems_: [u8; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_5 {
    pub __elems_: [u8; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_6 {
    pub __elems_: [u8; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_7 {
    pub __elems_: [u8; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_9 {
    pub __elems_: [u8; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u32_1 {
    pub __elems_: [u32; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u32_2 {
    pub __elems_: [u32; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u32_3 {
    pub __elems_: [u32; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u32_4 {
    pub __elems_: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u32_5 {
    pub __elems_: [u32; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u32_6 {
    pub __elems_: [u32; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_usize_12 {
    pub __elems_: [usize; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_usize_8 {
    pub __elems_: [usize; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u16_10 {
    pub __elems_: [u16; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u16_16 {
    pub __elems_: [u16; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u16_4 {
    pub __elems_: [u16; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_10 {
    pub __elems_: [NonTrivial_i32; 10],
}

impl rt::Destroy for array_NonTrivial_i32_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_10) { array_NonTrivial_i32_10::dtor(this) }
}

impl array_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 10usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_14 {
    pub __elems_: [NonTrivial_i32; 14],
}

impl rt::Destroy for array_NonTrivial_i32_14 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_14) { array_NonTrivial_i32_14::dtor(this) }
}

impl array_NonTrivial_i32_14 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 14usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_15 {
    pub __elems_: [NonTrivial_i32; 15],
}

impl rt::Destroy for array_NonTrivial_i32_15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_15) { array_NonTrivial_i32_15::dtor(this) }
}

impl array_NonTrivial_i32_15 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 15usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_17 {
    pub __elems_: [NonTrivial_i32; 17],
}

impl rt::Destroy for array_NonTrivial_i32_17 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_17) { array_NonTrivial_i32_17::dtor(this) }
}

impl array_NonTrivial_i32_17 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 17usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_19 {
    pub __elems_: [NonTrivial_i32; 19],
}

impl rt::Destroy for array_NonTrivial_i32_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_19) { array_NonTrivial_i32_19::dtor(this) }
}

impl array_NonTrivial_i32_19 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 19usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_2 {
    pub __elems_: [NonTrivial_i32; 2],
}

impl rt::Destroy for array_NonTrivial_i32_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_2) { array_NonTrivial_i32_2::dtor(this) }
}

impl array_NonTrivial_i32_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 2usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_3 {
    pub __elems_: [NonTrivial_i32; 3],
}

impl rt::Destroy for array_NonTrivial_i32_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_3) { array_NonTrivial_i32_3::dtor(this) }
}

impl array_NonTrivial_i32_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 3usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_4 {
    pub __elems_: [NonTrivial_i32; 4],
}

impl rt::Destroy for array_NonTrivial_i32_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_4) { array_NonTrivial_i32_4::dtor(this) }
}

impl array_NonTrivial_i32_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 4usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_5 {
    pub __elems_: [NonTrivial_i32; 5],
}

impl rt::Destroy for array_NonTrivial_i32_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_5) { array_NonTrivial_i32_5::dtor(this) }
}

impl array_NonTrivial_i32_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 5usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_7 {
    pub __elems_: [NonTrivial_i32; 7],
}

impl rt::Destroy for array_NonTrivial_i32_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_7) { array_NonTrivial_i32_7::dtor(this) }
}

impl array_NonTrivial_i32_7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 7usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_9 {
    pub __elems_: [NonTrivial_i32; 9],
}

impl rt::Destroy for array_NonTrivial_i32_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_NonTrivial_i32_9) { array_NonTrivial_i32_9::dtor(this) }
}

impl array_NonTrivial_i32_9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut NonTrivial_i32, 9usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_GCEpilogue_3 {
    pub __elems_: [GCEpilogue; 3],
}

impl rt::Destroy for array_GCEpilogue_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_GCEpilogue_3) { array_GCEpilogue_3::dtor(this) }
}

impl array_GCEpilogue_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).__elems_ as *mut GCEpilogue, 3usize, |e_1| GCEpilogue::ctor(e_1));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut GCEpilogue, 3usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DirectHandle_Map_7 {
    pub __elems_: [DirectHandle_Map; 7],
}

impl array_DirectHandle_Map_7 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                rt::local!(v_1, [DirectHandle_Map; 7]);
                rt::construct_array(v_1 as *mut DirectHandle_Map, 7usize, |e_2| *e_2 = DirectHandle_Map::new());
                *v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DirectHandle_Object_3 {
    pub __elems_: [DirectHandle_Object; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DirectHandle_Object_4 {
    pub __elems_: [DirectHandle_Object; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_10 {
    pub __elems_: [MachineType; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_11 {
    pub __elems_: [MachineType; 11],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_1 {
    pub __elems_: [MachineType; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_20 {
    pub __elems_: [MachineType; 20],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_32 {
    pub __elems_: [MachineType; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_3 {
    pub __elems_: [MachineType; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_4 {
    pub __elems_: [MachineType; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_5 {
    pub __elems_: [MachineType; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_8 {
    pub __elems_: [MachineType; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineType_9 {
    pub __elems_: [MachineType; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Simd128_2 {
    pub __elems_: [Simd128; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Simd128_3 {
    pub __elems_: [Simd128; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Simd128_4 {
    pub __elems_: [Simd128; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TestCase_11 {
    pub __elems_: [TestCase; 11],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TestCase_6 {
    pub __elems_: [TestCase; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_OpIndex_4 {
    pub __elems_: [OpIndex; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_RegisterRepresentation_4 {
    pub __elems_: [RegisterRepresentation; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Kind_4 {
    pub __elems_: [Simd128UnaryOp_Kind; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TurboshaftBinop_1 {
    pub __elems_: [TurboshaftBinop; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TurboshaftBinop_2 {
    pub __elems_: [TurboshaftBinop; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TurboshaftBinop_3 {
    pub __elems_: [TurboshaftBinop; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TurboshaftBinop_4 {
    pub __elems_: [TurboshaftBinop; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TurboshaftBinop_5 {
    pub __elems_: [TurboshaftBinop; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TurboshaftComparison_2 {
    pub __elems_: [TurboshaftComparison; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TurboshaftComparison_3 {
    pub __elems_: [TurboshaftComparison; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TurboshaftComparison_4 {
    pub __elems_: [TurboshaftComparison; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TurboshaftComparison_5 {
    pub __elems_: [TurboshaftComparison; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TurboshaftComparison_6 {
    pub __elems_: [TurboshaftComparison; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_V_Word32_1 {
    pub __elems_: [V_Word32; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_V_Word32_2 {
    pub __elems_: [V_Word32; 2],
}

impl array_V_Word32_2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([V_Word32; 2]);
                rt::construct_array(&raw mut v_1 as *mut V_Word32, 2usize, |e_2| *e_2 = V_Word32::new());
                v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_V_Word32_3 {
    pub __elems_: [V_Word32; 3],
}

impl array_V_Word32_3 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([V_Word32; 3]);
                rt::construct_array(&raw mut v_1 as *mut V_Word32, 3usize, |e_2| *e_2 = V_Word32::new());
                v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_V_Word32_4 {
    pub __elems_: [V_Word32; 4],
}

impl array_V_Word32_4 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([V_Word32; 4]);
                rt::construct_array(&raw mut v_1 as *mut V_Word32, 4usize, |e_2| *e_2 = V_Word32::new());
                v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_V_Word32_5 {
    pub __elems_: [V_Word32; 5],
}

impl array_V_Word32_5 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                rt::local!(v_1, [V_Word32; 5]);
                rt::construct_array(v_1 as *mut V_Word32, 5usize, |e_2| *e_2 = V_Word32::new());
                *v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_V_Word32_6 {
    pub __elems_: [V_Word32; 6],
}

impl array_V_Word32_6 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                rt::local!(v_1, [V_Word32; 6]);
                rt::construct_array(v_1 as *mut V_Word32, 6usize, |e_2| *e_2 = V_Word32::new());
                *v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_CharacterRange_1 {
    pub __elems_: [CharacterRange; 1],
}

impl array_CharacterRange_1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([CharacterRange; 1]);
                rt::construct_array(&raw mut v_1 as *mut CharacterRange, 1usize, |e_2| *e_2 = CharacterRange::new());
                v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_GenericKind_12 {
    pub __elems_: [GenericKind; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_10 {
    pub __elems_: [WasmOpcode; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_117 {
    pub __elems_: [WasmOpcode; 117],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_11 {
    pub __elems_: [WasmOpcode; 11],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_12 {
    pub __elems_: [WasmOpcode; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_1 {
    pub __elems_: [WasmOpcode; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_2 {
    pub __elems_: [WasmOpcode; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_3 {
    pub __elems_: [WasmOpcode; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_4 {
    pub __elems_: [WasmOpcode; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_50 {
    pub __elems_: [WasmOpcode; 50],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_7 {
    pub __elems_: [WasmOpcode; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcode_8 {
    pub __elems_: [WasmOpcode; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmValue_1 {
    pub __elems_: [WasmValue; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmValue_2 {
    pub __elems_: [WasmValue; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmValue_4 {
    pub __elems_: [WasmValue; 4],
}

impl array_100a {
    // iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_b11f { __wrap_iter_b11f::new(Self::data(this)) }
}

impl array_4c83 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_b422 { __wrap_iter_b422::new(Self::data(this)) }
}

impl array_raw_view_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_raw_view_ptr { __wrap_iter_raw_view_ptr::new(Self::data(this)) }
}

impl array_u8_20 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(Self::data(this)) }
}

impl array_u8_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(Self::data(this)) }
}

impl array_NonTrivial_i32_2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_NonTrivial_i32_ptr {
        __wrap_iter_NonTrivial_i32_ptr::new(Self::data(this))
    }
}

impl array_NonTrivial_i32_3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_NonTrivial_i32_ptr {
        __wrap_iter_NonTrivial_i32_ptr::new(Self::data(this))
    }
}

impl array_NonTrivial_i32_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_NonTrivial_i32_ptr {
        __wrap_iter_NonTrivial_i32_ptr::new(Self::data(this))
    }
}

impl array_GCEpilogue_3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_GCEpilogue_ptr {
        __wrap_iter_GCEpilogue_ptr::new(Self::data(this))
    }
}

impl array_MachineType_10 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_MachineType_11 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_MachineType_1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_MachineType_20 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_MachineType_2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_MachineType_3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_MachineType_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_MachineType_5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_MachineType_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_MachineType_9 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_Kind_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Kind_ptr { __wrap_iter_Kind_ptr::new(Self::data(this)) }
}

impl array_GenericKind_12 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_GenericKind_ptr {
        __wrap_iter_GenericKind_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_10 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_117 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_11 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_12 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_50 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_7 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmOpcode_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this))
    }
}

impl array_WasmValue_1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmValue_ptr {
        __wrap_iter_WasmValue_ptr::new(Self::data(this))
    }
}

impl array_WasmValue_2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmValue_ptr {
        __wrap_iter_WasmValue_ptr::new(Self::data(this))
    }
}

impl array_WasmValue_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmValue_ptr {
        __wrap_iter_WasmValue_ptr::new(Self::data(this))
    }
}

impl array_i8_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_i8_ptr {
        __wrap_iter_const_i8_ptr::__Cr_new_i8_ptr_4ee0c(Self::data_const(this))
    }
}

impl array_const_i8_ptr_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_i8_ptr_ptr {
        __wrap_iter_const_i8_ptr_ptr::new(Self::data(this))
    }
}

impl array_100a {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_4e76 { __wrap_iter_4e76::new(Self::data_const(this)) }
}

impl array_CompareEntry_1024 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr___wrap_iter_const_CompareEntry_ptr_c39c6 {
        __Cr___wrap_iter_const_CompareEntry_ptr_c39c6::new(Self::data(this))
    }
}

impl array_CompareEntry_512 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr___wrap_iter_const_CompareEntry_ptr_d5130 {
        __Cr___wrap_iter_const_CompareEntry_ptr_d5130::new(Self::data(this))
    }
}

impl array_i32_11 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_i32_ptr {
        __wrap_iter_const_i32_ptr::new(Self::data(this))
    }
}

impl array_i32_4 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_i32_ptr {
        __wrap_iter_const_i32_ptr::new(Self::data_const(this))
    }
}

impl array_852e {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_f797 { __wrap_iter_f797::new(Self::data(this)) }
}

impl array_3a07 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_4311 { __wrap_iter_4311::new(Self::data(this)) }
}

impl array_string_2 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_string_ptr {
        __wrap_iter_const_string_ptr::__Cr_new_string_ptr_97998(Self::data(this))
    }
}

impl array_string_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_string_ptr {
        __wrap_iter_const_string_ptr::__Cr_new_string_ptr_97998(Self::data(this))
    }
}

impl array_string_7 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_string_ptr {
        __wrap_iter_const_string_ptr::__Cr_new_string_ptr_97998(Self::data(this))
    }
}

impl array_u8_13 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this))
    }
}

impl array_u8_15 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this))
    }
}

impl array_u8_19 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this))
    }
}

impl array_u8_1 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this))
    }
}

impl array_u8_21 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this))
    }
}

impl array_u8_2 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this))
    }
}

impl array_u8_5 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this))
    }
}

impl array_u8_6 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this))
    }
}

impl array_u8_7 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this))
    }
}

impl array_u8_9 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this))
    }
}

impl array_u32_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u32_ptr {
        __wrap_iter_const_u32_ptr::new(Self::data(this))
    }
}

impl array_u16_10 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(Self::data_const(this))
    }
}

impl array_TurboshaftComparison_3 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_TurboshaftComparison_ptr {
        __wrap_iter_const_TurboshaftComparison_ptr::new(Self::data(this))
    }
}

impl array_TurboshaftComparison_5 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_TurboshaftComparison_ptr {
        __wrap_iter_const_TurboshaftComparison_ptr::new(Self::data(this))
    }
}

impl array_TurboshaftComparison_6 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_TurboshaftComparison_ptr {
        __wrap_iter_const_TurboshaftComparison_ptr::new(Self::data(this))
    }
}

impl array_GenericKind_12 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_GenericKind_ptr {
        __wrap_iter_const_GenericKind_ptr::new(Self::data_const(this))
    }
}

impl array_100a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_b11f { __wrap_iter_b11f::new(Self::data(this).add(3)) }
}

impl array_4c83 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_b422 { __wrap_iter_b422::new(Self::data(this).add(16)) }
}

impl array_u8_20 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(Self::data(this).add(20)) }
}

impl array_u8_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(Self::data(this).add(4)) }
}

impl array_NonTrivial_i32_2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_NonTrivial_i32_ptr {
        __wrap_iter_NonTrivial_i32_ptr::new(Self::data(this).add(2))
    }
}

impl array_NonTrivial_i32_3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_NonTrivial_i32_ptr {
        __wrap_iter_NonTrivial_i32_ptr::new(Self::data(this).add(3))
    }
}

impl array_NonTrivial_i32_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_NonTrivial_i32_ptr {
        __wrap_iter_NonTrivial_i32_ptr::new(Self::data(this).add(4))
    }
}

impl array_GCEpilogue_3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_GCEpilogue_ptr {
        __wrap_iter_GCEpilogue_ptr::new(Self::data(this).add(3))
    }
}

impl array_MachineType_10 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this).add(10))
    }
}

impl array_MachineType_11 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this).add(11))
    }
}

impl array_MachineType_1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this).add(1))
    }
}

impl array_MachineType_20 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this).add(20))
    }
}

impl array_MachineType_2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this).add(2))
    }
}

impl array_MachineType_3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this).add(3))
    }
}

impl array_MachineType_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this).add(4))
    }
}

impl array_MachineType_5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this).add(5))
    }
}

impl array_MachineType_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this).add(8))
    }
}

impl array_MachineType_9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this).add(9))
    }
}

impl array_Kind_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Kind_ptr { __wrap_iter_Kind_ptr::new(Self::data(this).add(4)) }
}

impl array_GenericKind_12 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_GenericKind_ptr {
        __wrap_iter_GenericKind_ptr::new(Self::data(this).add(12))
    }
}

impl array_WasmOpcode_10 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(10))
    }
}

impl array_WasmOpcode_117 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(117))
    }
}

impl array_WasmOpcode_11 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(11))
    }
}

impl array_WasmOpcode_12 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(12))
    }
}

impl array_WasmOpcode_1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(1))
    }
}

impl array_WasmOpcode_2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(2))
    }
}

impl array_WasmOpcode_3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(3))
    }
}

impl array_WasmOpcode_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(4))
    }
}

impl array_WasmOpcode_50 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(50))
    }
}

impl array_WasmOpcode_7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(7))
    }
}

impl array_WasmOpcode_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmOpcode_ptr {
        __wrap_iter_WasmOpcode_ptr::new(Self::data(this).add(8))
    }
}

impl array_WasmValue_1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmValue_ptr {
        __wrap_iter_WasmValue_ptr::new(Self::data(this).add(1))
    }
}

impl array_WasmValue_2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmValue_ptr {
        __wrap_iter_WasmValue_ptr::new(Self::data(this).add(2))
    }
}

impl array_WasmValue_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmValue_ptr {
        __wrap_iter_WasmValue_ptr::new(Self::data(this).add(4))
    }
}

impl array_i8_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_i8_ptr {
        __wrap_iter_const_i8_ptr::__Cr_new_i8_ptr_4ee0c(Self::data_const(this).add(4))
    }
}

impl array_const_i8_ptr_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_i8_ptr_ptr {
        __wrap_iter_const_i8_ptr_ptr::new(Self::data(this).add(4))
    }
}

impl array_100a {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_4e76 {
        __wrap_iter_4e76::new(Self::data_const(this).add(3))
    }
}

impl array_CompareEntry_1024 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr___wrap_iter_const_CompareEntry_ptr_c39c6 {
        __Cr___wrap_iter_const_CompareEntry_ptr_c39c6::new(Self::data(this).add(1024))
    }
}

impl array_CompareEntry_512 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr___wrap_iter_const_CompareEntry_ptr_d5130 {
        __Cr___wrap_iter_const_CompareEntry_ptr_d5130::new(Self::data(this).add(512))
    }
}

impl array_i32_11 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_i32_ptr {
        __wrap_iter_const_i32_ptr::new(Self::data(this).add(11))
    }
}

impl array_i32_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_i32_ptr {
        __wrap_iter_const_i32_ptr::new(Self::data_const(this).add(4))
    }
}

impl array_852e {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_f797 { __wrap_iter_f797::new(Self::data(this).add(31)) }
}

impl array_3a07 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_4311 { __wrap_iter_4311::new(Self::data(this).add(34)) }
}

impl array_string_2 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_string_ptr {
        __wrap_iter_const_string_ptr::__Cr_new_string_ptr_97998(Self::data(this).add(2))
    }
}

impl array_string_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_string_ptr {
        __wrap_iter_const_string_ptr::__Cr_new_string_ptr_97998(Self::data(this).add(4))
    }
}

impl array_string_7 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_string_ptr {
        __wrap_iter_const_string_ptr::__Cr_new_string_ptr_97998(Self::data(this).add(7))
    }
}

impl array_u8_13 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this).add(13))
    }
}

impl array_u8_15 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this).add(15))
    }
}

impl array_u8_19 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this).add(19))
    }
}

impl array_u8_1 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this).add(1))
    }
}

impl array_u8_21 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this).add(21))
    }
}

impl array_u8_2 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this).add(2))
    }
}

impl array_u8_4 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data_const(this).add(4))
    }
}

impl array_u8_5 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this).add(5))
    }
}

impl array_u8_6 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this).add(6))
    }
}

impl array_u8_7 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this).add(7))
    }
}

impl array_u8_8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data_const(this).add(8))
    }
}

impl array_u8_9 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data(this).add(9))
    }
}

impl array_u32_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u32_ptr {
        __wrap_iter_const_u32_ptr::new(Self::data(this).add(4))
    }
}

impl array_u16_10 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(Self::data_const(this).add(10))
    }
}

impl array_TurboshaftComparison_3 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_TurboshaftComparison_ptr {
        __wrap_iter_const_TurboshaftComparison_ptr::new(Self::data(this).add(3))
    }
}

impl array_TurboshaftComparison_5 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_TurboshaftComparison_ptr {
        __wrap_iter_const_TurboshaftComparison_ptr::new(Self::data(this).add(5))
    }
}

impl array_TurboshaftComparison_6 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_TurboshaftComparison_ptr {
        __wrap_iter_const_TurboshaftComparison_ptr::new(Self::data(this).add(6))
    }
}

impl array_GenericKind_12 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_GenericKind_ptr {
        __wrap_iter_const_GenericKind_ptr::new(Self::data_const(this).add(12))
    }
}

impl array_i8_12 {
    // capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 12 }
}

impl array_i8_21 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 21 }
}

impl array_f64_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 8 }
}

impl array_raw_view_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 16 }
}

impl array_i16_8 {
    #[inline]
    pub unsafe fn size(self) -> usize { 8 }
}

impl array_i8_16 {
    #[inline]
    pub unsafe fn size(self) -> usize { 16 }
}

impl array_u8_16 {
    #[inline]
    pub unsafe fn size(self) -> usize { 16 }
}

impl array_u8_256 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 256 }
}

impl array_u32_4 {
    #[inline]
    pub unsafe fn size(self) -> usize { 4 }
}

impl array_u16_4 {
    #[inline]
    pub unsafe fn size(self) -> usize { 4 }
}

impl array_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 10 }
}

impl array_NonTrivial_i32_15 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 15 }
}

impl array_NonTrivial_i32_17 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 17 }
}

impl array_NonTrivial_i32_19 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 19 }
}

impl array_NonTrivial_i32_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 2 }
}

impl array_NonTrivial_i32_5 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 5 }
}

impl array_NonTrivial_i32_7 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 7 }
}

impl array_NonTrivial_i32_9 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 9 }
}

impl array_DirectHandle_Object_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 3 }
}

impl array_DirectHandle_Object_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 4 }
}

impl array_MachineType_10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 10 }
}

impl array_MachineType_11 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 11 }
}

impl array_MachineType_1 {
    #[inline]
    pub unsafe fn size(self) -> usize { 1 }
}

impl array_MachineType_20 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 20 }
}

impl array_MachineType_32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 32 }
}

impl array_MachineType_3 {
    #[inline]
    pub unsafe fn size(self) -> usize { 3 }
}

impl array_MachineType_4 {
    #[inline]
    pub unsafe fn size(self) -> usize { 4 }
}

impl array_MachineType_5 {
    #[inline]
    pub unsafe fn size(self) -> usize { 5 }
}

impl array_RegisterRepresentation_4 {
    #[inline]
    pub unsafe fn size(self) -> usize { 4 }
}

impl array_i8_1016 {
    // element access:
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i8 {
        rt::check!(
            __n < 1016,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i8).add(__n)
    }
}

impl array_i8_1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i8 {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i8).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_e5f52 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const PersistentMap_i32_i32_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_i32_i32_FocusedTree).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_c08e1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const PersistentMap_i32_u32_bad_hash_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_i32_u32_bad_hash_FocusedTree).add(__n)
    }
}

impl array_100a {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut EphemeronPair_EphemeronKey_EphemeronValue {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut EphemeronPair_EphemeronKey_EphemeronValue).add(__n)
    }
}

impl array_4c83 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut BasicMember_df47 {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut BasicMember_df47).add(__n)
    }
}

impl array_f64_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut f64 {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut f64).add(__n)
    }
}

impl array_i32_7 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i32 {
        rt::check!(
            __n < 7,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i32).add(__n)
    }
}

impl array_raw_view_16 {
    #[inline]
    pub unsafe fn op_index(
        this: *mut Self,
        __n: usize,
    ) -> *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view
    {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view).add(__n)
    }
}

impl array_i16_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i16 {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i16).add(__n)
    }
}

impl array_unique_ptr_u8_array_17 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut unique_ptr_u8_array {
        rt::check!(
            __n < 17,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut unique_ptr_u8_array).add(__n)
    }
}

impl array_u8_256 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u8 {
        rt::check!(
            __n < 256,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u8).add(__n)
    }
}

impl array_u8_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u8 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u8).add(__n)
    }
}

impl array_u8_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u8 {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u8).add(__n)
    }
}

impl array_u32_1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u32 {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_u32_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u32 {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_u32_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u32 {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_u32_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u32 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_u32_5 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u32 {
        rt::check!(
            __n < 5,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_u32_6 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u32 {
        rt::check!(
            __n < 6,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_GCEpilogue_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut GCEpilogue {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut GCEpilogue).add(__n)
    }
}

impl array_DirectHandle_Map_7 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut DirectHandle_Map {
        rt::check!(
            __n < 7,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut DirectHandle_Map).add(__n)
    }
}

impl array_MachineType_10 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut MachineType {
        rt::check!(
            __n < 10,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut MachineType).add(__n)
    }
}

impl array_MachineType_11 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut MachineType {
        rt::check!(
            __n < 11,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut MachineType).add(__n)
    }
}

impl array_MachineType_1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut MachineType {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut MachineType).add(__n)
    }
}

impl array_MachineType_20 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut MachineType {
        rt::check!(
            __n < 20,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut MachineType).add(__n)
    }
}

impl array_MachineType_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut MachineType {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut MachineType).add(__n)
    }
}

impl array_MachineType_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut MachineType {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut MachineType).add(__n)
    }
}

impl array_MachineType_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut MachineType {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut MachineType).add(__n)
    }
}

impl array_MachineType_5 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut MachineType {
        rt::check!(
            __n < 5,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut MachineType).add(__n)
    }
}

impl array_Simd128_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Simd128 {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Simd128).add(__n)
    }
}

impl array_Simd128_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Simd128 {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Simd128).add(__n)
    }
}

impl array_Simd128_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Simd128 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Simd128).add(__n)
    }
}

impl array_V_Word32_1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut V_Word32 {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_V_Word32_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut V_Word32 {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_V_Word32_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut V_Word32 {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_V_Word32_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut V_Word32 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_V_Word32_5 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut V_Word32 {
        rt::check!(
            __n < 5,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_V_Word32_6 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut V_Word32 {
        rt::check!(
            __n < 6,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_CharacterRange_1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut CharacterRange {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut CharacterRange).add(__n)
    }
}

impl array_const_i8_ptr_4 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const *const i8 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const *const i8).add(__n)
    }
}

impl array_100a {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const EphemeronPair_EphemeronKey_EphemeronValue {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const EphemeronPair_EphemeronKey_EphemeronValue).add(__n)
    }
}

impl array_f64_8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const f64 {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const f64).add(__n)
    }
}

impl array_f32_16 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const f32 {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const f32).add(__n)
    }
}

impl array_f32_8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const f32 {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const f32).add(__n)
    }
}

impl array_CompareEntry_4096 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const TableOfRecentCompares_u8_CompareEntry {
        rt::check!(
            __n < 4096,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const TableOfRecentCompares_u8_CompareEntry).add(__n)
    }
}

impl array_CompareEntry_1024 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const TableOfRecentCompares_u32_CompareEntry {
        rt::check!(
            __n < 1024,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const TableOfRecentCompares_u32_CompareEntry).add(__n)
    }
}

impl array_CompareEntry_512 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const TableOfRecentCompares_usize_CompareEntry {
        rt::check!(
            __n < 512,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const TableOfRecentCompares_usize_CompareEntry).add(__n)
    }
}

impl array_CompareEntry_2048 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const TableOfRecentCompares_u16_CompareEntry {
        rt::check!(
            __n < 2048,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const TableOfRecentCompares_u16_CompareEntry).add(__n)
    }
}

impl array_ComparedBufferEntry_128 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const TableOfRecentlyComparedBuffers_ComparedBufferEntry {
        rt::check!(
            __n < 128,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const TableOfRecentlyComparedBuffers_ComparedBufferEntry).add(__n)
    }
}

impl array_fn_256 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut WasmFullDecoder_c1a8, WasmOpcode) -> i32> {
        rt::check!(
            __n < 256,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const Option<unsafe fn(*mut WasmFullDecoder_c1a8, WasmOpcode) -> i32>).add(__n)
    }
}

impl array_i32_3 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const i32 {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const i32).add(__n)
    }
}

impl array_i32_4 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const i32 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const i32).add(__n)
    }
}

impl array_i32_8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const i32 {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const i32).add(__n)
    }
}

impl array_isize_2 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const isize {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const isize).add(__n)
    }
}

impl array_i16_16 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const i16 {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const i16).add(__n)
    }
}

impl array_i16_8 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const i16 {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const i16).add(__n)
    }
}

impl array_i8_16 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const i8 {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const i8).add(__n)
    }
}

impl array_i8_32 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const i8 {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const i8).add(__n)
    }
}

impl array_u32_4 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const u32 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u32).add(__n)
    }
}

impl array_usize_12 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const usize {
        rt::check!(
            __n < 12,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const usize).add(__n)
    }
}

impl array_usize_4 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const usize {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const usize).add(__n)
    }
}

impl array_usize_8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const usize {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const usize).add(__n)
    }
}

impl array_u16_16 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const u16 {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u16).add(__n)
    }
}

impl array_u16_4 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const u16 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u16).add(__n)
    }
}

impl array_TurboshaftComparison_3 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const TurboshaftComparison {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const TurboshaftComparison).add(__n)
    }
}

impl array_TurboshaftComparison_5 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const TurboshaftComparison {
        rt::check!(
            __n < 5,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const TurboshaftComparison).add(__n)
    }
}

impl array_TurboshaftComparison_6 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const TurboshaftComparison {
        rt::check!(
            __n < 6,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const TurboshaftComparison).add(__n)
    }
}

impl array_f64_4 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut f64 {
        if __n >= 4 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut f64).add(__n)
    }
}

impl array_f32_4 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut f32 {
        if __n >= 4 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut f32).add(__n)
    }
}

impl array_u32_1 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut u32 {
        if __n >= 1 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_u32_2 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut u32 {
        if __n >= 2 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_u32_3 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut u32 {
        if __n >= 3 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_u32_4 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut u32 {
        if __n >= 4 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_u32_5 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut u32 {
        if __n >= 5 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_u32_6 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut u32 {
        if __n >= 6 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_usize_4 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut usize {
        if __n >= 4 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut usize).add(__n)
    }
}

impl array_OpIndex_4 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut OpIndex {
        if __n >= 4 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut OpIndex).add(__n)
    }
}

impl array_V_Word32_1 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut V_Word32 {
        if __n >= 1 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_V_Word32_2 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut V_Word32 {
        if __n >= 2 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_V_Word32_3 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut V_Word32 {
        if __n >= 3 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_V_Word32_4 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut V_Word32 {
        if __n >= 4 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_V_Word32_5 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut V_Word32 {
        if __n >= 5 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_V_Word32_6 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut V_Word32 {
        if __n >= 6 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut V_Word32).add(__n)
    }
}

impl array_TurboshaftBinop_1 {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TurboshaftBinop {
        if __n >= 1 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const TurboshaftBinop).add(__n)
    }
}

impl array_TurboshaftBinop_2 {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TurboshaftBinop {
        if __n >= 2 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const TurboshaftBinop).add(__n)
    }
}

impl array_TurboshaftBinop_3 {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TurboshaftBinop {
        if __n >= 3 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const TurboshaftBinop).add(__n)
    }
}

impl array_TurboshaftBinop_4 {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TurboshaftBinop {
        if __n >= 4 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const TurboshaftBinop).add(__n)
    }
}

impl array_TurboshaftBinop_5 {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TurboshaftBinop {
        if __n >= 5 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const TurboshaftBinop).add(__n)
    }
}

impl array_TurboshaftComparison_2 {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TurboshaftComparison {
        if __n >= 2 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const TurboshaftComparison).add(__n)
    }
}

impl array_TurboshaftComparison_3 {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TurboshaftComparison {
        if __n >= 3 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const TurboshaftComparison).add(__n)
    }
}

impl array_TurboshaftComparison_4 {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TurboshaftComparison {
        if __n >= 4 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const TurboshaftComparison).add(__n)
    }
}

impl array_TurboshaftComparison_5 {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TurboshaftComparison {
        if __n >= 5 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const TurboshaftComparison).add(__n)
    }
}

impl array_TurboshaftComparison_6 {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TurboshaftComparison {
        if __n >= 6 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const TurboshaftComparison).add(__n)
    }
}

impl array_i8_1016 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_12 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_2048 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_3072 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_4096 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_47 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_80 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_100a {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut EphemeronPair_EphemeronKey_EphemeronValue {
        &raw mut (*this).__elems_ as *mut EphemeronPair_EphemeronKey_EphemeronValue
    }
}

impl array_4c83 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut BasicMember_df47 { &raw mut (*this).__elems_ as *mut BasicMember_df47 }
}

impl array_i32_10 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i32 { &raw mut (*this).__elems_ as *mut i32 }
}

impl array_i32_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i32 { &raw mut (*this).__elems_ as *mut i32 }
}

impl array_i32_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i32 { &raw mut (*this).__elems_ as *mut i32 }
}

impl array_raw_view_16 {
    #[inline]
    pub unsafe fn data(
        this: *mut Self,
    ) -> *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view
    {
        &raw mut (*this).__elems_ as *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view
    }
}

impl array_string_view_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut string_view { &raw mut (*this).__elems_ as *mut string_view }
}

impl array_u8_20 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { &raw mut (*this).__elems_ as *mut u8 }
}

impl array_u8_256 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { &raw mut (*this).__elems_ as *mut u8 }
}

impl array_u8_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { &raw mut (*this).__elems_ as *mut u8 }
}

impl array_u16_10 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u16 { &raw mut (*this).__elems_ as *mut u16 }
}

impl array_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_NonTrivial_i32_14 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_NonTrivial_i32_15 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_NonTrivial_i32_17 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_NonTrivial_i32_19 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_NonTrivial_i32_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_NonTrivial_i32_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_NonTrivial_i32_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_NonTrivial_i32_5 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_NonTrivial_i32_7 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_NonTrivial_i32_9 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { &raw mut (*this).__elems_ as *mut NonTrivial_i32 }
}

impl array_GCEpilogue_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut GCEpilogue { &raw mut (*this).__elems_ as *mut GCEpilogue }
}

impl array_DirectHandle_Object_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle_Object {
        &raw mut (*this).__elems_ as *mut DirectHandle_Object
    }
}

impl array_DirectHandle_Object_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle_Object {
        &raw mut (*this).__elems_ as *mut DirectHandle_Object
    }
}

impl array_MachineType_10 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

impl array_MachineType_11 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

impl array_MachineType_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

impl array_MachineType_20 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

impl array_MachineType_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

impl array_MachineType_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

impl array_MachineType_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

impl array_MachineType_5 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

impl array_MachineType_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

impl array_MachineType_9 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { &raw mut (*this).__elems_ as *mut MachineType }
}

impl array_Kind_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Simd128UnaryOp_Kind {
        &raw mut (*this).__elems_ as *mut Simd128UnaryOp_Kind
    }
}

impl array_CharacterRange_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut CharacterRange { &raw mut (*this).__elems_ as *mut CharacterRange }
}

impl array_GenericKind_12 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut GenericKind { &raw mut (*this).__elems_ as *mut GenericKind }
}

impl array_WasmOpcode_10 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmOpcode_117 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmOpcode_11 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmOpcode_12 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmOpcode_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmOpcode_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmOpcode_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmOpcode_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmOpcode_50 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmOpcode_7 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmOpcode_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmOpcode { &raw mut (*this).__elems_ as *mut WasmOpcode }
}

impl array_WasmValue_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmValue { &raw mut (*this).__elems_ as *mut WasmValue }
}

impl array_WasmValue_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmValue { &raw mut (*this).__elems_ as *mut WasmValue }
}

impl array_WasmValue_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmValue { &raw mut (*this).__elems_ as *mut WasmValue }
}

impl array_i8_4 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_7 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_const_i8_ptr_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const *const i8 { &raw const (*this).__elems_ as *const *const i8 }
}

impl array_100a {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const EphemeronPair_EphemeronKey_EphemeronValue {
        &raw const (*this).__elems_ as *const EphemeronPair_EphemeronKey_EphemeronValue
    }
}

impl array_CompareEntry_1024 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const TableOfRecentCompares_u32_CompareEntry {
        &raw const (*this).__elems_ as *const TableOfRecentCompares_u32_CompareEntry
    }
}

impl array_CompareEntry_512 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const TableOfRecentCompares_usize_CompareEntry {
        &raw const (*this).__elems_ as *const TableOfRecentCompares_usize_CompareEntry
    }
}

impl array_i32_11 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i32 { &raw const (*this).__elems_ as *const i32 }
}

impl array_i32_3 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i32 { &raw const (*this).__elems_ as *const i32 }
}

impl array_i32_4 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i32 { &raw const (*this).__elems_ as *const i32 }
}

impl array_852e {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const pair_CanonicalShuffle_d4f0 {
        &raw const (*this).__elems_ as *const pair_CanonicalShuffle_d4f0
    }
}

impl array_3a07 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const pair_CanonicalShuffle_d4ca {
        &raw const (*this).__elems_ as *const pair_CanonicalShuffle_d4ca
    }
}

impl array_string_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const string { &raw const (*this).__elems_ as *const string }
}

impl array_string_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const string { &raw const (*this).__elems_ as *const string }
}

impl array_string_7 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const string { &raw const (*this).__elems_ as *const string }
}

impl array_u8_128 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_13 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_15 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_19 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_1 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_21 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_5 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_6 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_7 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_9 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u32_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u32 { &raw const (*this).__elems_ as *const u32 }
}

impl array_u16_10 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const u16 { &raw const (*this).__elems_ as *const u16 }
}

impl array_TestCase_11 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const TestCase { &raw const (*this).__elems_ as *const TestCase }
}

impl array_TestCase_6 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const TestCase { &raw const (*this).__elems_ as *const TestCase }
}

impl array_RegisterRepresentation_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const RegisterRepresentation {
        &raw const (*this).__elems_ as *const RegisterRepresentation
    }
}

impl array_TurboshaftComparison_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const TurboshaftComparison {
        &raw const (*this).__elems_ as *const TurboshaftComparison
    }
}

impl array_TurboshaftComparison_5 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const TurboshaftComparison {
        &raw const (*this).__elems_ as *const TurboshaftComparison
    }
}

impl array_TurboshaftComparison_6 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const TurboshaftComparison {
        &raw const (*this).__elems_ as *const TurboshaftComparison
    }
}

impl array_GenericKind_12 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const GenericKind {
        &raw const (*this).__elems_ as *const GenericKind
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct array_i32_0 {
    pub __elems_: [__empty; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_0 {
    pub __elems_: [__empty; 1],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct array_NonTrivial_i32_0 {
    pub __elems_: [__empty; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct array_WasmValue_0 {
    pub __elems_: [__empty; 20],
}

impl array_i32_0 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i32 { std::ptr::null_mut::<i32>() }
}

impl array_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut NonTrivial_i32 { std::ptr::null_mut::<NonTrivial_i32>() }
}

impl array_WasmValue_0 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut WasmValue { std::ptr::null_mut::<WasmValue>() }
}

impl array_u8_0 {
    #[inline]
    pub unsafe fn data(self) -> *const u8 { std::ptr::null::<u8>() }
}

impl array_MachineType_0 {
    #[inline]
    pub unsafe fn data_const(self) -> *const MachineType { std::ptr::null::<MachineType>() }

    // iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_WasmValue_0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_WasmValue_ptr {
        __wrap_iter_WasmValue_ptr::new(Self::data(this))
    }
}

impl array_u8_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_u8_ptr { __wrap_iter_const_u8_ptr::new(self.data()) }
}

impl array_MachineType_0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineType_ptr {
        __wrap_iter_MachineType_ptr::new(Self::data(this))
    }
}

impl array_WasmValue_0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_WasmValue_ptr { __wrap_iter_WasmValue_ptr::new(Self::data(this)) }
}

impl array_u8_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_u8_ptr { __wrap_iter_const_u8_ptr::new(self.data()) }
}

impl array_NonTrivial_i32_0 {
    // capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl array_MachineType_0 {
    // element access:
    #[inline]
    pub unsafe fn op_index(this: *mut Self, p1: usize) -> *mut MachineType {
        __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"array:428: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr())
    }
}

#[inline]
pub unsafe fn op_eq_i8_4(__x: *const array_i8_4, __y: *const array_i8_4) -> bool {
    equal_2bf7(array_i8_4::begin(__x), array_i8_4::end(__x), array_i8_4::begin(__y))
}

#[inline]
pub unsafe fn op_eq_u8_8(__x: *const array_u8_8, __y: *const array_u8_8) -> bool {
    equal_cd9a(array_u8_8::begin(__x), array_u8_8::end(__x), array_u8_8::begin(__y))
}

#[inline]
pub unsafe fn get_0_i32_4(__a: *mut array_i32_4) -> *mut i32 { &raw mut (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_10_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[10] }

#[inline]
pub unsafe fn get_11_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[11] }

#[inline]
pub unsafe fn get_12_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[12] }

#[inline]
pub unsafe fn get_13_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[13] }

#[inline]
pub unsafe fn get_14_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[14] }

#[inline]
pub unsafe fn get_15_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[15] }

#[inline]
pub unsafe fn get_1_i32_4(__a: *mut array_i32_4) -> *mut i32 { &raw mut (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_1_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_2_i32_4(__a: *mut array_i32_4) -> *mut i32 { &raw mut (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_2_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_3_i32_4(__a: *mut array_i32_4) -> *mut i32 { &raw mut (*__a).__elems_[3] }

#[inline]
pub unsafe fn get_3_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[3] }

#[inline]
pub unsafe fn get_4_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[4] }

#[inline]
pub unsafe fn get_5_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[5] }

#[inline]
pub unsafe fn get_6_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[6] }

#[inline]
pub unsafe fn get_7_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[7] }

#[inline]
pub unsafe fn get_8_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[8] }

#[inline]
pub unsafe fn get_9_u8_16(__a: *mut array_u8_16) -> *mut u8 { &raw mut (*__a).__elems_[9] }

#[inline]
pub unsafe fn get_0_i32_4_541(__a: *const array_i32_4) -> *const i32 { &raw const (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_Simd128_2(__a: *const array_Simd128_2) -> *const Simd128 { &raw const (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_Simd128_3(__a: *const array_Simd128_3) -> *const Simd128 { &raw const (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_Simd128_4(__a: *const array_Simd128_4) -> *const Simd128 { &raw const (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_10_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[10] }

#[inline]
pub unsafe fn get_11_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[11] }

#[inline]
pub unsafe fn get_12_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[12] }

#[inline]
pub unsafe fn get_13_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[13] }

#[inline]
pub unsafe fn get_14_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[14] }

#[inline]
pub unsafe fn get_15_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[15] }

#[inline]
pub unsafe fn get_1_i32_4_541(__a: *const array_i32_4) -> *const i32 { &raw const (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_1_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_1_Simd128_2(__a: *const array_Simd128_2) -> *const Simd128 { &raw const (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_1_Simd128_3(__a: *const array_Simd128_3) -> *const Simd128 { &raw const (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_1_Simd128_4(__a: *const array_Simd128_4) -> *const Simd128 { &raw const (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_2_i32_4_541(__a: *const array_i32_4) -> *const i32 { &raw const (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_2_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_2_Simd128_3(__a: *const array_Simd128_3) -> *const Simd128 { &raw const (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_2_Simd128_4(__a: *const array_Simd128_4) -> *const Simd128 { &raw const (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_3_i32_4_541(__a: *const array_i32_4) -> *const i32 { &raw const (*__a).__elems_[3] }

#[inline]
pub unsafe fn get_3_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[3] }

#[inline]
pub unsafe fn get_3_Simd128_4(__a: *const array_Simd128_4) -> *const Simd128 { &raw const (*__a).__elems_[3] }

#[inline]
pub unsafe fn get_4_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[4] }

#[inline]
pub unsafe fn get_5_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[5] }

#[inline]
pub unsafe fn get_6_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[6] }

#[inline]
pub unsafe fn get_7_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[7] }

#[inline]
pub unsafe fn get_8_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[8] }

#[inline]
pub unsafe fn get_9_u8_16_541(__a: *const array_u8_16) -> *const u8 { &raw const (*__a).__elems_[9] }

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_1_0(
    __arr: *const [string_view; 1],
    p2: integer_sequence_usize_0,
) -> array_string_view_1 {
    array_string_view_1 { __elems_: [(*__arr)[0]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_u8_19_0_1_2_3_4_7d87(
    __arr: *mut [u8; 19],
    p2: integer_sequence_usize_0_1_2_3_4_39ac,
) -> array_u8_19 {
    array_u8_19 {
        __elems_: [
            (*__arr)[0],
            (*__arr)[1],
            (*__arr)[2],
            (*__arr)[3],
            (*__arr)[4],
            (*__arr)[5],
            (*__arr)[6],
            (*__arr)[7],
            (*__arr)[8],
            (*__arr)[9],
            (*__arr)[10],
            (*__arr)[11],
            (*__arr)[12],
            (*__arr)[13],
            (*__arr)[14],
            (*__arr)[15],
            (*__arr)[16],
            (*__arr)[17],
            (*__arr)[18],
        ],
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_u8_2_0_1(__arr: *mut [u8; 2], p2: integer_sequence_usize_0_1) -> array_u8_2 {
    array_u8_2 { __elems_: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_u8_5_0_1_2_3_4(
    __arr: *mut [u8; 5],
    p2: integer_sequence_usize_0_1_2_3_4,
) -> array_u8_5 {
    array_u8_5 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_u8_6_0_1_2_3_4_5(
    __arr: *mut [u8; 6],
    p2: integer_sequence_usize_0_1_2_3_4_5,
) -> array_u8_6 {
    array_u8_6 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_u8_7_0_1_2_3_4_5_6(
    __arr: *mut [u8; 7],
    p2: integer_sequence_usize_0_1_2_3_4_5_6,
) -> array_u8_7 {
    array_u8_7 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5], (*__arr)[6]] }
}

#[inline]
pub unsafe fn to_array_const_string_view_1(__arr: *const [string_view; 1]) -> array_string_view_1 {
    __to_array_rvalue_impl_const_string_view_1_0(__arr, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn to_array_u8_19(__arr: *mut [u8; 19]) -> array_u8_19 {
    __to_array_rvalue_impl_u8_19_0_1_2_3_4_7d87(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_39ac))
}

#[inline]
pub unsafe fn to_array_u8_2(__arr: *mut [u8; 2]) -> array_u8_2 {
    __to_array_rvalue_impl_u8_2_0_1(__arr, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn to_array_u8_5(__arr: *mut [u8; 5]) -> array_u8_5 {
    __to_array_rvalue_impl_u8_5_0_1_2_3_4(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn to_array_u8_6(__arr: *mut [u8; 6]) -> array_u8_6 {
    __to_array_rvalue_impl_u8_6_0_1_2_3_4_5(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}

#[inline]
pub unsafe fn to_array_u8_7(__arr: *mut [u8; 7]) -> array_u8_7 {
    __to_array_rvalue_impl_u8_7_0_1_2_3_4_5_6(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5_6))
}

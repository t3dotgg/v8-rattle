// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::__functional::operations::less_i32;
use crate::lib::__tree::{__tree_Region_ptr_aff2, __tree_const_iterator_string_3d7e, __tree_string_f36e};
use crate::lib::__utility::pair::pair_3654;
use crate::lib::set::{set_Region_ptr_AddressEndOrder, set_string};
use crate::lib::string::string;
use crate::src::base::address_region::{AddressRegion, AddressRegion_StartAddressLess};
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__functional::operations::{
    less_OpIndex, less_Tagged_Smi, less_f64, less_isize, less_u8, less_usize, less_void_ptr,
};
use crate::src::copies::lib::__tree::{
    __tree_6cd1, __tree_AddressRegion_e6d1, __tree_Node_ptr_7bf9, __tree_const_iterator_Node_ptr_cf3d,
    __tree_const_iterator_OpIndex_202a, __tree_const_iterator_a023, __tree_const_iterator_aa6b,
    __tree_const_iterator_i32_50d3, __tree_const_iterator_usize_1501, __tree_const_iterator_void_ptr_6bc2, __tree_d3a8,
    __tree_i32_less_i32_ZoneIntAllocator, __tree_i32_less_i32_allocator_i32, __tree_u32_less_u32_allocator_u32,
    __tree_usize_less_usize_allocator_usize, __tree_void_ptr_60f7,
};
use crate::src::copies::lib::__utility::pair::{pair_1444, pair_5f22, pair_ae6f, pair_b217, pair_c45a, pair_e8d7};
use crate::src::copies::lib::initializer_list::{
    initializer_list_AddressRegion, initializer_list_OpIndex, initializer_list_i32, initializer_list_usize,
    initializer_list_void_ptr,
};
use crate::src::copies::lib::set::{
    set_84e0, set_AddressRegion_StartAddressLess, set_HeapObjectHeader_ptr, set_e53c, set_i32,
    set_i32_less_i32_ZoneIntAllocator, set_u32, set_usize, set_void_ptr,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::heap::StrongRootAllocator_usize;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator_i32, ZoneIntAllocator};
use crate::test_::unittests::copies::lib::__algorithm::equal::{equal_188d, equal_7628, equal_9937, equal_df3b};
use crate::test_::unittests::copies::lib::__functional::operations::{
    less_BasePage_ptr, less_Node_ptr, less_NormalPage_ptr, less_const_CopyAssignable_ptr,
    less_const_MoveAssignable_ptr, less_const_NotAssignable_ptr, less_f32, less_i16, less_i64, less_i8, less_u16,
    less_u64,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::__wrap_iter_const_PositionTableEntry_ptr;
use crate::test_::unittests::copies::lib::__tree::{
    __tree_3934, __tree_3cda, __tree_8dbe, __tree_BasePage_ptr_217d, __tree_Node_ptr_6ee6, __tree_NormalPage_ptr_d5d9,
    __tree_OpIndex_6ba4, __tree_RuneRange_8d85, __tree_Tagged_Smi_480b, __tree_bb43, __tree_const_iterator_5a1a,
    __tree_const_iterator_62c7, __tree_const_iterator_9ef8, __tree_const_iterator_BasePage_ptr_d6b5,
    __tree_const_iterator_RuneRange_47c9, __tree_const_iterator_Tagged_Smi_9902, __tree_const_iterator_e4f5,
    __tree_const_iterator_f32_d918, __tree_const_iterator_f64_282d, __tree_const_iterator_i16_f842,
    __tree_const_iterator_i64_5b45, __tree_const_iterator_i8_db20, __tree_const_iterator_isize_503c,
    __tree_const_iterator_u16_46ca, __tree_const_iterator_u64_2eff, __tree_const_iterator_u8_7503, __tree_e354,
    __tree_f32_less_f32_allocator_f32, __tree_f64_less_f64_allocator_f64, __tree_i16_less_i16_allocator_i16,
    __tree_i32_less_i32_b11c, __tree_i64_less_i64_allocator_i64, __tree_i8_less_i8_allocator_i8,
    __tree_isize_less_isize_allocator_isize, __tree_string_0721, __tree_u16_less_u16_allocator_u16,
    __tree_u64_less_u64_allocator_u64, __tree_u8_less_u8_allocator_u8, __tree_usize_less_usize_b382,
    op_ne___tree_const_iterator_OpIndex_202a_ref,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_0094, pair_009e, pair_176e, pair_26d0, pair_369a, pair_3f41, pair_4e09, pair_54c6, pair_6573, pair_6833,
    pair_81bd, pair_8ec0, pair_95af, pair_ad82, pair_b651, pair_cff8, pair_ee2c,
};
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::re2::src::re2::prefilter::Prefilter_LengthThenLex;
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_const_CopyAssignable_ptr {
    pub __tree_: __tree_e354,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_const_MoveAssignable_ptr {
    pub __tree_: __tree_bb43,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_const_NotAssignable_ptr {
    pub __tree_: __tree_3cda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_BasePage_ptr {
    pub __tree_: __tree_BasePage_ptr_217d,
}

impl rt::Destroy for set_BasePage_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_BasePage_ptr) { set_BasePage_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_f64 {
    pub __tree_: __tree_f64_less_f64_allocator_f64,
}

impl rt::Destroy for set_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_f64) { set_f64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_f32 {
    pub __tree_: __tree_f32_less_f32_allocator_f32,
}

impl rt::Destroy for set_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_f32) { set_f32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_i32_less_i32_0a0e {
    pub __tree_: __tree_i32_less_i32_b11c,
}

impl rt::Destroy for set_i32_less_i32_0a0e {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i32_less_i32_0a0e) { set_i32_less_i32_0a0e::dtor(this) }
}

impl rt::Destroy for set_i32_less_i32_ZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i32_less_i32_ZoneIntAllocator) { set_i32_less_i32_ZoneIntAllocator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_i64 {
    pub __tree_: __tree_i64_less_i64_allocator_i64,
}

impl rt::Destroy for set_i64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i64) { set_i64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_isize {
    pub __tree_: __tree_isize_less_isize_allocator_isize,
}

impl rt::Destroy for set_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_isize) { set_isize::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuneRangeSet {
    pub __tree_: __tree_RuneRange_8d85,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_i16 {
    pub __tree_: __tree_i16_less_i16_allocator_i16,
}

impl rt::Destroy for set_i16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i16) { set_i16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_i8 {
    pub __tree_: __tree_i8_less_i8_allocator_i8,
}

impl rt::Destroy for set_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i8) { set_i8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_string_LengthThenLex {
    pub __tree_: __tree_string_0721,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_u8 {
    pub __tree_: __tree_u8_less_u8_allocator_u8,
}

impl rt::Destroy for set_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_u8) { set_u8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_u64 {
    pub __tree_: __tree_u64_less_u64_allocator_u64,
}

impl rt::Destroy for set_u64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_u64) { set_u64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_usize_less_usize_85da {
    pub __tree_: __tree_usize_less_usize_b382,
}

impl rt::Destroy for set_usize_less_usize_85da {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_usize_less_usize_85da) { set_usize_less_usize_85da::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_u16 {
    pub __tree_: __tree_u16_less_u16_allocator_u16,
}

impl rt::Destroy for set_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_u16) { set_u16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_NormalPage_ptr {
    pub __tree_: __tree_NormalPage_ptr_d5d9,
}

impl rt::Destroy for set_NormalPage_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_NormalPage_ptr) { set_NormalPage_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_3e78 {
    pub __tree_: __tree_3934,
}

impl rt::Destroy for set_3e78 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_3e78) { set_3e78::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Tagged_Smi {
    pub __tree_: __tree_Tagged_Smi_480b,
}

impl rt::Destroy for set_Tagged_Smi {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_Tagged_Smi) { set_Tagged_Smi::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_425b {
    pub __tree_: __tree_8dbe,
}

impl rt::Destroy for set_425b {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_425b) { set_425b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_OpIndex {
    pub __tree_: __tree_OpIndex_6ba4,
}

impl rt::Destroy for set_OpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_OpIndex) { set_OpIndex::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Node_ptr {
    pub __tree_: __tree_Node_ptr_6ee6,
}

impl rt::Destroy for set_Node_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_Node_ptr) { set_Node_ptr::dtor(this) }
}

impl rt::Destroy for set_void_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_void_ptr) { set_void_ptr::dtor(this) }
}

impl set_const_CopyAssignable_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_e354::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_const_CopyAssignable_ptr));
    }
}

impl set_const_MoveAssignable_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_bb43::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_const_MoveAssignable_ptr));
    }
}

impl set_const_NotAssignable_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_3cda::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_const_NotAssignable_ptr));
    }
}

impl set_BasePage_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_BasePage_ptr_217d::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_BasePage_ptr));
    }
}

impl set_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_f64_less_f64_allocator_f64::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_f64));
    }
}

impl set_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_f32_less_f32_allocator_f32::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_f32));
    }
}

impl set_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_i64_less_i64_allocator_i64::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_i64));
    }
}

impl set_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_isize_less_isize_allocator_isize::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_isize));
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_RuneRange_8d85::ctor(&raw mut (*this).__tree_, rt::zeroed!(RuneRangeLess));
    }
}

impl set_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_i16_less_i16_allocator_i16::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_i16));
    }
}

impl set_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_i8_less_i8_allocator_i8::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_i8));
    }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_string_0721::ctor(&raw mut (*this).__tree_, rt::zeroed!(Prefilter_LengthThenLex));
    }
}

impl set_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_u8_less_u8_allocator_u8::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_u8));
    }
}

impl set_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_u64_less_u64_allocator_u64::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_u64));
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_u16_less_u16_allocator_u16::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_u16));
    }
}

impl set_NormalPage_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_NormalPage_ptr_d5d9::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_NormalPage_ptr));
    }
}

impl set_Tagged_Smi {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Tagged_Smi_480b::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_Tagged_Smi));
    }
}

impl set_425b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_8dbe::ctor(&raw mut (*this).__tree_, rt::zeroed!(CompareOperandModuloType));
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_OpIndex_6ba4::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_OpIndex));
    }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Node_ptr_6ee6::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_Node_ptr));
    }
}

impl set_3e78 {
    #[inline]
    pub unsafe fn ctor_1299(
        this: *mut Self,
        __f: __wrap_iter_const_PositionTableEntry_ptr,
        __l: __wrap_iter_const_PositionTableEntry_ptr,
        __comp: PositionTableEntryComparer,
    ) {
        __tree_3934::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_d62d(this, __f, __l);
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn __Cr_ctor_set_i32_ref_90ec8(this: *mut Self, __s: *const Self) {
        __tree_i32_less_i32_allocator_i32::__Cr_ctor___tree_i32_less_i32_allocator_i32_ref_2f548(
            &raw mut (*this).__tree_,
            &raw const (*__s).__tree_,
        );
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_set_string_ref_636cc(this: *mut Self, __s: *const Self) -> *mut Self {
        __tree_string_f36e::__Cr_op_assign___tree_string_f36e_ref_91927(
            &raw mut (*this).__tree_,
            &raw const (*__s).__tree_,
        );
        this
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn __Cr_ctor_set_i32_ref_8c177(this: *mut Self, __s: *mut Self) {
        __tree_i32_less_i32_allocator_i32::__Cr_ctor___tree_i32_less_i32_allocator_i32_ref_cec6c(
            &raw mut (*this).__tree_,
            &raw mut (*__s).__tree_,
        );
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn __Cr_ctor_set_usize_ref_37913(this: *mut Self, __s: *mut Self) {
        __tree_usize_less_usize_allocator_usize::__Cr_ctor___tree_usize_less_usize_allocator_usize_ref_0fb6c(
            &raw mut (*this).__tree_,
            &raw mut (*__s).__tree_,
        );
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn ctor_set_OpIndex_ref(this: *mut Self, __s: *mut Self) {
        __tree_OpIndex_6ba4::ctor___tree_OpIndex_6ba4_ref(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn ctor_set_void_ptr_ref(this: *mut Self, __s: *mut Self) {
        __tree_void_ptr_60f7::ctor___tree_void_ptr_60f7_ref(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
    }
}

impl set_i32_less_i32_0a0e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_i32) {
        __tree_i32_less_i32_b11c::ctor(&raw mut (*this).__tree_, __a);
    }
}

impl set_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneIntAllocator) {
        __tree_i32_less_i32_ZoneIntAllocator::ctor(&raw mut (*this).__tree_, __a);
    }
}

impl set_usize_less_usize_85da {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: *const StrongRootAllocator_usize) {
        __tree_usize_less_usize_b382::ctor(&raw mut (*this).__tree_, __a);
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn ctor_initializer_list_i32(this: *mut Self, __il: initializer_list_i32, __comp: less_i32) {
        __tree_i32_less_i32_allocator_i32::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_const_i32_ptr(this, __il.begin(), __il.end());
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn ctor_initializer_list_usize(this: *mut Self, __il: initializer_list_usize, __comp: less_usize) {
        __tree_usize_less_usize_allocator_usize::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_const_usize_ptr(this, __il.begin(), __il.end());
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn ctor_initializer_list_AddressRegion(
        this: *mut Self,
        __il: initializer_list_AddressRegion,
        __comp: AddressRegion_StartAddressLess,
    ) {
        __tree_AddressRegion_e6d1::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_const_AddressRegion_ptr(this, __il.begin(), __il.end());
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn ctor_initializer_list_OpIndex(this: *mut Self, __il: initializer_list_OpIndex, __comp: less_OpIndex) {
        __tree_OpIndex_6ba4::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_const_OpIndex_ptr(this, __il.begin(), __il.end());
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn ctor_initializer_list_void_ptr(
        this: *mut Self,
        __il: initializer_list_void_ptr,
        __comp: less_void_ptr,
    ) {
        __tree_void_ptr_60f7::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_const_void_ptr_ptr(this, __il.begin(), __il.end());
    }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree_string_0721::op_assign(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
        this
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree_usize_less_usize_allocator_usize::op_assign(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
        this
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree_OpIndex_6ba4::op_assign(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
        this
    }
}

impl set_const_CopyAssignable_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_e354::dtor(&raw mut (*this).__tree_); }
}

impl set_const_MoveAssignable_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_bb43::dtor(&raw mut (*this).__tree_); }
}

impl set_const_NotAssignable_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_3cda::dtor(&raw mut (*this).__tree_); }
}

impl set_BasePage_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_BasePage_ptr_217d::dtor(&raw mut (*this).__tree_); }
}

impl set_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_f64_less_f64_allocator_f64::dtor(&raw mut (*this).__tree_); }
}

impl set_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_f32_less_f32_allocator_f32::dtor(&raw mut (*this).__tree_); }
}

impl set_i32_less_i32_0a0e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_i32_less_i32_b11c::dtor(&raw mut (*this).__tree_); }
}

impl set_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_i32_less_i32_ZoneIntAllocator::dtor(&raw mut (*this).__tree_); }
}

impl set_i64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_i64_less_i64_allocator_i64::dtor(&raw mut (*this).__tree_); }
}

impl set_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_isize_less_isize_allocator_isize::dtor(&raw mut (*this).__tree_); }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_RuneRange_8d85::dtor(&raw mut (*this).__tree_); }
}

impl set_i16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_i16_less_i16_allocator_i16::dtor(&raw mut (*this).__tree_); }
}

impl set_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_i8_less_i8_allocator_i8::dtor(&raw mut (*this).__tree_); }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_string_0721::dtor(&raw mut (*this).__tree_); }
}

impl set_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_u8_less_u8_allocator_u8::dtor(&raw mut (*this).__tree_); }
}

impl set_u64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_u64_less_u64_allocator_u64::dtor(&raw mut (*this).__tree_); }
}

impl set_usize_less_usize_85da {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_usize_less_usize_b382::dtor(&raw mut (*this).__tree_); }
}

impl set_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_u16_less_u16_allocator_u16::dtor(&raw mut (*this).__tree_); }
}

impl set_NormalPage_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_NormalPage_ptr_d5d9::dtor(&raw mut (*this).__tree_); }
}

impl set_3e78 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_3934::dtor(&raw mut (*this).__tree_); }
}

impl set_Tagged_Smi {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Tagged_Smi_480b::dtor(&raw mut (*this).__tree_); }
}

impl set_425b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_8dbe::dtor(&raw mut (*this).__tree_); }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_d3a8::dtor(&raw mut (*this).__tree_); }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_OpIndex_6ba4::dtor(&raw mut (*this).__tree_); }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Node_ptr_6ee6::dtor(&raw mut (*this).__tree_); }
}

impl set_BasePage_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_BasePage_ptr_d6b5 {
        __tree_const_iterator_BasePage_ptr_d6b5::new(__tree_BasePage_ptr_217d::begin(&raw mut (*this).__tree_))
    }
}

impl set_f64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_f64_282d {
        __tree_const_iterator_f64_282d::new(__tree_f64_less_f64_allocator_f64::begin(&raw mut (*this).__tree_))
    }
}

impl set_f32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_f32_d918 {
        __tree_const_iterator_f32_d918::new(__tree_f32_less_f32_allocator_f32::begin(&raw mut (*this).__tree_))
    }
}

impl set_i32_less_i32_0a0e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::new(__tree_i32_less_i32_b11c::begin(&raw mut (*this).__tree_))
    }
}

impl set_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::new(__tree_i32_less_i32_ZoneIntAllocator::begin(&raw mut (*this).__tree_))
    }
}

impl set_i64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_i64_5b45 {
        __tree_const_iterator_i64_5b45::new(__tree_i64_less_i64_allocator_i64::begin(&raw mut (*this).__tree_))
    }
}

impl set_isize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_isize_503c {
        __tree_const_iterator_isize_503c::new(__tree_isize_less_isize_allocator_isize::begin(&raw mut (*this).__tree_))
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_RuneRange_47c9 {
        __tree_const_iterator_RuneRange_47c9::new(__tree_RuneRange_8d85::begin(&raw mut (*this).__tree_))
    }
}

impl set_i16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_i16_f842 {
        __tree_const_iterator_i16_f842::new(__tree_i16_less_i16_allocator_i16::begin(&raw mut (*this).__tree_))
    }
}

impl set_i8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_i8_db20 {
        __tree_const_iterator_i8_db20::new(__tree_i8_less_i8_allocator_i8::begin(&raw mut (*this).__tree_))
    }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_60cae(__tree_string_0721::begin(
            &raw mut (*this).__tree_,
        ))
    }
}

impl set_u8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_u8_7503 {
        __tree_const_iterator_u8_7503::new(__tree_u8_less_u8_allocator_u8::begin(&raw mut (*this).__tree_))
    }
}

impl set_u64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_u64_2eff {
        __tree_const_iterator_u64_2eff::new(__tree_u64_less_u64_allocator_u64::begin(&raw mut (*this).__tree_))
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_usize_1501 {
        __tree_const_iterator_usize_1501::new(__tree_usize_less_usize_allocator_usize::begin(&raw mut (*this).__tree_))
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_u16_46ca {
        __tree_const_iterator_u16_46ca::new(__tree_u16_less_u16_allocator_u16::begin(&raw mut (*this).__tree_))
    }
}

impl set_Tagged_Smi {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_Tagged_Smi_9902 {
        __tree_const_iterator_Tagged_Smi_9902::new(__tree_Tagged_Smi_480b::begin(&raw mut (*this).__tree_))
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_void_ptr_6bc2 {
        __tree_const_iterator_void_ptr_6bc2::new(__tree_void_ptr_60f7::begin(&raw mut (*this).__tree_))
    }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_string_3d7e {
        __tree_string_0721::begin_const(&raw const (*this).__tree_)
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_usize_1501 {
        __tree_usize_less_usize_allocator_usize::begin_const(&raw const (*this).__tree_)
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_OpIndex_202a {
        __tree_OpIndex_6ba4::begin(&raw const (*this).__tree_)
    }
}

impl set_const_CopyAssignable_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_9ef8 {
        __tree_const_iterator_9ef8::new(__tree_e354::end(&raw mut (*this).__tree_))
    }
}

impl set_const_MoveAssignable_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_e4f5 {
        __tree_const_iterator_e4f5::new(__tree_bb43::end(&raw mut (*this).__tree_))
    }
}

impl set_const_NotAssignable_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_62c7 {
        __tree_const_iterator_62c7::new(__tree_3cda::end(&raw mut (*this).__tree_))
    }
}

impl set_BasePage_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_BasePage_ptr_d6b5 {
        __tree_const_iterator_BasePage_ptr_d6b5::new(__tree_BasePage_ptr_217d::end(&raw mut (*this).__tree_))
    }
}

impl set_f64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_f64_282d {
        __tree_const_iterator_f64_282d::new(__tree_f64_less_f64_allocator_f64::end(&raw mut (*this).__tree_))
    }
}

impl set_f32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_f32_d918 {
        __tree_const_iterator_f32_d918::new(__tree_f32_less_f32_allocator_f32::end(&raw mut (*this).__tree_))
    }
}

impl set_i32_less_i32_0a0e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::new(__tree_i32_less_i32_b11c::end(&raw mut (*this).__tree_))
    }
}

impl set_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::new(__tree_i32_less_i32_ZoneIntAllocator::end(&raw mut (*this).__tree_))
    }
}

impl set_i64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_i64_5b45 {
        __tree_const_iterator_i64_5b45::new(__tree_i64_less_i64_allocator_i64::end(&raw mut (*this).__tree_))
    }
}

impl set_isize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_isize_503c {
        __tree_const_iterator_isize_503c::new(__tree_isize_less_isize_allocator_isize::end(&raw mut (*this).__tree_))
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_RuneRange_47c9 {
        __tree_const_iterator_RuneRange_47c9::new(__tree_RuneRange_8d85::end(&raw mut (*this).__tree_))
    }
}

impl set_i16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_i16_f842 {
        __tree_const_iterator_i16_f842::new(__tree_i16_less_i16_allocator_i16::end(&raw mut (*this).__tree_))
    }
}

impl set_i8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_i8_db20 {
        __tree_const_iterator_i8_db20::new(__tree_i8_less_i8_allocator_i8::end(&raw mut (*this).__tree_))
    }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_60cae(__tree_string_0721::end(
            &raw mut (*this).__tree_,
        ))
    }
}

impl set_u8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_u8_7503 {
        __tree_const_iterator_u8_7503::new(__tree_u8_less_u8_allocator_u8::end(&raw mut (*this).__tree_))
    }
}

impl set_u64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_u64_2eff {
        __tree_const_iterator_u64_2eff::new(__tree_u64_less_u64_allocator_u64::end(&raw mut (*this).__tree_))
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_u16_46ca {
        __tree_const_iterator_u16_46ca::new(__tree_u16_less_u16_allocator_u16::end(&raw mut (*this).__tree_))
    }
}

impl set_3e78 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_5a1a {
        __tree_const_iterator_5a1a::new(__tree_3934::end(&raw mut (*this).__tree_))
    }
}

impl set_Tagged_Smi {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Tagged_Smi_9902 {
        __tree_const_iterator_Tagged_Smi_9902::new(__tree_Tagged_Smi_480b::end(&raw mut (*this).__tree_))
    }
}

impl set_425b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_a023 {
        __tree_const_iterator_a023::new(__tree_8dbe::end(&raw mut (*this).__tree_))
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_void_ptr_6bc2 {
        __tree_const_iterator_void_ptr_6bc2::new(__tree_void_ptr_60f7::end(&raw mut (*this).__tree_))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_i32_50d3 {
        __tree_i32_less_i32_allocator_i32::end_const(&raw const (*this).__tree_)
    }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_string_3d7e {
        __tree_string_0721::end_const(&raw const (*this).__tree_)
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_usize_1501 {
        __tree_usize_less_usize_allocator_usize::end_const(&raw const (*this).__tree_)
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_OpIndex_202a {
        __tree_OpIndex_6ba4::end(&raw const (*this).__tree_)
    }
}

impl set_e53c {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __tree_const_iterator_aa6b { Self::begin(this) }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_AddressRegion_e6d1::size(&raw const (*this).__tree_) == 0 }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_OpIndex_6ba4::size(&raw const (*this).__tree_) == 0 }
}

impl set_const_CopyAssignable_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_e354::size(&raw const (*this).__tree_) }
}

impl set_const_MoveAssignable_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_bb43::size(&raw const (*this).__tree_) }
}

impl set_const_NotAssignable_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_3cda::size(&raw const (*this).__tree_) }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_6cd1::size(&raw const (*this).__tree_) }
}

impl set_f64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_f64_less_f64_allocator_f64::size(&raw const (*this).__tree_)
    }
}

impl set_f32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_f32_less_f32_allocator_f32::size(&raw const (*this).__tree_)
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_i32_less_i32_allocator_i32::size(&raw const (*this).__tree_)
    }
}

impl set_i64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_i64_less_i64_allocator_i64::size(&raw const (*this).__tree_)
    }
}

impl set_isize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_isize_less_isize_allocator_isize::size(&raw const (*this).__tree_)
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_RuneRange_8d85::size(&raw const (*this).__tree_) }
}

impl set_i16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_i16_less_i16_allocator_i16::size(&raw const (*this).__tree_)
    }
}

impl set_i8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_i8_less_i8_allocator_i8::size(&raw const (*this).__tree_) }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_string_0721::size(&raw const (*this).__tree_) }
}

impl set_u8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_u8_less_u8_allocator_u8::size(&raw const (*this).__tree_) }
}

impl set_u64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_u64_less_u64_allocator_u64::size(&raw const (*this).__tree_)
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_usize_less_usize_allocator_usize::size(&raw const (*this).__tree_)
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_u16_less_u16_allocator_u16::size(&raw const (*this).__tree_)
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_AddressRegion_e6d1::size(&raw const (*this).__tree_) }
}

impl set_Region_ptr_AddressEndOrder {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_Region_ptr_aff2::size(&raw const (*this).__tree_) }
}

impl set_NormalPage_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_NormalPage_ptr_d5d9::size(&raw const (*this).__tree_) }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_OpIndex_6ba4::size(&raw const (*this).__tree_) }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_Node_ptr_6ee6::size(&raw const (*this).__tree_) }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_void_ptr_60f7::size(&raw const (*this).__tree_) }
}

impl set_const_CopyAssignable_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *const CopyAssignable) -> pair_0094 {
        pair_0094::new_b69b(__tree_e354::__emplace_unique_CopyAssignable_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_const_MoveAssignable_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *const MoveAssignable) -> pair_8ec0 {
        pair_8ec0::new_affd(__tree_bb43::__emplace_unique_MoveAssignable_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_const_NotAssignable_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *const NotAssignable) -> pair_95af {
        pair_95af::new_900f(__tree_3cda::__emplace_unique_NotAssignable_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_BasePage_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *mut BasePage) -> pair_ad82 {
        pair_ad82::new_a954(__tree_BasePage_ptr_217d::__emplace_unique_BasePage_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_f64 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const f64) -> pair_369a {
        pair_369a::new_7552(__tree_f64_less_f64_allocator_f64::__emplace_unique_f64_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_f32 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const f32) -> pair_6833 {
        pair_6833::new_3e22(__tree_f32_less_f32_allocator_f32::__emplace_unique_f32_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_i32_less_i32_0a0e {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const i32) -> pair_c45a {
        pair_c45a::new_874e(__tree_i32_less_i32_b11c::__emplace_unique_i32_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_i64 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const i64) -> pair_6573 {
        pair_6573::new_70f2(__tree_i64_less_i64_allocator_i64::__emplace_unique_i64_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_isize {
    #[inline]
    pub unsafe fn __Cr_insert_isize_ref_68fd4(this: *mut Self, __v: *const isize) -> pair_81bd {
        pair_81bd::new_df24(__tree_isize_less_isize_allocator_isize::__emplace_unique_isize_ref(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn __Cr_insert_RuneRange_ref_c797f(this: *mut Self, __v: *const RuneRange) -> pair_cff8 {
        pair_cff8::new_e31f(__tree_RuneRange_8d85::__emplace_unique_RuneRange_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_i16 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const i16) -> pair_4e09 {
        pair_4e09::new_fcec(__tree_i16_less_i16_allocator_i16::__emplace_unique_i16_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_i8 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const i8) -> pair_26d0 {
        pair_26d0::new_885a(__tree_i8_less_i8_allocator_i8::__emplace_unique_i8_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_u8 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const u8) -> pair_176e {
        pair_176e::new_4256(__tree_u8_less_u8_allocator_u8::__emplace_unique_u8_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_u64 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const u64) -> pair_b651 {
        pair_b651::new_a3d5(__tree_u64_less_u64_allocator_u64::__emplace_unique_u64_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const u16) -> pair_54c6 {
        pair_54c6::new_e058(__tree_u16_less_u16_allocator_u16::__emplace_unique_u16_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_425b {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const InstructionOperand) -> pair_e8d7 {
        pair_e8d7::new_a019(__tree_8dbe::__emplace_unique_InstructionOperand_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const OpIndex) -> pair_1444 {
        pair_1444::new_44c7(__tree_OpIndex_6ba4::__emplace_unique_OpIndex_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *mut Node) -> pair_3f41 {
        pair_3f41::new_f3f1(__tree_Node_ptr_6ee6::__emplace_unique_Node_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn insert_const_i32_ptr(this: *mut Self, __first: *const i32, __last: *const i32) {
        __tree_i32_less_i32_allocator_i32::__insert_range_unique_const_i32_ptr_const_i32_ptr(
            &raw mut (*this).__tree_,
            __first,
            __last,
        );
    }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn insert_b9fb(
        this: *mut Self,
        __first: __tree_const_iterator_string_3d7e,
        __last: __tree_const_iterator_string_3d7e,
    ) {
        __tree_string_0721::__insert_range_unique_402a(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn insert_const_usize_ptr(this: *mut Self, __first: *const usize, __last: *const usize) {
        __tree_usize_less_usize_allocator_usize::__insert_range_unique_const_usize_ptr_const_usize_ptr(
            &raw mut (*this).__tree_,
            __first,
            __last,
        );
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn insert_const_AddressRegion_ptr(
        this: *mut Self,
        __first: *const AddressRegion,
        __last: *const AddressRegion,
    ) {
        __tree_AddressRegion_e6d1::__insert_range_unique_adf4(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_3e78 {
    #[inline]
    pub unsafe fn insert_d62d(
        this: *mut Self,
        __first: __wrap_iter_const_PositionTableEntry_ptr,
        __last: __wrap_iter_const_PositionTableEntry_ptr,
    ) {
        __tree_3934::__insert_range_unique_04d2(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn insert_const_OpIndex_ptr(this: *mut Self, __first: *const OpIndex, __last: *const OpIndex) {
        __tree_OpIndex_6ba4::__insert_range_unique_070b(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn insert_const_void_ptr_ptr(
        this: *mut Self,
        __first: *const *mut rt::c_void,
        __last: *const *mut rt::c_void,
    ) {
        __tree_void_ptr_60f7::__insert_range_unique_3337(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn __Cr_insert_i32_ref_f43d0(this: *mut Self, __v: *mut i32) -> pair_c45a {
        pair_c45a::new_874e(__tree_i32_less_i32_allocator_i32::__emplace_unique_i32(&raw mut (*this).__tree_, __v))
    }
}

impl set_isize {
    #[inline]
    pub unsafe fn __Cr_insert_isize_ref_1f364(this: *mut Self, __v: *mut isize) -> pair_81bd {
        pair_81bd::new_df24(__tree_isize_less_isize_allocator_isize::__emplace_unique_isize(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn __Cr_insert_RuneRange_ref_af66f(this: *mut Self, __v: *mut RuneRange) -> pair_cff8 {
        pair_cff8::new_e31f(__tree_RuneRange_8d85::__emplace_unique_RuneRange(&raw mut (*this).__tree_, __v))
    }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut string) -> pair_3654 {
        pair_3654::new_3b76(__tree_string_0721::__emplace_unique_string(&raw mut (*this).__tree_, __v))
    }
}

impl set_u32 {
    #[inline]
    pub unsafe fn __Cr_insert_u32_ref_1fc8e(this: *mut Self, __v: *mut u32) -> pair_b217 {
        pair_b217::new_8724(__tree_u32_less_u32_allocator_u32::__emplace_unique_u32(&raw mut (*this).__tree_, __v))
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn __Cr_insert_usize_ref_5b593(this: *mut Self, __v: *mut usize) -> pair_5f22 {
        pair_5f22::new_e996(__tree_usize_less_usize_allocator_usize::__emplace_unique_usize(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_usize_less_usize_85da {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut usize) -> pair_5f22 {
        pair_5f22::new_e996(__tree_usize_less_usize_b382::__emplace_unique_usize(&raw mut (*this).__tree_, __v))
    }
}

impl set_NormalPage_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut *mut NormalPage) -> pair_009e {
        pair_009e::new_c862(__tree_NormalPage_ptr_d5d9::__emplace_unique_NormalPage_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl set_Tagged_Smi {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut Tagged_Smi) -> pair_ee2c {
        pair_ee2c::new_214d(__tree_Tagged_Smi_480b::__emplace_unique_Tagged_Smi(&raw mut (*this).__tree_, __v))
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn __Cr_insert_void_ptr_ref_f03fd(this: *mut Self, __v: *mut *mut rt::c_void) -> pair_ae6f {
        pair_ae6f::new_e891(__tree_void_ptr_60f7::__emplace_unique_void_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn insert___tree_const_iterator_i32_50d3(
        this: *mut Self,
        __p: __tree_const_iterator_i32_50d3,
        __v: *mut i32,
    ) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::new(
            __tree_i32_less_i32_allocator_i32::__emplace_hint_unique_i32(&raw mut (*this).__tree_, __p, __v).first,
        )
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator_RuneRange_47c9,
    ) -> __tree_const_iterator_RuneRange_47c9 {
        __tree_const_iterator_RuneRange_47c9::new(__tree_RuneRange_8d85::erase(&raw mut (*this).__tree_, __p))
    }
}

impl set_string_LengthThenLex {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_string_3d7e) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_60cae(__tree_string_0721::erase(
            &raw mut (*this).__tree_,
            __p,
        ))
    }
}

impl set_const_CopyAssignable_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *const CopyAssignable) -> usize {
        __tree_e354::__erase_unique_const_CopyAssignable_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl set_const_MoveAssignable_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *const MoveAssignable) -> usize {
        __tree_bb43::__erase_unique_const_MoveAssignable_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl set_const_NotAssignable_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *const NotAssignable) -> usize {
        __tree_3cda::__erase_unique_const_NotAssignable_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __tree_i32_less_i32_allocator_i32::__erase_unique_i32(&raw mut (*this).__tree_, __k)
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const usize) -> usize {
        __tree_usize_less_usize_allocator_usize::__erase_unique_usize(&raw mut (*this).__tree_, __k)
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_RuneRange_8d85::clear(&raw mut (*this).__tree_); }
}

impl set_const_CopyAssignable_ptr {
    // set operations:
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const CopyAssignable) -> __tree_const_iterator_9ef8 {
        __tree_const_iterator_9ef8::new(__tree_e354::find_const_CopyAssignable_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl set_const_MoveAssignable_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const MoveAssignable) -> __tree_const_iterator_e4f5 {
        __tree_const_iterator_e4f5::new(__tree_bb43::find_const_MoveAssignable_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl set_const_NotAssignable_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const NotAssignable) -> __tree_const_iterator_62c7 {
        __tree_const_iterator_62c7::new(__tree_3cda::find_const_NotAssignable_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl set_isize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const isize) -> __tree_const_iterator_isize_503c {
        __tree_const_iterator_isize_503c::new(__tree_isize_less_isize_allocator_isize::find_isize(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const RuneRange) -> __tree_const_iterator_RuneRange_47c9 {
        __tree_const_iterator_RuneRange_47c9::new(__tree_RuneRange_8d85::find_RuneRange(&raw mut (*this).__tree_, __k))
    }
}

impl set_3e78 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const PositionTableEntry) -> __tree_const_iterator_5a1a {
        __tree_const_iterator_5a1a::new(__tree_3934::find_PositionTableEntry(&raw mut (*this).__tree_, __k))
    }
}

impl set_425b {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const InstructionOperand) -> __tree_const_iterator_a023 {
        __tree_const_iterator_a023::new(__tree_8dbe::find_InstructionOperand(&raw mut (*this).__tree_, __k))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const i32) -> __tree_const_iterator_i32_50d3 {
        __tree_i32_less_i32_allocator_i32::find_i32_const(&raw const (*this).__tree_, __k)
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const OpIndex) -> __tree_const_iterator_OpIndex_202a {
        __tree_OpIndex_6ba4::find_OpIndex(&raw const (*this).__tree_, __k)
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut HeapObjectHeader) -> usize {
        __tree_6cd1::__count_unique_HeapObjectHeader_ptr(&raw const (*this).__tree_, __k)
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const i32) -> usize {
        __tree_i32_less_i32_allocator_i32::__count_unique_i32(&raw const (*this).__tree_, __k)
    }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut Node) -> usize {
        __tree_Node_ptr_6ee6::__count_unique_Node_ptr(&raw const (*this).__tree_, __k)
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const OpIndex) -> bool {
        op_ne___tree_const_iterator_OpIndex_202a_ref(Self::find(this, __k), Self::end(this))
    }
}

#[inline]
pub unsafe fn op_eq_i32_less_i32_allocator_i32(__x: *const set_i32, __y: *const set_i32) -> bool {
    set_i32::size(__x) == set_i32::size(__y)
        && equal_188d(set_i32::begin_const(__x), set_i32::end_const(__x), set_i32::begin_const(__y))
}

#[inline]
pub unsafe fn op_eq_usize_less_usize_allocator_usize(__x: *const set_usize, __y: *const set_usize) -> bool {
    set_usize::size(__x) == set_usize::size(__y)
        && equal_7628(set_usize::begin_const(__x), set_usize::end_const(__x), set_usize::begin_const(__y))
}

#[inline]
pub unsafe fn op_eq_void_ptr_1aea(__x: *const set_void_ptr, __y: *const set_void_ptr) -> bool {
    set_void_ptr::size(__x) == set_void_ptr::size(__y)
        && equal_df3b(set_void_ptr::begin_const(__x), set_void_ptr::end_const(__x), set_void_ptr::begin_const(__y))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiset_Node_ptr {
    pub __tree_: __tree_Node_ptr_7bf9,
}

impl rt::Destroy for multiset_Node_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut multiset_Node_ptr) { multiset_Node_ptr::dtor(this) }
}

impl multiset_Node_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Node_ptr_7bf9::ctor(
            &raw mut (*this).__tree_,
            rt::zeroed!(crate::src::copies::lib::__functional::operations::less_Node_ptr),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Node_ptr_7bf9::dtor(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_Node_ptr_7bf9::begin(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_Node_ptr_7bf9::end(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_Node_ptr_7bf9::size(&raw const (*this).__tree_) }

    #[inline]
    pub unsafe fn __Cr_insert_Node_ptr_ref_61a45(
        this: *mut Self,
        __v: *const *mut crate::src::compiler::node::Node,
    ) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_const_iterator_Node_ptr_cf3d::new(__tree_Node_ptr_7bf9::__emplace_multi_Node_ptr_ref(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_insert_Node_ptr_ref_a089d(
        this: *mut Self,
        __v: *mut *mut crate::src::compiler::node::Node,
    ) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_const_iterator_Node_ptr_cf3d::new(__tree_Node_ptr_7bf9::__emplace_multi_Node_ptr(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut crate::src::compiler::node::Node) -> usize {
        __tree_Node_ptr_7bf9::__count_multi_Node_ptr(&raw const (*this).__tree_, __k)
    }
}

#[inline]
pub unsafe fn op_eq_Node_ptr_b462(__x: *const multiset_Node_ptr, __y: *const multiset_Node_ptr) -> bool {
    multiset_Node_ptr::size(__x) == multiset_Node_ptr::size(__y)
        && equal_9937(multiset_Node_ptr::begin(__x), multiset_Node_ptr::end(__x), multiset_Node_ptr::begin(__y))
}

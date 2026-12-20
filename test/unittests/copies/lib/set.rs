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

use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_258_5e7bb;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_3934, __tree_8dbe,
    __tree_AddressRegion_e6d1, __tree_Node_ptr_7bf9, __tree_OpIndex_6ba4, __tree_RuneRange_8d85,
    __tree_Tagged_Smi_480b, __tree_const_iterator_5a1a, __tree_const_iterator_Node_ptr_cf3d,
    __tree_const_iterator_OpIndex_202a, __tree_const_iterator_RuneRange_47c9, __tree_const_iterator_Tagged_Smi_9902,
    __tree_const_iterator_a023, __tree_const_iterator_f32_d918, __tree_const_iterator_f64_282d,
    __tree_const_iterator_i16_f842, __tree_const_iterator_i32_50d3, __tree_const_iterator_i64_5b45,
    __tree_const_iterator_i8_db20, __tree_const_iterator_isize_503c, __tree_const_iterator_string_3d7e,
    __tree_const_iterator_u16_c121, __tree_const_iterator_u32_9018, __tree_const_iterator_u64_2eff,
    __tree_const_iterator_u8_7503, __tree_const_iterator_usize_1501, __tree_f32_less_f32_allocator_f32,
    __tree_f64_less_f64_allocator_f64, __tree_i16_less_i16_allocator_i16, __tree_i32_less_i32_ZoneIntAllocator,
    __tree_i32_less_i32_allocator_i32, __tree_i32_less_i32_b11c, __tree_i64_less_i64_allocator_i64,
    __tree_i8_less_i8_allocator_i8, __tree_isize_less_isize_allocator_isize, __tree_string_0721, __tree_string_f36e,
    __tree_u16_less_u16_allocator_u16, __tree_u32_less_u32_allocator_u32, __tree_u64_less_u64_allocator_u64,
    __tree_u8_less_u8_allocator_u8, __tree_usize_less_usize_allocator_usize, __tree_usize_less_usize_b382,
};
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::{
    RuneRangeSet, __Cr_set_Node_ptr_85d80, multiset, set_3e78, set_425b, set_AddressRegion_StartAddressLess,
    set_BasePage_ptr, set_NormalPage_ptr, set_OpIndex, set_Tagged_Smi, set_f32, set_f64, set_i16, set_i32,
    set_i32_less_i32_0a0e, set_i32_less_i32_ZoneIntAllocator, set_i64, set_i8, set_isize, set_string,
    set_string_LengthThenLex, set_u16, set_u32, set_u64, set_u8, set_usize, set_usize_less_usize_85da, set_void_ptr,
};
use crate::lib::string::basic_string;
use crate::src::base::address_region::{AddressRegion, AddressRegion_StartAddressLess};
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::heap::heap::StrongRootAllocator_usize;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::test_::unittests::copies::lib::__algorithm::equal::{equal_188d, equal_7628};
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::third_party::re2::src::re2::regexp::RuneRange;

impl rt::Destroy for set_BasePage_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_BasePage_ptr) { set_BasePage_ptr::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_f64) { set_f64::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_f32) { set_f32::__Cr_dtor_92975(this) }
}

impl rt::Destroy for set_i32_less_i32_0a0e {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i32_less_i32_0a0e) { set_i32_less_i32_0a0e::__Cr_dtor_2040a(this) }
}

impl rt::Destroy for set_i32_less_i32_ZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i32_less_i32_ZoneIntAllocator) {
        set_i32_less_i32_ZoneIntAllocator::__Cr_dtor_8fd71(this)
    }
}

impl rt::Destroy for set_i64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i64) { set_i64::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_isize) { set_isize::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_i16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i16) { set_i16::__Cr_dtor_92975(this) }
}

impl rt::Destroy for set_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i8) { set_i8::__Cr_dtor_92975(this) }
}

impl rt::Destroy for set_u64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_u64) { set_u64::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_usize_less_usize_85da {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_usize_less_usize_85da) { set_usize_less_usize_85da::__Cr_dtor_a3662(this) }
}

impl rt::Destroy for set_NormalPage_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_NormalPage_ptr) { set_NormalPage_ptr::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_3e78 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_3e78) { set_3e78::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_Tagged_Smi {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_Tagged_Smi) { set_Tagged_Smi::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_425b {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_425b) { set_425b::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_OpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_OpIndex) { set_OpIndex::__Cr_dtor_92975(this) }
}

impl rt::Destroy for __Cr_set_Node_ptr_85d80 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_set_Node_ptr_85d80) { __Cr_set_Node_ptr_85d80::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_void_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_void_ptr) { set_void_ptr::__Cr_dtor_573f9(this) }
}

impl set_3e78 {
    #[inline]
    pub unsafe fn ctor_1299(
        this: *mut Self,
        __f: __wrap_iter<*const PositionTableEntry>,
        __l: __wrap_iter<*const PositionTableEntry>,
        __comp: PositionTableEntryComparer,
    ) {
        __tree_3934::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);
        Self::insert_d62d(this, __f, __l);
    }

    #[inline]
    pub unsafe fn insert_d62d(
        this: *mut Self,
        __first: __wrap_iter<*const PositionTableEntry>,
        __last: __wrap_iter<*const PositionTableEntry>,
    ) {
        __tree_3934::__insert_range_unique_04d2(&raw mut (*this).__tree_, __first, __last);
    }

    /// set operations:
    #[inline]
    pub unsafe fn find_PositionTableEntry_ref(
        this: *mut Self,
        __k: *const PositionTableEntry,
    ) -> __tree_const_iterator_5a1a {
        __tree_const_iterator_5a1a::__Cr_new_T_f762f(__tree_3934::find_PositionTableEntry(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn ctor_set_i32_ref(this: *mut Self, __s: *const Self) {
        __tree_i32_less_i32_allocator_i32::__Cr_ctor_T_d1a23(&raw mut (*this).__tree_, &raw const (*__s).__tree_);
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_i32(
        this: *mut Self,
        __il: initializer_list<i32>,
        __comp: __Cr_less_755af<i32>,
    ) {
        __tree_i32_less_i32_allocator_i32::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);
        Self::insert_const_i32_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_const_i32_ptr(this: *mut Self, __first: *const i32, __last: *const i32) {
        __tree_i32_less_i32_allocator_i32::__insert_range_unique_const_i32_ptr_const_i32_ptr(
            &raw mut (*this).__tree_,
            __first,
            __last,
        );
    }

    #[inline]
    pub unsafe fn __Cr_insert_i32_ref_f43d0(
        this: *mut Self,
        __v: *mut i32,
    ) -> pair<__tree_const_iterator_i32_50d3, bool> {
        pair::<__tree_const_iterator_i32_50d3, bool>::__Cr_new_T_185_989d9(
            __tree_i32_less_i32_allocator_i32::__emplace_unique_i32(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn insert___tree_const_iterator_i32_50d3(
        this: *mut Self,
        __p: __tree_const_iterator_i32_50d3,
        __v: *mut i32,
    ) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::__Cr_new_T_f762f(
            __tree_i32_less_i32_allocator_i32::__emplace_hint_unique_i32(&raw mut (*this).__tree_, __p, __v).first,
        )
    }

    #[inline]
    pub unsafe fn erase_i32_ref(this: *mut Self, __k: *const i32) -> usize {
        __tree_i32_less_i32_allocator_i32::__Cr___erase_unique_i32_i32_ref_2222_c8624(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_i32_ref_const(this: *const Self, __k: *const i32) -> __tree_const_iterator_i32_50d3 {
        __tree_i32_less_i32_allocator_i32::__Cr_find_i32_i32_ref_const_1267_c1fcb(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn __Cr_count_i32_ref_const_660c7(this: *const Self, __k: *const i32) -> usize {
        __tree_i32_less_i32_allocator_i32::__Cr___count_unique_i32_i32_ref_const_2244_b0bba(
            &raw const (*this).__tree_,
            __k,
        )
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

impl set_i32_less_i32_0a0e {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_i32_ref(this: *mut Self, __a: RecyclingZoneAllocator<i32>) {
        __tree_i32_less_i32_b11c::ctor_RecyclingZoneAllocator_i32_ref(&raw mut (*this).__tree_, __a);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2040a(this: *mut Self) {
        __tree_i32_less_i32_b11c::__Cr_dtor_0eb23(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_insert_i32_ref_509ea(
        this: *mut Self,
        __v: *const i32,
    ) -> pair<__tree_const_iterator_i32_50d3, bool> {
        pair::<__tree_const_iterator_i32_50d3, bool>::__Cr_new_T_185_989d9(
            __tree_i32_less_i32_b11c::__Cr___emplace_unique_i32_ref_i32_ref_1076_bf55d(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn ctor_ZoneIntAllocator_ref(this: *mut Self, __a: ZoneAllocator<i32>) {
        __tree_i32_less_i32_ZoneIntAllocator::ctor_ZoneIntAllocator_ref(&raw mut (*this).__tree_, __a);
    }
}

impl set_usize_less_usize_85da {
    #[inline]
    pub unsafe fn ctor_StrongRootAllocator_usize_ref(this: *mut Self, __a: *const StrongRootAllocator_usize) {
        __tree_usize_less_usize_b382::ctor_StrongRootAllocator_usize_ref(&raw mut (*this).__tree_, __a);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a3662(this: *mut Self) {
        __tree_usize_less_usize_b382::__Cr_dtor_7fe07(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_insert_usize_ref_be524(
        this: *mut Self,
        __v: *mut usize,
    ) -> pair<__tree_const_iterator_usize_1501, bool> {
        pair::<__tree_const_iterator_usize_1501, bool>::__Cr_new_T_185_989d9(
            __tree_usize_less_usize_b382::__Cr___emplace_unique_usize_usize_ref_1076_104fe(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn ctor_initializer_list_usize(
        this: *mut Self,
        __il: initializer_list<usize>,
        __comp: __Cr_less_755af<usize>,
    ) {
        __tree_usize_less_usize_allocator_usize::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);
        Self::insert_const_usize_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_const_usize_ptr(this: *mut Self, __first: *const usize, __last: *const usize) {
        __tree_usize_less_usize_allocator_usize::__insert_range_unique_const_usize_ptr_const_usize_ptr(
            &raw mut (*this).__tree_,
            __first,
            __last,
        );
    }

    #[inline]
    pub unsafe fn __Cr_insert_usize_ref_5b593(
        this: *mut Self,
        __v: *mut usize,
    ) -> pair<__tree_const_iterator_usize_1501, bool> {
        pair::<__tree_const_iterator_usize_1501, bool>::__Cr_new_T_185_989d9(
            __tree_usize_less_usize_allocator_usize::__Cr___emplace_unique_usize_usize_ref_1076_3e2a5(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn erase_usize_ref(this: *mut Self, __k: *const usize) -> usize {
        __tree_usize_less_usize_allocator_usize::__Cr___erase_unique_usize_usize_ref_2222_70ca2(
            &raw mut (*this).__tree_,
            __k,
        )
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn ctor_initializer_list_AddressRegion(
        this: *mut Self,
        __il: initializer_list<AddressRegion>,
        __comp: AddressRegion_StartAddressLess,
    ) {
        __tree_AddressRegion_e6d1::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);
        Self::insert_const_AddressRegion_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_const_AddressRegion_ptr(
        this: *mut Self,
        __first: *const AddressRegion,
        __last: *const AddressRegion,
    ) {
        __tree_AddressRegion_e6d1::__insert_range_unique_adf4(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_OpIndex {
    #[inline]
    pub unsafe fn ctor_initializer_list_OpIndex(
        this: *mut Self,
        __il: initializer_list<OpIndex>,
        __comp: __Cr_less_755af<OpIndex>,
    ) {
        __tree_OpIndex_6ba4::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);
        Self::insert_const_OpIndex_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn op_assign_set_OpIndex_ref(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree_OpIndex_6ba4::op_assign___tree_OpIndex_6ba4_ref(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_insert_OpIndex_ref_5b300(
        this: *mut Self,
        __v: *const OpIndex,
    ) -> pair<__tree_const_iterator_OpIndex_202a, bool> {
        pair::<__tree_const_iterator_OpIndex_202a, bool>::__Cr_new_T_185_989d9(
            __tree_OpIndex_6ba4::__emplace_unique_OpIndex_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_const_OpIndex_ptr(this: *mut Self, __first: *const OpIndex, __last: *const OpIndex) {
        __tree_OpIndex_6ba4::__insert_range_unique_070b(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn find_OpIndex_ref(this: *const Self, __k: *const OpIndex) -> __tree_const_iterator_OpIndex_202a {
        __tree_OpIndex_6ba4::find_OpIndex_const(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn contains_OpIndex_ref(this: *const Self, __k: *const OpIndex) -> bool {
        __Cr_op_ne_T_T_76893::<OpIndex, __Cr___tree_node_51565<OpIndex>>(
            Self::find_OpIndex_ref(this, __k),
            Self::__Cr_end_const_3a711::<__Cr___tree_node_51565<OpIndex>>(this),
        )
    }
}

impl set_f64 {
    #[inline]
    pub unsafe fn insert_f64_ref(this: *mut Self, __v: *const f64) -> pair<__tree_const_iterator_f64_282d, bool> {
        pair::<__tree_const_iterator_f64_282d, bool>::__Cr_new_T_185_989d9(
            __tree_f64_less_f64_allocator_f64::__emplace_unique_f64_ref(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_f32 {
    #[inline]
    pub unsafe fn insert_f32_ref(this: *mut Self, __v: *const f32) -> pair<__tree_const_iterator_f32_d918, bool> {
        pair::<__tree_const_iterator_f32_d918, bool>::__Cr_new_T_185_989d9(
            __tree_f32_less_f32_allocator_f32::__emplace_unique_f32_ref(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_i64 {
    #[inline]
    pub unsafe fn insert_i64_ref(this: *mut Self, __v: *const i64) -> pair<__tree_const_iterator_i64_5b45, bool> {
        pair::<__tree_const_iterator_i64_5b45, bool>::__Cr_new_T_185_989d9(
            __tree_i64_less_i64_allocator_i64::__emplace_unique_i64_ref(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_isize {
    #[inline]
    pub unsafe fn __Cr_insert_isize_ref_68fd4(
        this: *mut Self,
        __v: *const isize,
    ) -> pair<__tree_const_iterator_isize_503c, bool> {
        pair::<__tree_const_iterator_isize_503c, bool>::__Cr_new_T_185_989d9(
            __tree_isize_less_isize_allocator_isize::__emplace_unique_isize_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_isize_ref_1f364(
        this: *mut Self,
        __v: *mut isize,
    ) -> pair<__tree_const_iterator_isize_503c, bool> {
        pair::<__tree_const_iterator_isize_503c, bool>::__Cr_new_T_185_989d9(
            __tree_isize_less_isize_allocator_isize::__emplace_unique_isize(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn find_isize_ref(this: *mut Self, __k: *const isize) -> __tree_const_iterator_isize_503c {
        __tree_const_iterator_isize_503c::__Cr_new_T_f762f(
            __tree_isize_less_isize_allocator_isize::__Cr_find_isize_isize_ref_1259_20ee8(
                &raw mut (*this).__tree_,
                __k,
            ),
        )
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn __Cr_insert_RuneRange_ref_c797f(
        this: *mut Self,
        __v: *const RuneRange,
    ) -> pair<__tree_const_iterator_RuneRange_47c9, bool> {
        pair::<__tree_const_iterator_RuneRange_47c9, bool>::__Cr_new_T_185_989d9(
            __tree_RuneRange_8d85::__emplace_unique_RuneRange_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_RuneRange_ref_af66f(
        this: *mut Self,
        __v: *mut RuneRange,
    ) -> pair<__tree_const_iterator_RuneRange_47c9, bool> {
        pair::<__tree_const_iterator_RuneRange_47c9, bool>::__Cr_new_T_185_989d9(
            __tree_RuneRange_8d85::__emplace_unique_RuneRange(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn find_RuneRange_ref(this: *mut Self, __k: *const RuneRange) -> __tree_const_iterator_RuneRange_47c9 {
        __tree_const_iterator_RuneRange_47c9::__Cr_new_T_f762f(__tree_RuneRange_8d85::find_RuneRange(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_i16 {
    #[inline]
    pub unsafe fn insert_i16_ref(this: *mut Self, __v: *const i16) -> pair<__tree_const_iterator_i16_f842, bool> {
        pair::<__tree_const_iterator_i16_f842, bool>::__Cr_new_T_185_989d9(
            __tree_i16_less_i16_allocator_i16::__emplace_unique_i16_ref(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_i8 {
    #[inline]
    pub unsafe fn insert_i8_ref(this: *mut Self, __v: *const i8) -> pair<__tree_const_iterator_i8_db20, bool> {
        pair::<__tree_const_iterator_i8_db20, bool>::__Cr_new_T_185_989d9(
            __tree_i8_less_i8_allocator_i8::__emplace_unique_i8_ref(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_u8 {
    #[inline]
    pub unsafe fn insert_u8_ref(this: *mut Self, __v: *const u8) -> pair<__tree_const_iterator_u8_7503, bool> {
        pair::<__tree_const_iterator_u8_7503, bool>::__Cr_new_T_185_989d9(
            __tree_u8_less_u8_allocator_u8::__emplace_unique_u8_ref(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_u64 {
    #[inline]
    pub unsafe fn insert_u64_ref(this: *mut Self, __v: *const u64) -> pair<__tree_const_iterator_u64_2eff, bool> {
        pair::<__tree_const_iterator_u64_2eff, bool>::__Cr_new_T_185_989d9(
            __tree_u64_less_u64_allocator_u64::__emplace_unique_u64_ref(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn __Cr_insert_u16_ref_8f0e5(
        this: *mut Self,
        __v: *const u16,
    ) -> pair<__tree_const_iterator_u16_c121, bool> {
        pair::<__tree_const_iterator_u16_c121, bool>::__Cr_new_T_185_989d9(
            __tree_u16_less_u16_allocator_u16::__emplace_unique_u16_ref_u16_ref_1076(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_425b {
    #[inline]
    pub unsafe fn __Cr_insert_InstructionOperand_ref_91df3(
        this: *mut Self,
        __v: *const InstructionOperand,
    ) -> pair<__tree_const_iterator_a023, bool> {
        pair::<__tree_const_iterator_a023, bool>::__Cr_new_T_185_989d9(
            __tree_8dbe::__emplace_unique_InstructionOperand_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_InstructionOperand_ref_8a310(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> __tree_const_iterator_a023 {
        __tree_const_iterator_a023::__Cr_new_T_f762f(
            __tree_8dbe::__Cr_find_InstructionOperand_InstructionOperand_ref_1259_00e08(&raw mut (*this).__tree_, __k),
        )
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

    #[inline]
    pub unsafe fn __Cr_insert_string_ref_a2104(
        this: *mut Self,
        __v: *mut basic_string<i8>,
    ) -> pair<__tree_const_iterator_string_3d7e, bool> {
        pair::<__tree_const_iterator_string_3d7e, bool>::__Cr_new_T_185_989d9(
            __tree_string_0721::__Cr___emplace_unique_string_string_ref_1076_47733(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn erase___tree_const_iterator_string_3d7e(
        this: *mut Self,
        __p: __tree_const_iterator_string_3d7e,
    ) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new_T_f762f(
            __tree_string_0721::erase___tree_const_iterator_string_3d7e(&raw mut (*this).__tree_, __p),
        )
    }
}

impl set_u32 {
    #[inline]
    pub unsafe fn __Cr_insert_u32_ref_1fc8e(
        this: *mut Self,
        __v: *mut u32,
    ) -> pair<__tree_const_iterator_u32_9018, bool> {
        pair::<__tree_const_iterator_u32_9018, bool>::__Cr_new_T_185_989d9(
            __tree_u32_less_u32_allocator_u32::__emplace_unique_u32(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_Tagged_Smi {
    #[inline]
    pub unsafe fn insert_Tagged_Smi_ref(
        this: *mut Self,
        __v: *mut Tagged_Smi,
    ) -> pair<__tree_const_iterator_Tagged_Smi_9902, bool> {
        pair::<__tree_const_iterator_Tagged_Smi_9902, bool>::__Cr_new_T_185_989d9(
            __tree_Tagged_Smi_480b::__emplace_unique_Tagged_Smi(&raw mut (*this).__tree_, __v),
        )
    }
}

#[inline]
pub unsafe fn op_eq_i32_less_i32_allocator_i32(__x: *const set_i32, __y: *const set_i32) -> bool {
    set_i32::__Cr_size_const_35003(__x) == set_i32::__Cr_size_const_35003(__y)
        && equal_188d(
            set_i32::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<i32>>(__x),
            set_i32::__Cr_end_const_3a711::<__Cr___tree_node_51565<i32>>(__x),
            set_i32::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<i32>>(__y),
        )
}

#[inline]
pub unsafe fn op_eq_usize_less_usize_allocator_usize(__x: *const set_usize, __y: *const set_usize) -> bool {
    set_usize::__Cr_size_const_35003(__x) == set_usize::__Cr_size_const_35003(__y)
        && equal_7628(
            set_usize::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<usize, usize>>(__x),
            set_usize::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<usize, usize>>(__x),
            set_usize::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<usize, usize>>(__y),
        )
}

#[inline]
pub unsafe fn op_eq_void_ptr_1aea(__x: *const set_void_ptr, __y: *const set_void_ptr) -> bool {
    set_void_ptr::__Cr_size_const_35003(__x) == set_void_ptr::__Cr_size_const_35003(__y)
        && __Cr_equal_T_T_T_258_5e7bb::<rt::c_void>(
            set_void_ptr::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(__x),
            set_void_ptr::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(__x),
            set_void_ptr::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*mut rt::c_void, *mut rt::c_void>>(__y),
        )
}

impl rt::Destroy for multiset<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut multiset<*mut Node>) { <multiset<*mut Node>>::__Cr_dtor_fe289(this) }
}

impl multiset<*mut Node> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Node_ptr_7bf9::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, rt::zeroed!(__Cr_less_755af<*mut Node>));
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fe289(this: *mut Self) { __tree_Node_ptr_7bf9::__Cr_dtor_13655(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_Node_ptr_7bf9::begin_const::<__Cr___tree_node_c55ed<*mut Node, *mut Node>>(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_Node_ptr_7bf9::end_const::<__Cr___tree_node_c55ed<*mut Node, *mut Node>>(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_Node_ptr_7bf9::size(&raw const (*this).__tree_) }

    #[inline]
    pub unsafe fn __Cr_insert_Node_ptr_ref_61a45(
        this: *mut Self,
        __v: *mut Node,
    ) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_const_iterator_Node_ptr_cf3d::__Cr_new_T_f762f(__tree_Node_ptr_7bf9::__emplace_multi(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_insert_Node_ptr_ref_a089d(
        this: *mut Self,
        __v: *mut Node,
    ) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_const_iterator_Node_ptr_cf3d::__Cr_new_T_f762f(__tree_Node_ptr_7bf9::__emplace_multi(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut Node) -> usize {
        __tree_Node_ptr_7bf9::__count_multi_Node_ptr(&raw const (*this).__tree_, __k)
    }
}

#[inline]
pub unsafe fn op_eq_Node_ptr_b462(__x: *const multiset<*mut Node>, __y: *const multiset<*mut Node>) -> bool {
    <multiset<*mut Node>>::size(__x) == <multiset<*mut Node>>::size(__y)
        && __Cr_equal_T_T_T_258_5e7bb::<Node>(
            <multiset<*mut Node>>::begin_const(__x),
            <multiset<*mut Node>>::end(__x),
            <multiset<*mut Node>>::begin_const(__y),
        )
}

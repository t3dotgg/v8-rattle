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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__functional::operations::{__Cr_less_755af, less_string_view};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__memory::allocator::{__Cr_allocator_Segment_030b8, op_eq};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_Segment_void_ptr_b157e, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893,
    __tree_165f, __tree_16d0, __tree_3e43, __tree_40f9, __tree_6cd1, __tree_AddressRegion_e6d1, __tree_Candidate_5708,
    __tree_Impl_ptr_1fa0, __tree_LiveRange_ptr_48db, __tree_Node_ptr_f7d2, __tree_OpIndex_3013,
    __tree_PropertyKey_fe47, __tree_RpoNumber_b1c7, __tree_RpoNumber_ec60, __tree_Segment_7d6c, __tree_String16_f71d,
    __tree_ValueNode_ptr_6a81, __tree_WeakCallbackItem_8269, __tree_c6c1, __tree_const_Block_ptr_46e2,
    __tree_const_iterator_03b5, __tree_const_iterator_0a46, __tree_const_iterator_3e30, __tree_const_iterator_5034,
    __tree_const_iterator_6317, __tree_const_iterator_6c4e, __tree_const_iterator_9905,
    __tree_const_iterator_AddressRegion_518b, __tree_const_iterator_Candidate_7836,
    __tree_const_iterator_Impl_ptr_eb42, __tree_const_iterator_LiveRange_ptr_e887, __tree_const_iterator_Node_ptr_cf3d,
    __tree_const_iterator_OpIndex_202a, __tree_const_iterator_PropertyKey_d7fb, __tree_const_iterator_RpoNumber_8633,
    __tree_const_iterator_Segment_007c, __tree_const_iterator_String16_d93e, __tree_const_iterator_ValueNode_ptr_3da6,
    __tree_const_iterator_WeakCallbackItem_59bd, __tree_const_iterator_a023, __tree_const_iterator_aa6b,
    __tree_const_iterator_const_Block_ptr_9e07, __tree_const_iterator_i32_50d3, __tree_const_iterator_string_3d7e,
    __tree_const_iterator_u16_c121, __tree_const_iterator_u32_9018, __tree_const_iterator_u8_7503,
    __tree_const_iterator_usize_1501, __tree_const_iterator_void_ptr_6bc2, __tree_d3a8, __tree_f569, __tree_f9ff,
    __tree_i32_less_i32_ZoneIntAllocator, __tree_i32_less_i32_allocator_i32, __tree_string_f36e,
    __tree_string_view_1a31, __tree_u16_less_u16_allocator_u16, __tree_u32_less_u32_ZoneAllocator_u32,
    __tree_u32_less_u32_allocator_u32, __tree_u8_less_u8_allocator_u8, __tree_usize_less_usize_allocator_usize,
    __tree_void_ptr_60f7,
};
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::set::{
    __Cr_set_Node_ptr_b0570, __Cr_set_Segment_6c00f, multiset_LiveRange_ptr_9b38, set_0747, set_3e82, set_84e0,
    set_9a49, set_AddressRegion_StartAddressLess, set_BasicBlock_ptr, set_Candidate_04dc, set_HeapObjectHeader_ptr,
    set_Impl_ptr_7e4c, set_Node_ptr_085b, set_OpIndex_c1e0, set_PropertyKey_060a, set_RpoNumber, set_RpoNumber_271b,
    set_String16, set_Tagged_AccessorPair, set_ValueNode_ptr_02b1, set_Variable_ptr, set_WeakCallbackItem_const_Struct,
    set_bdbb, set_const_Block_ptr_0a45, set_const_MemoryChunk_ptr, set_e53c, set_i32,
    set_i32_less_i32_ZoneIntAllocator, set_shared_ptr_NativeModule, set_string, set_string_view, set_u16, set_u32,
    set_u32_less_u32_ZoneAllocator_u32, set_u8, set_usize, set_void_ptr,
};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::ast::modules::SourceTextModuleDescriptor_AstModuleRequest;
use crate::src::base::address_region::AddressRegion;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::register_allocator::{LinearScanAllocator_UnhandledLiveRangeOrdering, LiveRange};
use crate::src::compiler::code_assembler::CodeAssemblerVariable_Impl;
use crate::src::compiler::js_inlining_heuristic::JSInliningHeuristic_Candidate;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::StoreOp;
use crate::src::compiler::turboshaft::wasm_revec_reducer::StoreLoadInfo;
use crate::src::handles::handles::Handle;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_WeakCallbackItem;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet_Struct;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::inspector::string_16::String16;
use crate::src::maglev::maglev_ir::{InlinedAllocation, PropertyKey, ValueNode};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
use crate::src::zone::zone_allocator::ZoneAllocator;

impl rt::Destroy for set_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_u16) { set_u16::__Cr_dtor_92975(this) }
}

impl rt::Destroy for set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i32) { set_i32::__Cr_dtor_92975(this) }
}

impl rt::Destroy for set_shared_ptr_NativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_shared_ptr_NativeModule) { set_shared_ptr_NativeModule::__Cr_dtor_c13f5(this) }
}

impl rt::Destroy for set_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_u8) { set_u8::__Cr_dtor_92975(this) }
}

impl rt::Destroy for set_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_u32) { set_u32::__Cr_dtor_92975(this) }
}

impl rt::Destroy for set_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_usize) { set_usize::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for __Cr_set_Segment_6c00f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_set_Segment_6c00f) { __Cr_set_Segment_6c00f::__Cr_dtor_92975(this) }
}

impl rt::Destroy for set_Tagged_AccessorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_Tagged_AccessorPair) { set_Tagged_AccessorPair::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_Variable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_Variable_ptr) { set_Variable_ptr::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for __Cr_set_Node_ptr_b0570 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_set_Node_ptr_b0570) { __Cr_set_Node_ptr_b0570::__Cr_dtor_573f9(this) }
}

impl rt::Destroy for set_RpoNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_RpoNumber) { set_RpoNumber::__Cr_dtor_92975(this) }
}

impl rt::Destroy for set_BasicBlock_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_BasicBlock_ptr) { set_BasicBlock_ptr::__Cr_dtor_573f9(this) }
}

impl set_WeakCallbackItem_const_Struct {
    #[inline]
    pub unsafe fn ctor_Struct_ref(this: *mut Self, __comp: OldToNewRememberedSet_Struct) {
        __tree_WeakCallbackItem_8269::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);
    }

    #[inline]
    pub unsafe fn insert_WeakCallbackItem_ref(
        this: *mut Self,
        __v: *const MarkingWorklists_WeakCallbackItem,
    ) -> pair<__tree_const_iterator_WeakCallbackItem_59bd, bool> {
        pair::<__tree_const_iterator_WeakCallbackItem_59bd, bool>::__Cr_new_T_185_989d9(
            __tree_WeakCallbackItem_8269::__emplace_unique_WeakCallbackItem_ref(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn ctor_set_u16_ref(this: *mut Self, __s: *const Self) {
        __tree_u16_less_u16_allocator_u16::ctor___tree_u16_less_u16_allocator_u16_ref(
            &raw mut (*this).__tree_,
            &raw const (*__s).__tree_,
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_u16(
        this: *mut Self,
        __il: initializer_list<u16>,
        __comp: __Cr_less_755af<u16>,
    ) {
        __tree_u16_less_u16_allocator_u16::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);
        Self::insert_const_u16_ptr(this, __il.begin(), __il.end());
    }

    // modifiers:

    #[inline]
    pub unsafe fn emplace_u16_ref(this: *mut Self, __args: *mut u16) -> pair<__tree_const_iterator_u16_c121, bool> {
        pair::<__tree_const_iterator_u16_c121, bool>::__Cr_new_T_185_989d9(
            __tree_u16_less_u16_allocator_u16::__emplace_unique_u16_ref_1076::<*mut u16>(
                &raw mut (*this).__tree_,
                __args,
            ),
        )
    }

    #[inline]
    pub unsafe fn insert_const_u16_ptr(this: *mut Self, __first: *const u16, __last: *const u16) {
        __tree_u16_less_u16_allocator_u16::__insert_range_unique_const_u16_ptr_const_u16_ptr(
            &raw mut (*this).__tree_,
            __first,
            __last,
        );
    }

    #[inline]
    pub unsafe fn __Cr_insert_u16_ref_ce376(
        this: *mut Self,
        __v: *mut u16,
    ) -> pair<__tree_const_iterator_u16_c121, bool> {
        pair::<__tree_const_iterator_u16_c121, bool>::__Cr_new_T_185_989d9(
            __tree_u16_less_u16_allocator_u16::__emplace_unique_u16_ref_1076::<u16>(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn erase_u16_ref(this: *mut Self, __k: *const u16) -> usize {
        __tree_u16_less_u16_allocator_u16::__erase_unique_u16(&raw mut (*this).__tree_, __k)
    }

    /// set operations:
    #[inline]
    pub unsafe fn find_u16_ref(this: *mut Self, __k: *const u16) -> __tree_const_iterator_u16_c121 {
        __tree_const_iterator_u16_c121::__Cr_new_T_f762f(__tree_u16_less_u16_allocator_u16::find_u16(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find_u16_ref_const(this: *const Self, __k: *const u16) -> __tree_const_iterator_u16_c121 {
        __tree_u16_less_u16_allocator_u16::find_u16_const(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn count_u16_ref(this: *const Self, __k: *const u16) -> usize {
        __tree_u16_less_u16_allocator_u16::__count_unique_u16(&raw const (*this).__tree_, __k)
    }
}

impl set_const_Block_ptr_0a45 {
    #[inline]
    pub unsafe fn ctor_set_const_Block_ptr_0a45_ref(this: *mut Self, __s: *const Self) {
        __tree_const_Block_ptr_46e2::__Cr_ctor_T_0ba99(&raw mut (*this).__tree_, &raw const (*__s).__tree_);
    }

    #[inline]
    pub unsafe fn insert_Block_ptr_ref(
        this: *mut Self,
        __v: *const *const Block,
    ) -> pair<__tree_const_iterator_const_Block_ptr_9e07, bool> {
        pair::<__tree_const_iterator_const_Block_ptr_9e07, bool>::__Cr_new_T_185_989d9(
            __tree_const_Block_ptr_46e2::__emplace_unique_Block_ptr_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn find_Block_ptr_ref(
        this: *mut Self,
        __k: *const *const Block,
    ) -> __tree_const_iterator_const_Block_ptr_9e07 {
        __tree_const_iterator_const_Block_ptr_9e07::__Cr_new_T_f762f(__tree_const_Block_ptr_46e2::find_const_Block_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn ctor_set_usize_ref(this: *mut Self, __s: *const Self) {
        __tree_usize_less_usize_allocator_usize::ctor___tree_usize_less_usize_allocator_usize_ref(
            &raw mut (*this).__tree_,
            &raw const (*__s).__tree_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_insert_usize_ref_aaf95(
        this: *mut Self,
        __v: *const usize,
    ) -> pair<__tree_const_iterator_usize_1501, bool> {
        pair::<__tree_const_iterator_usize_1501, bool>::__Cr_new_T_185_989d9(
            __tree_usize_less_usize_allocator_usize::__emplace_unique_usize_ref_usize_ref_1076(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn find_usize_ref(this: *mut Self, __k: *const usize) -> __tree_const_iterator_usize_1501 {
        __tree_const_iterator_usize_1501::__Cr_new_T_f762f(__tree_usize_less_usize_allocator_usize::find_usize(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_string_less_string_ref_e0677(
        this: *mut Self,
        __il: initializer_list<basic_string<i8>>,
        __comp: __Cr_less_755af<basic_string<i8>>,
    ) {
        __tree_string_f36e::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);
        Self::__Cr_insert_const_string_ptr_string_ptr_string_ptr_783_85d29(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_set_string_ref_a9546(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree_string_f36e::__Cr_op_assign___tree_string_f36e_ref_7a37f(
            &raw mut (*this).__tree_,
            &raw mut (*__s).__tree_,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_insert_string_ref_b454c(
        this: *mut Self,
        __v: *const basic_string<i8>,
    ) -> pair<__tree_const_iterator_string_3d7e, bool> {
        pair::<__tree_const_iterator_string_3d7e, bool>::__Cr_new_T_185_989d9(
            __tree_string_f36e::__Cr___emplace_unique_string_ref_string_ref_1076_27d9c(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_const_string_ptr_string_ptr_string_ptr_783_85d29(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        __tree_string_f36e::__insert_range_unique_const_string_ptr_eb1e(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn __Cr_insert_string_ref_2a76d(
        this: *mut Self,
        __v: *mut basic_string<i8>,
    ) -> pair<__tree_const_iterator_string_3d7e, bool> {
        pair::<__tree_const_iterator_string_3d7e, bool>::__Cr_new_T_185_989d9(
            __tree_string_f36e::__Cr___emplace_unique_string_string_ref_1076_f4709(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_cbb86(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> __tree_const_iterator_string_3d7e {
        __tree_string_f36e::__Cr_find_string_string_ref_const_1267_61917(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_const_i8_ptr_less_string_0(
        this: *mut Self,
        __k: *const *const i8,
    ) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new_T_f762f(__tree_string_f36e::find_const_i8_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find_const_i8_ptr_less_string_0_const(
        this: *const Self,
        __k: *const *const i8,
    ) -> __tree_const_iterator_string_3d7e {
        __tree_string_f36e::__Cr_find_const_i8_ptr_i8_ptr_ref_const_1267_02eea(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn count_string_ref(this: *const Self, __k: *const basic_string<i8>) -> usize {
        __tree_string_f36e::__Cr___count_unique_string_string_ref_const_2244_0b357(&raw const (*this).__tree_, __k)
    }
}

impl set_string_view {
    #[inline]
    pub unsafe fn ctor_initializer_list_string_view(
        this: *mut Self,
        __il: initializer_list_string_view,
        __comp: less_string_view,
    ) {
        __tree_string_view_1a31::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);
        Self::insert_const_string_view_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_const_string_view_ptr(
        this: *mut Self,
        __first: *const basic_string_view<i8, char_traits_i8>,
        __last: *const basic_string_view<i8, char_traits_i8>,
    ) {
        __tree_string_view_1a31::__insert_range_unique_6427(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn count_string_view_ref(this: *const Self, __k: *const basic_string_view<i8, char_traits_i8>) -> usize {
        __tree_string_view_1a31::__count_unique_string_view(&raw const (*this).__tree_, __k)
    }
}

impl set_u8 {
    #[inline]
    pub unsafe fn ctor_initializer_list_ElementsKind(
        this: *mut Self,
        __il: initializer_list<u8>,
        __comp: __Cr_less_755af<u8>,
    ) {
        __tree_u8_less_u8_allocator_u8::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __comp);
        Self::insert_const_ElementsKind_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn __Cr_insert_ElementsKind_ref_2b6bb(
        this: *mut Self,
        __v: *const ElementsKind,
    ) -> pair<__tree_const_iterator_u8_7503, bool> {
        pair::<__tree_const_iterator_u8_7503, bool>::__Cr_new_T_185_989d9(
            __tree_u8_less_u8_allocator_u8::__emplace_unique_ElementsKind_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_const_ElementsKind_ptr(
        this: *mut Self,
        __first: *const ElementsKind,
        __last: *const ElementsKind,
    ) {
        __tree_u8_less_u8_allocator_u8::__insert_range_unique_fe66(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn __Cr_insert_ElementsKind_ref_be360(
        this: *mut Self,
        __v: *mut ElementsKind,
    ) -> pair<__tree_const_iterator_u8_7503, bool> {
        pair::<__tree_const_iterator_u8_7503, bool>::__Cr_new_T_185_989d9(
            __tree_u8_less_u8_allocator_u8::__emplace_unique_ElementsKind(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_String16 {
    #[inline]
    pub unsafe fn __Cr_dtor_cc4f5(this: *mut Self) { __tree_String16_f71d::__Cr_dtor_60e86(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert___tree_const_iterator_String16_d93e(
        this: *mut Self,
        __p: __tree_const_iterator_String16_d93e,
        __v: *const String16,
    ) -> __tree_const_iterator_String16_d93e {
        __tree_const_iterator_String16_d93e::__Cr_new_T_f762f(
            __tree_String16_f71d::__emplace_hint_unique_String16_ref(&raw mut (*this).__tree_, __p, __v).first,
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_45d06(this: *mut Self) {
        __tree_String16_f71d::__Cr_clear_abff0(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn find_String16_ref(this: *mut Self, __k: *const String16) -> __tree_const_iterator_String16_d93e {
        __tree_const_iterator_String16_d93e::__Cr_new_T_f762f(__tree_String16_f71d::find_String16(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn rbegin_const(this: *const Self) -> reverse_iterator<__tree_const_iterator_Segment_007c> {
        reverse_iterator::<__tree_const_iterator_Segment_007c>::new(Self::__Cr_end_const_3a711::<
            __Cr___tree_node_Segment_void_ptr_b157e,
        >(this))
    }

    #[inline]
    pub unsafe fn rend_const(this: *const Self) -> reverse_iterator<__tree_const_iterator_Segment_007c> {
        reverse_iterator::<__tree_const_iterator_Segment_007c>::new(Self::__Cr_begin_const_c3da7::<
            __Cr___tree_node_Segment_void_ptr_b157e,
        >(this))
    }

    #[inline]
    pub unsafe fn merge_less_Segment(this: *mut Self, __source: *mut Self) {
        rt::check!(op_eq::<SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>>(Self::get_allocator(__source), Self::get_allocator(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"set:837: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        __tree_Segment_7d6c::__node_handle_merge_unique_less_Segment(
            &raw mut (*this).__tree_,
            &raw mut (*__source).__tree_,
        );
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __s: *mut Self) {
        __tree_Segment_7d6c::swap___tree_Segment_7d6c_ref(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
    }

    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> __Cr_allocator_Segment_030b8 {
        __tree_Segment_7d6c::__Cr___alloc_const_1eefe(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn find_Segment_ref(
        this: *mut Self,
        __k: *const SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
    ) -> __tree_const_iterator_Segment_007c {
        __tree_const_iterator_Segment_007c::__Cr_new_T_f762f(__tree_Segment_7d6c::find_Segment_ref(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn __Cr_cbegin_const_7fecb(this: *const Self) -> __tree_const_iterator_i32_50d3 {
        Self::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<i32>>(this)
    }

    #[inline]
    pub unsafe fn emplace_Builtin_ref(
        this: *mut Self,
        __args: *mut Builtin,
    ) -> pair<__tree_const_iterator_i32_50d3, bool> {
        pair::<__tree_const_iterator_i32_50d3, bool>::__Cr_new_T_185_989d9(
            __tree_i32_less_i32_allocator_i32::__emplace_unique_Builtin_ref(&raw mut (*this).__tree_, __args),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_i32_ref_4ba5f(
        this: *mut Self,
        __v: *const i32,
    ) -> pair<__tree_const_iterator_i32_50d3, bool> {
        pair::<__tree_const_iterator_i32_50d3, bool>::__Cr_new_T_185_989d9(
            __tree_i32_less_i32_allocator_i32::__emplace_unique_i32_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn find_i32_ref(this: *mut Self, __k: *const i32) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::__Cr_new_T_f762f(__tree_i32_less_i32_allocator_i32::find_i32(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn count_Builtin_ref(this: *const Self, __k: *const Builtin) -> usize {
        __tree_i32_less_i32_allocator_i32::__count_unique_Builtin(&raw const (*this).__tree_, __k)
    }
}

impl set_9a49 {
    #[inline]
    pub unsafe fn cend(this: *const Self) -> __tree_const_iterator_3e30 { Self::__Cr_end_const_c1a97(this) }

    #[inline]
    pub unsafe fn insert_StoreLoadInfo_StoreOp_ref(
        this: *mut Self,
        __v: *const StoreLoadInfo<StoreOp>,
    ) -> pair<__tree_const_iterator_3e30, bool> {
        pair::<__tree_const_iterator_3e30, bool>::__Cr_new_T_185_989d9(
            __tree_c6c1::__emplace_unique_StoreLoadInfo_StoreOp_ref(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn __Cr_insert_i32_ref_c7de8(
        this: *mut Self,
        __v: *const i32,
    ) -> pair<__tree_const_iterator_i32_50d3, bool> {
        pair::<__tree_const_iterator_i32_50d3, bool>::__Cr_new_T_185_989d9(
            __tree_i32_less_i32_ZoneIntAllocator::__Cr___emplace_unique_i32_ref_i32_ref_1076_4975f(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_count_i32_ref_const_32c43(this: *const Self, __k: *const i32) -> usize {
        __tree_i32_less_i32_ZoneIntAllocator::__count_unique_i32(&raw const (*this).__tree_, __k)
    }
}

impl set_3e82 {
    #[inline]
    pub unsafe fn insert_tuple_ValueNode_ptr_i32_ref(
        this: *mut Self,
        __v: *const tuple_ValueNode_ptr_i32,
    ) -> pair<__tree_const_iterator_9905, bool> {
        pair::<__tree_const_iterator_9905, bool>::__Cr_new_T_185_989d9(
            __tree_40f9::__emplace_unique_tuple_ValueNode_ptr_i32_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_30ad(
        this: *mut Self,
        __first: __tree_const_iterator_9905,
        __last: __tree_const_iterator_9905,
    ) {
        __tree_40f9::__insert_range_unique_bcda(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_u32 {
    #[inline]
    pub unsafe fn __Cr_insert_u32_ref_cc683(
        this: *mut Self,
        __v: *const u32,
    ) -> pair<__tree_const_iterator_u32_9018, bool> {
        pair::<__tree_const_iterator_u32_9018, bool>::__Cr_new_T_185_989d9(
            __tree_u32_less_u32_allocator_u32::__emplace_unique_u32_ref_u32_ref_1076(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_u32_less_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn __Cr_insert_u32_ref_f79f6(
        this: *mut Self,
        __v: *const u32,
    ) -> pair<__tree_const_iterator_u32_9018, bool> {
        pair::<__tree_const_iterator_u32_9018, bool>::__Cr_new_T_185_989d9(
            __tree_u32_less_u32_ZoneAllocator_u32::__emplace_unique_u32_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_u32_ref_6eb96(
        this: *mut Self,
        __v: *mut u32,
    ) -> pair<__tree_const_iterator_u32_9018, bool> {
        pair::<__tree_const_iterator_u32_9018, bool>::__Cr_new_T_185_989d9(
            __tree_u32_less_u32_ZoneAllocator_u32::__emplace_unique_u32(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn find_u32_ref(this: *mut Self, __k: *const u32) -> __tree_const_iterator_u32_9018 {
        __tree_const_iterator_u32_9018::__Cr_new_T_f762f(__tree_u32_less_u32_ZoneAllocator_u32::find_u32(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_Tagged_AccessorPair {
    #[inline]
    pub unsafe fn insert_Tagged_AccessorPair_ref(
        this: *mut Self,
        __v: *const internal_Tagged_c3d49<AccessorPair>,
    ) -> pair<__tree_const_iterator_0a46, bool> {
        pair::<__tree_const_iterator_0a46, bool>::__Cr_new_T_185_989d9(
            __tree_16d0::__emplace_unique_Tagged_AccessorPair_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn find_Tagged_AccessorPair_ref(
        this: *mut Self,
        __k: *const internal_Tagged_c3d49<AccessorPair>,
    ) -> __tree_const_iterator_0a46 {
        __tree_const_iterator_0a46::__Cr_new_T_f762f(__tree_16d0::find_Tagged_AccessorPair(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_Impl_ptr_7e4c {
    #[inline]
    pub unsafe fn insert_Impl_ptr_ref(
        this: *mut Self,
        __v: *const *mut CodeAssemblerVariable_Impl,
    ) -> pair<__tree_const_iterator_Impl_ptr_eb42, bool> {
        pair::<__tree_const_iterator_Impl_ptr_eb42, bool>::__Cr_new_T_185_989d9(
            __tree_Impl_ptr_1fa0::__emplace_unique_Impl_ptr_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn erase_Impl_ptr_ref(this: *mut Self, __k: *const *mut CodeAssemblerVariable_Impl) -> usize {
        __tree_Impl_ptr_1fa0::__erase_unique_Impl_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn __Cr_insert_InstructionOperand_ref_de166(
        this: *mut Self,
        __v: *const InstructionOperand,
    ) -> pair<__tree_const_iterator_a023, bool> {
        pair::<__tree_const_iterator_a023, bool>::__Cr_new_T_185_989d9(
            __tree_d3a8::__emplace_unique_InstructionOperand_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_69cd(
        this: *mut Self,
        __first: __tree_const_iterator_a023,
        __last: __tree_const_iterator_a023,
    ) {
        __tree_d3a8::__insert_range_unique_cb77(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn erase_InstructionOperand_ref(this: *mut Self, __k: *const InstructionOperand) -> usize {
        __tree_d3a8::__Cr___erase_unique_InstructionOperand_InstructionOperand_ref_2222_187e1(
            &raw mut (*this).__tree_,
            __k,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_InstructionOperand_ref_b0586(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> __tree_const_iterator_a023 {
        __tree_const_iterator_a023::__Cr_new_T_f762f(__tree_d3a8::find_InstructionOperand(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find_InstructionOperand_ref_const(
        this: *const Self,
        __k: *const InstructionOperand,
    ) -> __tree_const_iterator_a023 {
        __tree_d3a8::__Cr_find_InstructionOperand_InstructionOperand_ref_const_1267_bb1e9(
            &raw const (*this).__tree_,
            __k,
        )
    }
}

impl set_Candidate_04dc {
    #[inline]
    pub unsafe fn insert_Candidate_ref(
        this: *mut Self,
        __v: *const JSInliningHeuristic_Candidate,
    ) -> pair<__tree_const_iterator_Candidate_7836, bool> {
        pair::<__tree_const_iterator_Candidate_7836, bool>::__Cr_new_T_185_989d9(
            __tree_Candidate_5708::__emplace_unique_Candidate_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn erase___tree_const_iterator_Candidate_7836(
        this: *mut Self,
        __p: __tree_const_iterator_Candidate_7836,
    ) -> __tree_const_iterator_Candidate_7836 {
        __tree_const_iterator_Candidate_7836::__Cr_new_T_f762f(__tree_Candidate_5708::erase(
            &raw mut (*this).__tree_,
            __p,
        ))
    }
}

impl set_RpoNumber_271b {
    #[inline]
    pub unsafe fn __Cr_insert_RpoNumber_ref_6a5ab(
        this: *mut Self,
        __v: *const RpoNumber,
    ) -> pair<__tree_const_iterator_RpoNumber_8633, bool> {
        pair::<__tree_const_iterator_RpoNumber_8633, bool>::__Cr_new_T_185_989d9(
            __tree_RpoNumber_b1c7::__emplace_unique_RpoNumber_ref(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_OpIndex_c1e0 {
    #[inline]
    pub unsafe fn __Cr_insert_OpIndex_ref_1a1ff(
        this: *mut Self,
        __v: *const OpIndex,
    ) -> pair<__tree_const_iterator_OpIndex_202a, bool> {
        pair::<__tree_const_iterator_OpIndex_202a, bool>::__Cr_new_T_185_989d9(
            __tree_OpIndex_3013::__emplace_unique_OpIndex_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn erase_OpIndex_ref(this: *mut Self, __k: *const OpIndex) -> usize {
        __tree_OpIndex_3013::__Cr___erase_unique_OpIndex_OpIndex_ref_2222_6b6a4(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn count_OpIndex_ref(this: *const Self, __k: *const OpIndex) -> usize {
        __tree_OpIndex_3013::__Cr___count_unique_OpIndex_OpIndex_ref_const_2244_c8fdc(&raw const (*this).__tree_, __k)
    }
}

impl set_PropertyKey_060a {
    #[inline]
    pub unsafe fn __Cr_insert_PropertyKey_ref_d104d(
        this: *mut Self,
        __v: *const PropertyKey,
    ) -> pair<__tree_const_iterator_PropertyKey_d7fb, bool> {
        pair::<__tree_const_iterator_PropertyKey_d7fb, bool>::__Cr_new_T_185_989d9(
            __tree_PropertyKey_fe47::__emplace_unique_PropertyKey_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_c084(
        this: *mut Self,
        __first: __tree_const_iterator_PropertyKey_d7fb,
        __last: __tree_const_iterator_PropertyKey_d7fb,
    ) {
        __tree_PropertyKey_fe47::__insert_range_unique_a88f(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn __Cr_insert_PropertyKey_ref_11115(
        this: *mut Self,
        __v: *mut PropertyKey,
    ) -> pair<__tree_const_iterator_PropertyKey_d7fb, bool> {
        pair::<__tree_const_iterator_PropertyKey_d7fb, bool>::__Cr_new_T_185_989d9(
            __tree_PropertyKey_fe47::__emplace_unique_PropertyKey(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn insert___tree_const_iterator_6c4e(
        this: *mut Self,
        __p: __tree_const_iterator_6c4e,
        __v: *const *mut HeapObjectHeader,
    ) -> __tree_const_iterator_6c4e {
        __tree_const_iterator_6c4e::__Cr_new_T_f762f(
            __tree_6cd1::__emplace_hint_unique_HeapObjectHeader_ptr_ref(&raw mut (*this).__tree_, __p, __v).first,
        )
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn __Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_cdf55(
        this: *mut Self,
        __p: __tree_const_iterator_AddressRegion_518b,
        __v: *const AddressRegion,
    ) -> __tree_const_iterator_AddressRegion_518b {
        __tree_const_iterator_AddressRegion_518b::__Cr_new_T_f762f(
            __tree_AddressRegion_e6d1::__emplace_hint_unique_AddressRegion_ref(&raw mut (*this).__tree_, __p, __v)
                .first,
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_f9d28(
        this: *mut Self,
        __p: __tree_const_iterator_AddressRegion_518b,
        __v: *mut AddressRegion,
    ) -> __tree_const_iterator_AddressRegion_518b {
        __tree_const_iterator_AddressRegion_518b::__Cr_new_T_f762f(
            __tree_AddressRegion_e6d1::__emplace_hint_unique_AddressRegion(&raw mut (*this).__tree_, __p, __v).first,
        )
    }

    #[inline]
    pub unsafe fn lower_bound_AddressRegion_ref(
        this: *mut Self,
        __k: *const AddressRegion,
    ) -> __tree_const_iterator_AddressRegion_518b {
        __tree_const_iterator_AddressRegion_518b::__Cr_new_T_f762f(
            __tree_AddressRegion_e6d1::__lower_bound_unique_AddressRegion(&raw mut (*this).__tree_, __k),
        )
    }
}

impl set_const_MemoryChunk_ptr {
    #[inline]
    pub unsafe fn insert_MemoryChunk_ptr_ref(
        this: *mut Self,
        __v: *mut *const MemoryChunk,
    ) -> pair<__tree_const_iterator_5034, bool> {
        pair::<__tree_const_iterator_5034, bool>::__Cr_new_T_185_989d9(
            __tree_f569::__emplace_unique_const_MemoryChunk_ptr(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn upper_bound_MemoryChunk_ptr_ref(
        this: *const Self,
        __k: *const *const MemoryChunk,
    ) -> __tree_const_iterator_5034 {
        __tree_f569::__upper_bound_unique_const_MemoryChunk_ptr(&raw const (*this).__tree_, __k)
    }
}

impl set_e53c {
    #[inline]
    pub unsafe fn insert_AstModuleRequest_ptr_ref(
        this: *mut Self,
        __v: *mut *const SourceTextModuleDescriptor_AstModuleRequest,
    ) -> pair<__tree_const_iterator_aa6b, bool> {
        pair::<__tree_const_iterator_aa6b, bool>::__Cr_new_T_185_989d9(
            __tree_3e43::__emplace_unique_const_AstModuleRequest_ptr(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_bdbb {
    #[inline]
    pub unsafe fn insert_Handle_SourceTextModule_ref(
        this: *mut Self,
        __v: *mut Handle<SourceTextModule>,
    ) -> pair<__tree_const_iterator_6317, bool> {
        pair::<__tree_const_iterator_6317, bool>::__Cr_new_T_185_989d9(
            __tree_165f::__emplace_unique_Handle_SourceTextModule(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn find_Handle_SourceTextModule_ref(
        this: *mut Self,
        __k: *const Handle<SourceTextModule>,
    ) -> __tree_const_iterator_6317 {
        __tree_const_iterator_6317::__Cr_new_T_f762f(__tree_165f::find_Handle_SourceTextModule(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_RpoNumber {
    #[inline]
    pub unsafe fn __Cr_insert_RpoNumber_ref_458c2(
        this: *mut Self,
        __v: *mut RpoNumber,
    ) -> pair<__tree_const_iterator_RpoNumber_8633, bool> {
        pair::<__tree_const_iterator_RpoNumber_8633, bool>::__Cr_new_T_185_989d9(
            __tree_RpoNumber_ec60::__emplace_unique_RpoNumber(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn find_RpoNumber_ref(this: *const Self, __k: *const RpoNumber) -> __tree_const_iterator_RpoNumber_8633 {
        __tree_RpoNumber_ec60::find_RpoNumber(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn contains_RpoNumber_ref(this: *const Self, __k: *const RpoNumber) -> bool {
        __Cr_op_ne_T_T_76893::<RpoNumber, __Cr___tree_node_51565<RpoNumber>>(
            Self::find_RpoNumber_ref(this, __k),
            Self::__Cr_end_const_3a711::<__Cr___tree_node_51565<RpoNumber>>(this),
        )
    }
}

impl set_ValueNode_ptr_02b1 {
    #[inline]
    pub unsafe fn insert_ValueNode_ptr_ref(
        this: *mut Self,
        __v: *mut *mut ValueNode,
    ) -> pair<__tree_const_iterator_ValueNode_ptr_3da6, bool> {
        pair::<__tree_const_iterator_ValueNode_ptr_3da6, bool>::__Cr_new_T_185_989d9(
            __tree_ValueNode_ptr_6a81::__emplace_unique_ValueNode_ptr(&raw mut (*this).__tree_, __v),
        )
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn erase___tree_const_iterator_void_ptr_6bc2(
        this: *mut Self,
        __f: __tree_const_iterator_void_ptr_6bc2,
        __l: __tree_const_iterator_void_ptr_6bc2,
    ) -> __tree_const_iterator_void_ptr_6bc2 {
        __tree_const_iterator_void_ptr_6bc2::__Cr_new_T_f762f(__tree_void_ptr_60f7::__Cr_erase_T_T_025b5(
            &raw mut (*this).__tree_,
            __f,
            __l,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound(this: *mut Self, __k: *const *mut rt::c_void) -> __tree_const_iterator_void_ptr_6bc2 {
        __tree_const_iterator_void_ptr_6bc2::__Cr_new_T_f762f(__tree_void_ptr_60f7::__lower_bound_unique_void_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_Node_ptr_085b {
    #[inline]
    pub unsafe fn find_Node_ptr_ref(this: *mut Self, __k: *const *mut Node) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_const_iterator_Node_ptr_cf3d::__Cr_new_T_f762f(__tree_Node_ptr_f7d2::find_Node_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_0747 {
    #[inline]
    pub unsafe fn find_InlinedAllocation_ptr_ref(
        this: *const Self,
        __k: *const *mut InlinedAllocation,
    ) -> __tree_const_iterator_03b5 {
        __tree_f9ff::find_InlinedAllocation_ptr(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn contains_InlinedAllocation_ptr_ref(this: *const Self, __k: *const *mut InlinedAllocation) -> bool {
        __Cr_op_ne_T_T_76893::<
            *mut InlinedAllocation,
            __Cr___tree_node_c55ed<*mut InlinedAllocation, *mut InlinedAllocation>,
        >(Self::find_InlinedAllocation_ptr_ref(this, __k), Self::__Cr_end_const_c1a97(this))
    }
}

/// specialized algorithms:
#[inline]
pub unsafe fn swap_Segment_92de(__x: *mut __Cr_set_Segment_6c00f, __y: *mut __Cr_set_Segment_6c00f) {
    __Cr_set_Segment_6c00f::swap(__x, __y);
}

impl multiset_LiveRange_ptr_9b38 {
    #[inline]
    pub unsafe fn ctor_UnhandledLiveRangeOrdering_ref(
        this: *mut Self,
        __comp: LinearScanAllocator_UnhandledLiveRangeOrdering,
        __a: ZoneAllocator<*mut LiveRange>,
    ) {
        __tree_LiveRange_ptr_48db::ctor_T_T(&raw mut (*this).__tree_, __comp, __a);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d38c6(this: *mut Self) {
        __tree_LiveRange_ptr_48db::__Cr_dtor_e0539(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_LiveRange_ptr_e887 {
        __tree_const_iterator_LiveRange_ptr_e887::__Cr_new_T_f762f(__tree_LiveRange_ptr_48db::begin::<
            __Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>,
        >(&raw mut (*this).__tree_))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_LiveRange_ptr_48db::size(&raw const (*this).__tree_) == 0 }

    #[inline]
    pub unsafe fn insert_LiveRange_ptr_ref(
        this: *mut Self,
        __v: *const *mut LiveRange,
    ) -> __tree_const_iterator_LiveRange_ptr_e887 {
        __tree_const_iterator_LiveRange_ptr_e887::__Cr_new_T_f762f(
            __tree_LiveRange_ptr_48db::__emplace_multi_LiveRange_ptr_ref(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn erase___tree_const_iterator_LiveRange_ptr_e887(
        this: *mut Self,
        __p: __tree_const_iterator_LiveRange_ptr_e887,
    ) -> __tree_const_iterator_LiveRange_ptr_e887 {
        __tree_const_iterator_LiveRange_ptr_e887::__Cr_new_T_f762f(__tree_LiveRange_ptr_48db::erase(
            &raw mut (*this).__tree_,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut LiveRange) -> usize {
        __tree_LiveRange_ptr_48db::__erase_multi_LiveRange_ptr(&raw mut (*this).__tree_, __k)
    }
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h

use crate::lib::__functional::operations::{__Cr_less_755af, __Cr_less_8c751, less_string_view};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::default_three_way_comparator::{
    __Cr___default_three_way_comparator_51a15, __Cr___default_three_way_comparator_958c5,
    __default_three_way_comparator_const_string_const_string, __default_three_way_comparator_string_view_const_string,
    __default_three_way_comparator_string_view_string_view,
};
use crate::lib::__utility::pair::{pair, pair_const_string_i32};
use crate::lib::__vector::vector::vector_u16;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::region_allocator::{
    RegionAllocator_AddressEndOrder, RegionAllocator_Region, RegionAllocator_SizeAddressOrder,
};
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::TorqueMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourceId;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter_LengthThenLex;
#[cfg(feature = "v8")]
use crate::lib::tuple::{tuple_SlotKind_i32_const_void_ptr, tuple_ValueNode_ptr_i32};
#[cfg(feature = "v8")]
use crate::src::base::vector::base_Vector_d161b;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{InstructionOperand, ParallelMove};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::DelayedInsertionMapCompare;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::StoreOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{StoreInfoCompare, StoreLoadInfo};
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::MemoryChunk;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{SourceTextModule, SourceTextModule_AsyncEvaluationOrdinalCompare};
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::internal_Tagged_c3d49;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_parser::ParserImpl_CaptureNameLess;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::NativeModuleCache_Key;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result<_Comparator, _LHS> {
    pub __comp_: *const _Comparator,
    pub __lhs_: *const _LHS,
    pub __rhs_: *const _LHS,
}

#[cfg(feature = "unittests")]
pub type __lazy_compare_result_LengthThenLex_string_string =
    __lazy_compare_result<Prefilter_LengthThenLex, basic_string<i8>>;

pub type __lazy_compare_result_d5bd = __lazy_compare_result<__Cr_less_755af<*const u8>, *const u8>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_16d7 = __lazy_compare_result<__Cr_less_755af<*const MemoryChunk>, *const MemoryChunk>;

pub type __lazy_compare_result_7659 =
    __lazy_compare_result<__Cr_less_755af<*mut *const rt::c_void>, *mut *const rt::c_void>;

pub type __lazy_compare_result_9e62 = __lazy_compare_result<__Cr_less_755af<*const rt::c_void>, *const rt::c_void>;

#[cfg(feature = "unittests")]
pub type __lazy_compare_result_ea45 =
    __lazy_compare_result<__Cr_less_755af<*mut HeapObjectHeader>, *mut HeapObjectHeader>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_less_Builtin_Builtin_Builtin = __lazy_compare_result<__Cr_less_755af<i32>, Builtin>;

#[cfg(feature = "unittests")]
pub type __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47 =
    __lazy_compare_result<__Cr_less_755af<*mut Node>, *mut Node>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_less_OpIndex_OpIndex_OpIndex = __lazy_compare_result<__Cr_less_755af<OpIndex>, OpIndex>;

#[cfg(feature = "unittests")]
pub type __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_aecce = __lazy_compare_result<
    __Cr_less_755af<*mut crate::src::regexp::regexp_nodes::Node>,
    *mut crate::src::regexp::regexp_nodes::Node,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_compare_result_less_SourceId_SourceId_SourceId =
    __lazy_compare_result<__Cr_less_755af<SourceId>, SourceId>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_less_Key_Key_Key =
    __lazy_compare_result<__Cr_less_755af<NativeModuleCache_Key>, NativeModuleCache_Key>;

pub type __lazy_compare_result_less_void_ptr_void_ptr_void_ptr =
    __lazy_compare_result<__Cr_less_755af<*mut rt::c_void>, *mut rt::c_void>;

pub type __lazy_compare_result_less_fn_fn =
    __lazy_compare_result<__Cr_less_8c751, Option<unsafe fn(*mut *const i8) -> bool>>;

#[cfg(feature = "v8")]
pub type __Cr___lazy_compare_result_less_Segment_Segment_4fca0 =
    __lazy_compare_result<__Cr_less_8c751, SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___lazy_compare_result_less_Segment_Segment_01c91 =
    __lazy_compare_result<__Cr_less_8c751, SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___lazy_compare_result_less_Segment_Segment_b0258 =
    __lazy_compare_result<__Cr_less_8c751, SegmentedTable_Segment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___lazy_compare_result_less_Segment_Segment_e7dbf =
    __lazy_compare_result<__Cr_less_8c751, SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_less_e85a = __lazy_compare_result<__Cr_less_8c751, internal_Tagged_c3d49<AccessorPair>>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_515e =
    __lazy_compare_result<SourceTextModule_AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_8fee =
    __lazy_compare_result<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_StoreInfoCompare_604e = __lazy_compare_result<StoreInfoCompare, StoreLoadInfo<StoreOp>>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_CaptureNameLess_b747 =
    __lazy_compare_result<ParserImpl_CaptureNameLess<u8, 0>, *mut Capture>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_CaptureNameLess_2381 =
    __lazy_compare_result<ParserImpl_CaptureNameLess<u8, 1>, *mut Capture>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_CaptureNameLess_f774 =
    __lazy_compare_result<ParserImpl_CaptureNameLess<u16, 0>, *mut Capture>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_CaptureNameLess_b279 =
    __lazy_compare_result<ParserImpl_CaptureNameLess<u16, 1>, *mut Capture>;

#[cfg(feature = "v8")]
pub type __lazy_compare_result_0b56 = __lazy_compare_result<CharacterClassStringLess, base_Vector_d161b<u32>>;

impl<_Comparator: Copy, _LHS: Copy> __lazy_compare_result<_Comparator, _LHS> {
    #[inline]
    pub unsafe fn new(__comp: *const _Comparator, __lhs: *const _LHS, __rhs: *const _LHS) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl<T: Copy> __lazy_compare_result<__Cr_less_755af<*const T>, *const T> {
    #[inline]
    pub unsafe fn __Cr___less_const_d9773(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_a3153(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_b700b(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_a3153(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl<T: Copy> __lazy_compare_result<__Cr_less_755af<*mut T>, *mut T> {
    #[inline]
    pub unsafe fn __Cr___less_const_0d09f(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_2b0dd(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_05def(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_2b0dd(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl<T: Copy> __lazy_compare_result<__Cr_less_8c751, *mut T> {
    #[inline]
    pub unsafe fn __Cr___less_const_24e5d(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_374_2a29d::<T>(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_653ad(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_374_2a29d::<T>(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl<T: Copy> __lazy_compare_result<__Cr_less_8c751, *const T> {
    #[inline]
    pub unsafe fn __Cr___less_const_ed29d(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_374_db59b::<T>(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___less_const_00dd7(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).__Cr_call_T_T_const_374_db59b::<T>(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_aca41(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_374_db59b::<T>(*(*this).__rhs_, *(*this).__lhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_45f4f(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).__Cr_call_T_T_const_374_db59b::<T>(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, u32> {
    #[inline]
    pub unsafe fn __Cr___less_const_d157f(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_374_6fe43(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_0d593(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_374_6fe43(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, u8> {
    #[inline]
    pub unsafe fn __Cr___less_const_b6587(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_374_8349f(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_9eaf5(this: *const Self) -> bool {
        let result = (*(*this).__comp_).__Cr_call_T_T_const_374_8349f(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> __lazy_compare_result<__Cr_less_8c751, SegmentedTable_Segment<T, N>> {
    #[inline]
    pub unsafe fn __Cr___less_const_aea91(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Segment_ref::<T, N>(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_f7753(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Segment_ref::<T, N>(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<RegionAllocator_AddressEndOrder, *mut RegionAllocator_Region> {
    #[inline]
    pub unsafe fn __Cr___less_const_23250(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_07df1(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<RegionAllocator_SizeAddressOrder, *mut RegionAllocator_Region> {
    #[inline]
    pub unsafe fn __Cr___less_const_80599(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_d1566(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> __lazy_compare_result<ParserImpl_CaptureNameLess<T, N>, *mut Capture> {
    #[inline]
    pub unsafe fn __Cr___less_const_5ee57(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_433c1(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

/// This class provides three way comparison between _LHS and _RHS as efficiently as possible. This can be specialized if
/// a comparator only compares part of the object, potentially allowing an efficient three way comparison between the
/// subobjects. The specialization should use the __lazy_synth_three_way_comparator for the subobjects to achieve this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_e8545<_Comparator, _LHS> {
    pub __comp_: *const _Comparator,
    pub _of: std::marker::PhantomData<_LHS>,
}

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_LengthThenLex_string_string =
    __Cr___lazy_synth_three_way_comparator_e8545<Prefilter_LengthThenLex, basic_string<i8>>;

pub type __lazy_synth_three_way_comparator_afde =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<*const u8>, *const u8>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_9d4a =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<*const MemoryChunk>, *const MemoryChunk>;

pub type __lazy_synth_three_way_comparator_875e =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<*mut *const rt::c_void>, *mut *const rt::c_void>;

pub type __lazy_synth_three_way_comparator_ce5a =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<*const rt::c_void>, *const rt::c_void>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_746d =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<*mut HeapObjectHeader>, *mut HeapObjectHeader>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_less_Builtin_Builtin_Builtin =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<i32>, Builtin>;

#[cfg(feature = "unittests")]
pub type __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_4f11d =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<*mut Node>, *mut Node>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<OpIndex>, OpIndex>;

#[cfg(feature = "unittests")]
pub type __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_c175f =
    __Cr___lazy_synth_three_way_comparator_e8545<
        __Cr_less_755af<*mut crate::src::regexp::regexp_nodes::Node>,
        *mut crate::src::regexp::regexp_nodes::Node,
    >;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_less_SourceId_SourceId_SourceId =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<SourceId>, SourceId>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_less_Key_Key_Key =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<NativeModuleCache_Key>, NativeModuleCache_Key>;

pub type __lazy_synth_three_way_comparator_less_void_ptr_void_ptr_void_ptr =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_755af<*mut rt::c_void>, *mut rt::c_void>;

pub type __lazy_synth_three_way_comparator_less_fn_fn =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, Option<unsafe fn(*mut *const i8) -> bool>>;

#[cfg(feature = "v8")]
pub type __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_c497f =
    __Cr___lazy_synth_three_way_comparator_e8545<
        __Cr_less_8c751,
        SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
    >;

#[cfg(feature = "v8")]
pub type __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_b1e3e =
    __Cr___lazy_synth_three_way_comparator_e8545<
        __Cr_less_8c751,
        SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
    >;

#[cfg(feature = "v8")]
pub type __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_cac42 =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, SegmentedTable_Segment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_66ae2 =
    __Cr___lazy_synth_three_way_comparator_e8545<
        __Cr_less_8c751,
        SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
    >;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_less_3206 =
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, internal_Tagged_c3d49<AccessorPair>>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_5f01 = __Cr___lazy_synth_three_way_comparator_e8545<
    SourceTextModule_AsyncEvaluationOrdinalCompare,
    Handle<SourceTextModule>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_cf86 = __Cr___lazy_synth_three_way_comparator_e8545<
    DelayedInsertionMapCompare,
    pair<*mut ParallelMove, InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_StoreInfoCompare_dfb1 =
    __Cr___lazy_synth_three_way_comparator_e8545<StoreInfoCompare, StoreLoadInfo<StoreOp>>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_CaptureNameLess_21b2 =
    __Cr___lazy_synth_three_way_comparator_e8545<ParserImpl_CaptureNameLess<u8, 0>, *mut Capture>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_CaptureNameLess_3c6d =
    __Cr___lazy_synth_three_way_comparator_e8545<ParserImpl_CaptureNameLess<u8, 1>, *mut Capture>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_CaptureNameLess_23a6 =
    __Cr___lazy_synth_three_way_comparator_e8545<ParserImpl_CaptureNameLess<u16, 0>, *mut Capture>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_CaptureNameLess_a668 =
    __Cr___lazy_synth_three_way_comparator_e8545<ParserImpl_CaptureNameLess<u16, 1>, *mut Capture>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_e8ae =
    __Cr___lazy_synth_three_way_comparator_e8545<CharacterClassStringLess, base_Vector_d161b<u32>>;

impl<_Comparator: Copy, _LHS: Copy> __Cr___lazy_synth_three_way_comparator_e8545<_Comparator, _LHS> {
    #[inline]
    pub unsafe fn new(__comp: *const _Comparator) -> Self { Self { __comp_: __comp, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const _LHS,
    ) -> __lazy_compare_result<_Comparator, _LHS> {
        __lazy_compare_result::<_Comparator, _LHS>::new((*this).__comp_, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __eager_compare_result {
    pub __res_: i32,
}

impl __eager_compare_result {
    #[inline]
    pub unsafe fn __Cr_new_i32_ea652(__res: i32) -> Self { Self { __res_: __res } }

    #[inline]
    pub unsafe fn __Cr_new_i32_0cfb6(__res: i32) -> Self { Self { __res_: __res } }

    #[inline]
    pub unsafe fn __Cr___less_const_c2864(self) -> bool { self.__res_ < 0 }

    #[inline]
    pub unsafe fn __Cr___less_const_b941e(self) -> bool { self.__res_ < 0 }

    #[inline]
    pub unsafe fn __Cr___greater_const_e12fc(self) -> bool { self.__res_ > 0 }

    #[inline]
    pub unsafe fn __Cr___greater_const_16437(self) -> bool { self.__res_ > 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_5b513<_Comparator, _LHS, _RHS> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Comparator, _LHS, _RHS)>,
}

pub type __lazy_synth_three_way_comparator_less_u16_u16_u16 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_755af<u16>, u16, u16>;

pub type __lazy_synth_three_way_comparator_less_i32_i32_i32 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_755af<i32>, i32, i32>;

pub type __lazy_synth_three_way_comparator_c1d4 = __Cr___lazy_synth_three_way_comparator_5b513<
    __Cr_less_755af<pair_const_string_i32>,
    pair_const_string_i32,
    pair_const_string_i32,
>;

pub type __lazy_synth_three_way_comparator_less_string_string_string =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_755af<basic_string<i8>>, basic_string<i8>, basic_string<i8>>;

pub type __lazy_synth_three_way_comparator_less_string_view_d620 = __Cr___lazy_synth_three_way_comparator_5b513<
    less_string_view,
    basic_string_view<i8, char_traits_i8>,
    basic_string_view<i8, char_traits_i8>,
>;

pub type __lazy_synth_three_way_comparator_less_u32_u32_u32 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_755af<u32>, u32, u32>;

pub type __lazy_synth_three_way_comparator_less_usize_usize_usize =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_755af<usize>, usize, usize>;

pub type __lazy_synth_three_way_comparator_less_u16_u16 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, u16, u16>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_84591 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 10], basic_string<i8>>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_e2b33 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 17], basic_string<i8>>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0cc35 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 19], basic_string<i8>>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_3a472 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 23], basic_string<i8>>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_e247c =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 3], basic_string<i8>>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 4], basic_string<i8>>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 5], basic_string<i8>>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_b1d17 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 6], basic_string<i8>>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 7], basic_string<i8>>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_d6911 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 8], basic_string<i8>>;

pub type __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; 9], basic_string<i8>>;

pub type __lazy_synth_three_way_comparator_less_const_i8_ptr_string =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, *const i8, basic_string<i8>>;

pub type __lazy_synth_three_way_comparator_less_const_string_const_string =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, basic_string<i8>, basic_string<i8>>;

pub type __lazy_synth_three_way_comparator_less_f64_f64 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, f64, f64>;

pub type __lazy_synth_three_way_comparator_less_f32_f32 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, f32, f32>;

pub type __lazy_synth_three_way_comparator_less_i32_i32 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, i32, i32>;

pub type __lazy_synth_three_way_comparator_less_i64_i64 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, i64, i64>;

pub type __lazy_synth_three_way_comparator_less_isize_isize =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, isize, isize>;

pub type __lazy_synth_three_way_comparator_less_i16_i16 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, i16, i16>;

pub type __lazy_synth_three_way_comparator_less_i8_i8 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, i8, i8>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_less_72ce =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, pair<i32, String16>, pair<i32, String16>>;

pub type __lazy_synth_three_way_comparator_less_3ab3 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, pair<isize, isize>, pair<isize, isize>>;

pub type __lazy_synth_three_way_comparator_less_bf62 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, pair_const_string_i32, pair_const_string_i32>;

pub type __lazy_synth_three_way_comparator_less_e3ed =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, pair<usize, usize>, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_less_ef18 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, pair<*mut Node, usize>, pair<*mut Node, usize>>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_less_251b = __Cr___lazy_synth_three_way_comparator_5b513<
    __Cr_less_8c751,
    pair<*mut TorqueMacro, SourceId>,
    pair<*mut TorqueMacro, SourceId>,
>;

#[cfg(feature = "shell")]
pub type __lazy_synth_three_way_comparator_less_9a70 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, shared_ptr<Worker>, shared_ptr<Worker>>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_less_40fe =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, shared_ptr<NativeModule>, shared_ptr<NativeModule>>;

pub type __lazy_synth_three_way_comparator_less_string_view_const_string = __Cr___lazy_synth_three_way_comparator_5b513<
    __Cr_less_8c751,
    basic_string_view<i8, char_traits_i8>,
    basic_string<i8>,
>;

pub type __lazy_synth_three_way_comparator_less_string_view_string_view = __Cr___lazy_synth_three_way_comparator_5b513<
    __Cr_less_8c751,
    basic_string_view<i8, char_traits_i8>,
    basic_string_view<i8, char_traits_i8>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_less_7024 = __Cr___lazy_synth_three_way_comparator_5b513<
    __Cr_less_8c751,
    tuple_SlotKind_i32_const_void_ptr,
    tuple_SlotKind_i32_const_void_ptr,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_less_f28c =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>;

pub type __lazy_synth_three_way_comparator_less_vector_u16_vector_u16 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, vector_u16, vector_u16>;

pub type __lazy_synth_three_way_comparator_less_u8_u8 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, u8, u8>;

pub type __lazy_synth_three_way_comparator_less_u32_u32 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, u32, u32>;

pub type __lazy_synth_three_way_comparator_less_u64_u64 =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, u64, u64>;

pub type __lazy_synth_three_way_comparator_less_usize_usize =
    __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, usize, usize>;

impl<_Comparator: Copy, _LHS: Copy, _RHS: Copy> __Cr___lazy_synth_three_way_comparator_5b513<_Comparator, _LHS, _RHS> {
    /// This lifetimebound annotation is technically incorrect, but other specializations actually capture the lifetime of
    /// the comparator.
    #[inline]
    pub unsafe fn new(p1: _Comparator) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }
}

impl<_Comparator: Copy> __Cr___lazy_synth_three_way_comparator_5b513<_Comparator, u16, u16> {
    /// Same comment as above.
    #[inline]
    pub unsafe fn call_u16_ref(__lhs: u16, __rhs: u16) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<u16>::call_u16(
            __lhs, __rhs,
        ))
    }
}

impl<_Comparator: Copy> __Cr___lazy_synth_three_way_comparator_5b513<_Comparator, i32, i32> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_i32_ref(__lhs: i32, __rhs: i32) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<i32>::call_i32(
            __lhs, __rhs,
        ))
    }
}

impl<_Comparator: Copy>
    __Cr___lazy_synth_three_way_comparator_5b513<_Comparator, pair_const_string_i32, pair_const_string_i32>
{
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_call_T_T_2dbbf(
        __lhs: *const pair_const_string_i32,
        __rhs: *const pair_const_string_i32,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_958c5::<
            pair_const_string_i32,
            pair_const_string_i32,
        >::__Cr_call_T_T_8290f(__lhs, __rhs))
    }
}

impl<_Comparator: Copy> __Cr___lazy_synth_three_way_comparator_5b513<_Comparator, basic_string<i8>, basic_string<i8>> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_2c73d(
        __lhs: *const basic_string<i8>,
        __rhs: *const basic_string<i8>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(
            __default_three_way_comparator_const_string_const_string::__Cr_call_string_ref_string_ref_ee37c(
                __lhs, __rhs,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_6ab6d(
        __lhs: *const basic_string<i8>,
        __rhs: *const basic_string<i8>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __default_three_way_comparator_const_string_const_string::__Cr_call_string_ref_string_ref_47ff1(
                __lhs, __rhs,
            ),
        )
    }
}

impl<_Comparator: Copy>
    __Cr___lazy_synth_three_way_comparator_5b513<
        _Comparator,
        basic_string_view<i8, char_traits_i8>,
        basic_string_view<i8, char_traits_i8>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_string_view_ref_string_view_ref(
        __lhs: basic_string_view<i8, char_traits_i8>,
        __rhs: basic_string_view<i8, char_traits_i8>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __default_three_way_comparator_string_view_string_view::call_string_view_ref_string_view_ref(__lhs, __rhs),
        )
    }
}

impl<_Comparator: Copy> __Cr___lazy_synth_three_way_comparator_5b513<_Comparator, u32, u32> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_u32_ref(__lhs: u32, __rhs: u32) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<u32>::call_u32(
            __lhs, __rhs,
        ))
    }
}

impl<_Comparator: Copy> __Cr___lazy_synth_three_way_comparator_5b513<_Comparator, usize, usize> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_usize_ref(__lhs: usize, __rhs: usize) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<usize>::call_usize(
            __lhs, __rhs,
        ))
    }
}

impl<const N: usize> __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; N], basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_bcfbb(
        __lhs: *const [i8; N],
        __rhs: *const basic_string<i8>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(__Cr___default_three_way_comparator_958c5::<[i8; N], basic_string<i8>>::__Cr_call_i8_array_ref_string_ref_52afd(__lhs, __rhs))
    }

    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_e79f9(
        __lhs: *const [i8; N],
        __rhs: *const basic_string<i8>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_958c5::<[i8; N], basic_string<i8>>::__Cr_call_i8_array_ref_string_ref_53377(__lhs, __rhs))
    }
}

impl<T: Copy> __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, shared_ptr<T>, shared_ptr<T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_T_T_0154b(__lhs: shared_ptr<T>, __rhs: shared_ptr<T>) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_958c5::<
            shared_ptr<T>,
            shared_ptr<T>,
        >::__Cr_call_T_T_1e5b7(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_string_view_const_string {
    #[inline]
    pub unsafe fn call_string_view_ref_string_ref(
        __lhs: basic_string_view<i8, char_traits_i8>,
        __rhs: *const basic_string<i8>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __default_three_way_comparator_string_view_const_string::call_string_view_ref_string_ref(__lhs, __rhs),
        )
    }
}

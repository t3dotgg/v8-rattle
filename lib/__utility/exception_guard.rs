//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::uninitialized_algorithms::{
    __uninitialized_copy_Lambda, __uninitialized_default_construct_Lambda, __uninitialized_fill_n_Lambda,
    __uninitialized_move_Lambda, __uninitialized_value_construct_n_Lambda,
};
use crate::lib::__memory::unique_ptr::unique_ptr_i32;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector___destroy_vector};
use crate::lib::string::{
    basic_string___init_with_sentinel_Lambda, basic_string___init_with_size_Lambda,
    string___init_with_size_b135_Lambda, string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda,
    string___init_with_size_i8_ptr_i8_ptr_Lambda, string___short, wstring___init_with_size_i8_ptr_i8_ptr_Lambda,
};
use crate::src::base::address_region::AddressRegion;
#[cfg(feature = "testing")]
use crate::test_::inspector::task_runner::TaskRunner;
#[cfg(feature = "unittests")]
use crate::src::maglev::maglev_kna_map::{
    KnaMap_i32_MockNodeInfo_4_LeafNode, KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    KnaMap_u32_MockAvailableExpression_4_LeafNode, KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial_i32};
#[cfg(feature = "v8")]
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
#[cfg(feature = "v8")]
use crate::src::base::vector::base_Vector_d161b;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::{Edge, Node};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, V_4d42, V_Number, V_Union_HeapNumber_Undefined};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{FrameStateOp, Operation, Simd128ShuffleOp, SwitchOp_Case};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer_7c92;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_Entry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    WasmShuffleAnalyzer_DeinterleaveLoadCandidate, WasmShuffleAnalyzer_DotCandidate,
    WasmShuffleAnalyzer_NarrowShuffleCandidate, WasmShuffleAnalyzer_ShuffleWindow,
};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInlinerImpl_Value;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::{TranslatedFrame, TranslatedValue};
#[cfg(feature = "v8")]
use crate::src::execution::frames::FrameSummary;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::GCRootsProvider;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::LocalHeap;
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::ParallelItem;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonProperty;
#[cfg(feature = "v8")]
use crate::src::json::json_stringifier::ContinuationRecord;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilder_Move;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{ControlNode, InlinedAllocation, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_map::{
    KnaMap_0f6e_LeafNode, KnaMap_0f6e_TreeNodeBase, KnaMap_58f6_LeafNode, KnaMap_58f6_TreeNodeBase,
    KnaMap_PropertyKey_959f_LeafNode, KnaMap_PropertyKey_959f_TreeNodeBase, KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase, KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase, KnaMap_i32_i32_4_LeafNode, KnaMap_i32_i32_4_TreeNodeBase,
    KnaMap_i32_i32_LeafNode, KnaMap_i32_i32_TreeNodeBase, KnaMap_u32_AvailableExpression_LeafNode,
    KnaMap_u32_AvailableExpression_TreeNodeBase,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range_analysis::NodeRanges_BlockState;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::Tagged_HeapObject;
#[cfg(feature = "v8")]
use crate::src::parsing::func_name_inferrer::FuncNameInferrer_Name;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser_ExportClauseData;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{CharacterRange, Interval, Tree};
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_regexp::CompiledReplacement_ReplacementPart;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlots_Slot;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
#[cfg(feature = "v8")]
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
#[cfg(feature = "v8")]
use crate::src::wasm::decoder::{Decoder_FullValidationTag, Decoder_NoValidationTag};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::WasmDecoder_DecodeLocals_DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::Value;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::WasmEngine_LogOutstandingCodesForIsolate_ScriptData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::CallTarget;

// __exception_guard is a helper class for writing code with the strong exception guarantee.
//
// When writing code that can throw an exception, one can store rollback instructions in an
// exception guard so that if an exception is thrown at any point during the lifetime of the
// exception guard, it will be rolled back automatically. When the exception guard is done, one
// must mark it as being complete so it isn't rolled back when the exception guard is destroyed.
//
// Exception guards are not default constructible, they can't be copied or assigned to, but
// they can be moved around for convenience.
//
// __exception_guard is a no-op in -fno-exceptions mode to produce better code-gen. This means
// that we don't provide the strong exception guarantees. However, Clang doesn't generate cleanup
// code with exceptions disabled, so even if we wanted to provide the strong exception guarantees
// we couldn't. This is also only relevant for constructs with a stack of
// -fexceptions > -fno-exceptions > -fexceptions code, since the exception can't be caught where
// exceptions are disabled. While -fexceptions > -fno-exceptions is quite common
// (e.g. libc++.dylib > -fno-exceptions), having another layer with exceptions enabled seems a lot
// less common, especially one that tries to catch an exception through -fno-exceptions code.
//
// __exception_guard can help greatly simplify code that would normally be cluttered by
// `#if _LIBCPP_HAS_EXCEPTIONS`. For example:
//
//    template <class Iterator, class Size, class OutputIterator>
//    Iterator uninitialized_copy_n(Iterator iter, Size n, OutputIterator out) {
//        typedef typename iterator_traits<Iterator>::value_type value_type;
//        __exception_guard guard([start=out, &out] {
//            std::destroy(start, out);
//        });
//
//        for (; n > 0; ++iter, ++out, --n) {
//            ::new ((void*)std::addressof(*out)) value_type(*iter);
//        }
//        guard.__complete();
//        return out;
//    }
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions<_Rollback> {
    pub __rollback_: _Rollback,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions<basic_string___init_with_sentinel_Lambda<istreambuf_iterator_i8>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<basic_string___init_with_sentinel_Lambda<istreambuf_iterator_i8>>,
    ) {
        __exception_guard_exceptions::<basic_string___init_with_sentinel_Lambda<istreambuf_iterator_i8>>::__Cr_dtor_34d78(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<wstring___init_with_size_i8_ptr_i8_ptr_Lambda> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<wstring___init_with_size_i8_ptr_i8_ptr_Lambda>) {
        __exception_guard_exceptions::<wstring___init_with_size_i8_ptr_i8_ptr_Lambda>::__Cr_dtor_bd187(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<string___init_with_size_i8_ptr_i8_ptr_Lambda> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<string___init_with_size_i8_ptr_i8_ptr_Lambda>) {
        __exception_guard_exceptions::<string___init_with_size_i8_ptr_i8_ptr_Lambda>::__Cr_dtor_08f2d(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda>,
    ) {
        __exception_guard_exceptions::<string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda>::__Cr_dtor_08f2d(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<string___init_with_size_b135_Lambda> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<string___init_with_size_b135_Lambda>) {
        __exception_guard_exceptions::<string___init_with_size_b135_Lambda>::__Cr_dtor_08f2d(this)
    }
}

impl<_Rollback: Copy> __exception_guard_exceptions<_Rollback> {
    #[inline]
    pub unsafe fn new(__rollback: _Rollback) -> Self { Self { __rollback_: __rollback, __completed_: false } }

    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions<basic_string___init_with_sentinel_Lambda<istreambuf_iterator_i8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_34d78(this: *mut Self) {
        if !(*this).__completed_ {
            basic_string___init_with_sentinel_Lambda::<istreambuf_iterator_i8>::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions<wstring___init_with_size_i8_ptr_i8_ptr_Lambda> {
    #[inline]
    pub unsafe fn __Cr_dtor_bd187(this: *mut Self) {
        if !(*this).__completed_ {
            wstring___init_with_size_i8_ptr_i8_ptr_Lambda::__Cr_call_const_9ca52(&raw const (*this).__rollback_);
        }
    }
}

impl<T: Copy>
    __exception_guard_exceptions<basic_string___init_with_size_Lambda<i8, char_traits_i8, T, string___short>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_08f2d(this: *mut Self) {
        if !(*this).__completed_ {
            basic_string___init_with_size_Lambda::<i8, char_traits_i8, T, string___short>::__Cr_call_const_48f23(
                &raw const (*this).__rollback_,
            );
        }
    }
}

impl<T: Copy>
    __exception_guard_exceptions<vector___destroy_vector<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_85e6b(this: *mut Self) {
        if !(*this).__completed_ {
            vector___destroy_vector::<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>::__Cr_call_72f33(
                &raw mut (*this).__rollback_,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions<_Rollback> {
    pub __completed_: bool,
    pub _of: std::marker::PhantomData<_Rollback>,
}

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_dcd5a =
    __exception_guard_noexceptions<__uninitialized_fill_n_Lambda<ContextScopeInfo, i32>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_c89e7 =
    __exception_guard_noexceptions<__uninitialized_fill_n_Lambda<*mut ValueNode, i32>>;

pub type __Cr___exception_guard_noexceptions_Lambda_4e4d8 =
    __exception_guard_noexceptions<__uninitialized_fill_n_Lambda<usize, usize>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_49605 =
    __exception_guard_noexceptions<__uninitialized_fill_n_Lambda<NodeRanges_BlockState, usize>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_47306 = __exception_guard_noexceptions<
    __uninitialized_default_construct_Lambda<WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_NoValidationTag>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_ba5be =
    __exception_guard_noexceptions<__uninitialized_default_construct_Lambda<base_Vector_d161b<u8>>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_5909f =
    __exception_guard_noexceptions<__uninitialized_default_construct_Lambda<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_4704c = __exception_guard_noexceptions<
    __uninitialized_default_construct_Lambda<WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_FullValidationTag>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_27f0f = __exception_guard_noexceptions<
    __uninitialized_value_construct_n_Lambda<ValueNumberingReducer_Entry<TypeInferenceReducer_7c92>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_6f709 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
        *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_8025b =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut ValueNode, *const *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_101cd = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<ConstantExpressionInterface_Value, *mut ConstantExpressionInterface_Value>,
>;

pub type __Cr___exception_guard_noexceptions_Lambda_b3a8e =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<u8, *mut u8>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_54f7b = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
        *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    >,
>;

pub type __Cr___exception_guard_noexceptions_Lambda_08f16 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<u32, *mut u32>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_b26ba = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
        *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_85eb9 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_u32_AvailableExpression_LeafNode,
        *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_efd3f = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<WasmShuffleAnalyzer_ShuffleWindow, *mut WasmShuffleAnalyzer_ShuffleWindow>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_44b9f = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<*mut KnaMap_58f6_TreeNodeBase, *mut *mut KnaMap_58f6_TreeNodeBase>,
>;

pub type __Cr___exception_guard_noexceptions_Lambda_3668b =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<i32, *mut i32>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_7b330 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
        *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_7f7d5 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
        *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_e9fa6 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<*mut KnaMap_58f6_LeafNode, *mut *mut KnaMap_58f6_LeafNode>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_2a86f = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<*mut KnaMap_0f6e_LeafNode, *mut *mut KnaMap_0f6e_LeafNode>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_8b76c =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<OpIndex, *mut OpIndex>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_26b3d =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<RegisterRepresentation, *mut RegisterRepresentation>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_5803d =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<Float32, *const Float32>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_448b7 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<*mut KnaMap_PropertyKey_959f_LeafNode, *mut *mut KnaMap_PropertyKey_959f_LeafNode>,
>;

pub type __Cr___exception_guard_noexceptions_Lambda_54b9c =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<f32, *mut f32>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_df3b5 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*const Simd128ShuffleOp, *mut *const Simd128ShuffleOp>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_81409 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut Instruction, *mut *mut Instruction>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_3a16c =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*const Block, *mut *const Block>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_15521 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut Label, *mut *mut Label>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_269ce = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
        *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_b1b67 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut InlinedAllocation, *mut *mut InlinedAllocation>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_4a6f9 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<LiftoffVarState, *mut LiftoffVarState>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_4f5a3 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<Interval, *mut Interval>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_fca3d =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*const Operation, *mut *const Operation>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_1508f =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut BasicBlock, *const *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_020ed =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<LiftoffStackSlots_Slot, *mut LiftoffStackSlots_Slot>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_b37fb =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut ControlNode, *mut *mut ControlNode>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_cd2e4 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
        *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_53c37 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
        *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_df606 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<MapRef, *mut MapRef>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_74f58 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<FuncNameInferrer_Name, *mut FuncNameInferrer_Name>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_de67c = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<*mut KnaMap_i32_MockNodeInfo_4_LeafNode, *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_0f590 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<LiftoffRegister, *mut LiftoffRegister>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_dad5b =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<NonTrivial_i32, *const NonTrivial_i32>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_c2295 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<*mut KnaMap_i32_i32_4_LeafNode, *mut *mut KnaMap_i32_i32_4_LeafNode>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_83668 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut LocalHeap, *mut *mut LocalHeap>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_25334 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut BasicBlock, *mut *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_4684a = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
        *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_3e812 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<TranslatedValue, *mut TranslatedValue>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_3c775 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut InstructionScheduler_ScheduleGraphNode,
        *mut *mut InstructionScheduler_ScheduleGraphNode,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_5626e =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<ValueType, *mut ValueType>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_ee818 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<tuple_ValueNode_ptr_i32, *mut tuple_ValueNode_ptr_i32>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_93a28 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<*mut KnaMap_i32_i32_LeafNode, *mut *mut KnaMap_i32_i32_LeafNode>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_867d9 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<WasmShuffleAnalyzer_DotCandidate, *mut WasmShuffleAnalyzer_DotCandidate>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_647ea =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<InstructionOperand, *mut InstructionOperand>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_8628c =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut GCRootsProvider, *mut *mut GCRootsProvider>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_e79fa =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<MachineType, *mut MachineType>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_58c26 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<SwitchOp_Case, *mut SwitchOp_Case>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_96e4d = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        WasmShuffleAnalyzer_NarrowShuffleCandidate,
        *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_17d14 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<ContinuationRecord, *mut ContinuationRecord>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_90be8 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<ImplicitLifetimeNonTrivialConstructor, *mut ImplicitLifetimeNonTrivialConstructor>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_d6e15 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<V_Number, *mut V_Number>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_d7a0e =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<V_4d42, *mut V_4d42>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_c3e70 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut Block, *mut *mut Block>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_0f3b8 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*const BasicBlock, *mut *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_027c1 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<Type, *mut Type>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_15e14 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<MapRef, *const MapRef>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_73ce5 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<CallTarget, *mut CallTarget>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_01af0 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut Node, *mut *mut Node>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_741fb =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<TranslatedFrame, *mut TranslatedFrame>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_799aa =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<Float32, *mut Float32>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_6d048 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<FrameSummary, *mut FrameSummary>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_d62b4 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<JsonProperty, *mut JsonProperty>>;

pub type __Cr___exception_guard_noexceptions_Lambda_91618 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<bool, *mut bool>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_37528 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut ValueNode, *mut *mut ValueNode>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_eeae3 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<RegisterRepresentation, *const RegisterRepresentation>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_86118 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut ParallelItem, *mut *mut ParallelItem>>;

pub type __Cr___exception_guard_noexceptions_Lambda_13bfe =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<i32, *const i32>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_5c93f =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<OpIndex, *const OpIndex>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_9aaf4 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<Value, *mut Value>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_a6882 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<Edge, *mut Edge>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_a8e0d =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*const FrameStateOp, *mut *const FrameStateOp>>;

pub type __Cr___exception_guard_noexceptions_Lambda_860a1 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<AddressRegion, *const AddressRegion>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_f16b4 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut Tree, *mut *mut Tree>>;

pub type __Cr___exception_guard_noexceptions_Lambda_b9e94 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<i8, *mut i8>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_8b5dd = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<ExceptionHandlerTrampolineBuilder_Move, *mut ExceptionHandlerTrampolineBuilder_Move>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_f5fe9 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<V_Union_HeapNumber_Undefined, *mut V_Union_HeapNumber_Undefined>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_5a386 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<Tagged_HeapObject, *mut Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_fad83 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<MemoryRepresentation, *mut MemoryRepresentation>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_82a6d =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<MemoryRepresentation, *const MemoryRepresentation>>;

pub type __Cr___exception_guard_noexceptions_Lambda_73065 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<f64, *mut f64>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_569b5 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
        *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    >,
>;

pub type __Cr___exception_guard_noexceptions_Lambda_494f4 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<u32, *const u32>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_6ba94 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<WasmIntoJSInlinerImpl_Value, *mut WasmIntoJSInlinerImpl_Value>,
>;

#[cfg(feature = "testing")]
pub type __Cr___exception_guard_noexceptions_Lambda_43fd3 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut TaskRunner, *mut *mut TaskRunner>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_70525 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<*mut KnaMap_0f6e_TreeNodeBase, *mut *mut KnaMap_0f6e_TreeNodeBase>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_69f6d = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<*mut KnaMap_i32_i32_4_TreeNodeBase, *mut *mut KnaMap_i32_i32_4_TreeNodeBase>,
>;

pub type __Cr___exception_guard_noexceptions_Lambda_f8eca =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<usize, *const usize>>;

#[cfg(feature = "testing")]
pub type __Cr___exception_guard_noexceptions_Lambda_4bc91 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut TaskRunner, *const *mut TaskRunner>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_da31f =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<CharacterRange, *mut CharacterRange>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_70f6d = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_PropertyKey_959f_TreeNodeBase,
        *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_2eb8a = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
        *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_35a7a = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
        *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_05ebd = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<*mut KnaMap_i32_i32_TreeNodeBase, *mut *mut KnaMap_i32_i32_TreeNodeBase>,
>;

pub type __Cr___exception_guard_noexceptions_Lambda_a36ed =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<usize, *mut usize>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_42424 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<Parser_ExportClauseData, *mut Parser_ExportClauseData>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_f1783 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<CompiledReplacement_ReplacementPart, *mut CompiledReplacement_ReplacementPart>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_c63b4 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<NonTrivial_i32, *mut NonTrivial_i32>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_d4246 = __exception_guard_noexceptions<
    __uninitialized_move_Lambda<
        *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
        *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_47a94 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<*mut Block, *const *mut Block>>;

pub type __Cr___exception_guard_noexceptions_Lambda_91e41 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<unique_ptr_i32, *mut unique_ptr_i32>>;

pub type __Cr___exception_guard_noexceptions_Lambda_567b1 =
    __exception_guard_noexceptions<__uninitialized_move_Lambda<AddressRegion, *mut AddressRegion>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_2a07d =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<MachineType, *mut MachineType>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_38a4b =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<CallTarget, *mut CallTarget>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_1f674 =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<OpIndex, *const OpIndex>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_321bb =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<*const Block, *mut *const Block>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_afaaa =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<OpIndex, *mut OpIndex>>;

pub type __Cr___exception_guard_noexceptions_Lambda_192be =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<u8, *mut u8>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_175fa =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<*mut ValueNode, *mut *mut ValueNode>>;

pub type __Cr___exception_guard_noexceptions_Lambda_c563d =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<u32, *mut u32>>;

#[cfg(feature = "unittests")]
pub type __Cr___exception_guard_noexceptions_Lambda_f0dca =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<NonTrivial_i32, *mut NonTrivial_i32>>;

pub type __Cr___exception_guard_noexceptions_Lambda_fd8a5 =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<u16, *const u16>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_7f8f6 = __exception_guard_noexceptions<
    __uninitialized_copy_Lambda<WasmShuffleAnalyzer_ShuffleWindow, *mut WasmShuffleAnalyzer_ShuffleWindow>,
>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_571ef =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<*mut ValueNode, *const *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_b1bb0 =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<LiftoffVarState, *mut LiftoffVarState>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_84a75 =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<ContinuationRecord, *mut ContinuationRecord>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_ed993 =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<ValueType, *const ValueType>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_af40f =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<SwitchOp_Case, *mut SwitchOp_Case>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_2770f =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<ValueType, *mut ValueType>>;

#[cfg(feature = "v8")]
pub type __Cr___exception_guard_noexceptions_Lambda_4a609 =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<*mut Node, *mut *mut Node>>;

pub type __Cr___exception_guard_noexceptions_Lambda_df39d =
    __exception_guard_noexceptions<__uninitialized_copy_Lambda<i32, *mut i32>>;

pub type __Cr___exception_guard_noexceptions_Lambda_726c0 =
    __exception_guard_noexceptions<basic_string___init_with_sentinel_Lambda<__wrap_iter<*const i8>>>;

pub type __Cr___exception_guard_noexceptions_Lambda_c1e83 =
    __exception_guard_noexceptions<basic_string___init_with_sentinel_Lambda<__wrap_iter<*const u8>>>;

pub type __Cr___exception_guard_noexceptions_Lambda_318ee =
    __exception_guard_noexceptions<basic_string___init_with_sentinel_Lambda<__wrap_iter<*const i16>>>;

pub type __Cr___exception_guard_noexceptions_Lambda_3b5b2 =
    __exception_guard_noexceptions<basic_string___init_with_sentinel_Lambda<__wrap_iter<*mut i8>>>;

impl<_Rollback: Copy> __exception_guard_noexceptions<_Rollback> {
    #[inline]
    pub unsafe fn new(p1: _Rollback) -> Self { Self { __completed_: false, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_T_135_366b1<_Rollback: Copy>(
    ret: *mut __exception_guard_noexceptions<_Rollback>,
    __rollback: _Rollback,
) {
    *ret = __exception_guard_noexceptions::<_Rollback>::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_T_135_f6fbb<_Rollback: Copy>(
    ret: *mut __exception_guard_exceptions<_Rollback>,
    __rollback: _Rollback,
) {
    *ret = __exception_guard_exceptions::<_Rollback>::new(__rollback);
}

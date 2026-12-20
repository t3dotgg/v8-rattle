//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::{FileResult, Harness_Run_Lambda};
use crate::experimental::redline::copies::lib::__algorithm::copy::{
    __copy_018e, __copy_41ee, __copy_9a3a, __copy_a80d, __copy_aaaa, __copy_e38b,
};
use crate::experimental::redline::copies::lib::__algorithm::copy_n::{
    __copy_n_03b5, __copy_n_1da7, __copy_n_3d0b, __copy_n_7731, __copy_n_88a3, __copy_n_ac96, __copy_n_cc4d,
    __copy_n_cd1c,
};
use crate::experimental::redline::copies::lib::__iterator::distance::distance_af76;
use crate::experimental::redline::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_copy_3b3c, __uninitialized_allocator_copy_61c7, __uninitialized_allocator_copy_796f,
    __uninitialized_allocator_copy_7f8e, __uninitialized_allocator_copy_abe7,
    __uninitialized_allocator_copy_allocator_Rule_67a7, __uninitialized_allocator_copy_allocator_string_3df8,
    __uninitialized_allocator_copy_allocator_string_623a, __uninitialized_allocator_copy_allocator_string_d88b,
    __uninitialized_allocator_copy_d72d, __uninitialized_allocator_copy_d9af,
};
use crate::experimental::redline::core_::builder::Variable;
use crate::experimental::redline::core_::environment::{
    BuiltinGlobal, BuiltinType, DiscoveredApi, EnumList, NativeFunction, OptionsBag,
};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::wasm_module::WasmSignature;
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::probing::Hit;
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__iterator::distance::{__Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_c1179, __Cr_distance_T_T_73_d2a2d};
use crate::lib::__iterator::next::{__Cr_next_T_isize_28_0b063, __Cr_next_T_isize_28_989f9};
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_sub_T_T_218_d2053, __Cr_op_sub_T_T_218_e6543, __wrap_iter, __wrap_iter_const_string_view_ptr, op_eq_194,
};
use crate::lib::__memory::allocator::{allocator, allocator_string_view};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__memory::temp_value::__temp_value;
use crate::lib::__memory::unique_ptr::{unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_size_layout_e771_0e771, __split_buffer_size_layout_3bb9,
    __split_buffer_size_layout_42d0, __split_buffer_size_layout_4347, __split_buffer_size_layout_54be,
    __split_buffer_size_layout_5900, __split_buffer_size_layout_5f45, __split_buffer_size_layout_6685,
    __split_buffer_size_layout_66af, __split_buffer_size_layout_750e, __split_buffer_size_layout_7f9a,
    __split_buffer_size_layout_9c88, __split_buffer_size_layout_a64d, __split_buffer_size_layout_ac33,
    __split_buffer_size_layout_adc0, __split_buffer_size_layout_b612, __split_buffer_size_layout_b7b8,
    __split_buffer_size_layout_dd37, __split_buffer_size_layout_fe78, __split_buffer_size_layout_fee3,
    __split_buffer_string_view_d355, __split_buffer_usize_3b9e,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::thread::thread;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::pair::{pair_const_string_const_string, pair_const_string_f64, pair_string_JsonValue};
use crate::lib::__vector::layout::{
    __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa, __Cr___vector_layout_Node_ptr_allocator_Node_ptr_e86bb,
    __vector_layout_0051, __vector_layout_0178, __vector_layout_3c0c, __vector_layout_4da7, __vector_layout_6a1d,
    __vector_layout_7e36, __vector_layout_81c2, __vector_layout_8281, __vector_layout_BuiltinGlobal_9739,
    __vector_layout_BuiltinType_e2de, __vector_layout_DiscoveredApi_aced, __vector_layout_EnumList_allocator_EnumList,
    __vector_layout_ExploreArg_allocator_ExploreArg, __vector_layout_ExploreProbe_8cef,
    __vector_layout_FileResult_allocator_FileResult, __vector_layout_GenContext_allocator_GenContext,
    __vector_layout_Hit_allocator_Hit, __vector_layout_JsType_allocator_JsType,
    __vector_layout_OptionsBag_allocator_OptionsBag, __vector_layout_Rule_allocator_Rule,
    __vector_layout_TargetFlagEntry_5bc5, __vector_layout_Variable_allocator_Variable,
    __vector_layout_WasmSignature_46ea, __vector_layout_cd4a, __vector_layout_d615,
    __vector_layout_pair_string_f64_63a3, __vector_layout_string_allocator_string, __vector_layout_string_view_eb05,
    __vector_layout_thread_allocator_thread,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Expression_ptr__ConstructTransaction_07be1,
    __Cr_vector_Node_ptr__ConstructTransaction_a1ced, __Cr_vector_Node_ptr___destroy_vector_d4b46,
    __Cr_vector_Node_ptr_bfb49, __Cr_vector_Slot_60d2d, __Cr_vector_Slot_9e558, __Cr_vector_Statement_ptr_35b77,
    __Cr_vector_Statement_ptr__ConstructTransaction_43784, __Cr_vector_pair_string_JsonValue___destroy_vector_7cb11,
    __Cr_vector_pair_string_JsonValue_da383, vector_8dc0, vector_Accessor, vector_AmplifyStrategyInfo,
    vector_AmplifyStrategyInfo__ConstructTransaction, vector_AmplifyStrategyInfo___destroy_vector, vector_ApiGenerator,
    vector_ApiGenerator__ConstructTransaction, vector_ArgSpec, vector_ArgSpec__ConstructTransaction,
    vector_Binding_ptr, vector_Binding_ptr__ConstructTransaction, vector_BuiltinFunction,
    vector_BuiltinFunction__ConstructTransaction, vector_BuiltinGlobal, vector_BuiltinGlobal__ConstructTransaction,
    vector_BuiltinGlobal___destroy_vector, vector_BuiltinType, vector_BuiltinType__ConstructTransaction,
    vector_BuiltinType___destroy_vector, vector_Candidate, vector_DiscoveredApi, vector_DiscoveredApi___destroy_vector,
    vector_ElementOfImplCorpusType, vector_EnumList, vector_EnumList___destroy_vector, vector_ExploreArg,
    vector_ExploreArg___destroy_vector, vector_ExploreProbe, vector_ExploreProbe___destroy_vector,
    vector_FakeComponent_ptr, vector_FakeComponent_ptr__ConstructTransaction, vector_FileResult,
    vector_FileResult__ConstructTransaction, vector_FileResult___destroy_vector, vector_GenContext,
    vector_GenContext___destroy_vector, vector_Generator_ptr, vector_Generator_ptr__ConstructTransaction, vector_Hit,
    vector_Hit___destroy_vector, vector_HostObject, vector_JsType, vector_JsonValue,
    vector_JsonValue__ConstructTransaction, vector_JsonValue___destroy_vector, vector_KnownKey,
    vector_KnownKey__ConstructTransaction, vector_MemberSlot, vector_Mutator_ptr,
    vector_Mutator_ptr__ConstructTransaction, vector_NativeFunction, vector_NativeFunction__ConstructTransaction,
    vector_OptionKey, vector_OptionKey__ConstructTransaction, vector_OptionsBag, vector_OptionsBag___destroy_vector,
    vector_Param, vector_ParamSpec, vector_ParamSpec__ConstructTransaction, vector_Param__ConstructTransaction,
    vector_PrivateName, vector_PrivateName__ConstructTransaction, vector_ProgramPtr,
    vector_ProgramPtr__ConstructTransaction, vector_Receiver, vector_Reducer_ptr, vector_Rule,
    vector_Rule__ConstructTransaction, vector_Rule___destroy_vector, vector_Scope_ptr__ConstructTransaction,
    vector_ShapesGenerator, vector_ShapesGenerator__ConstructTransaction, vector_SwitchCase_ptr,
    vector_SwitchCase_ptr__ConstructTransaction, vector_TargetFlagEntry, vector_TargetFlagEntry___destroy_vector,
    vector_TemplateElement_ptr__ConstructTransaction, vector_Variable, vector_VariableDeclarator_ptr,
    vector_VariableDeclarator_ptr__ConstructTransaction, vector_Variable__ConstructTransaction, vector_ViewInfo,
    vector_WasmSignature, vector_WasmSignature___destroy_vector, vector_const_BuiltinGlobal_ptr,
    vector_const_Component_ptr, vector_const_Component_ptr__ConstructTransaction, vector_const_KnownKey_ptr,
    vector_const_PrivateName_ptr, vector_const_Tunable_ptr, vector_const_Tunable_ptr__ConstructTransaction,
    vector_const_Tunable_ptr___destroy_vector, vector_const_Variable_ptr, vector_const_ViewInfo_ptr,
    vector_pair_Slot_Statement_ptr, vector_pair_string_JsonValue__ConstructTransaction, vector_pair_string_f64,
    vector_pair_string_string, vector_pair_string_view_Expression_ptr, vector_pair_string_view_bool,
    vector_pair_string_view_i32, vector_pair_string_view_i32__ConstructTransaction,
    vector_pair_string_view_string_view__ConstructTransaction, vector_pair_u32_f64,
    vector_pair_u32_f64__ConstructTransaction, vector_string, vector_string__ConstructTransaction,
    vector_string___destroy_vector, vector_string_view, vector_thread, vector_unique_ptr_Generator,
    vector_unique_ptr_Generator___destroy_vector, vector_unique_ptr_Mutator,
    vector_unique_ptr_Mutator___destroy_vector, vector_unique_ptr_Reducer, vector_unique_ptr_Reducer___destroy_vector,
    vector_unique_ptr_Worker, vector_unique_ptr_Worker___destroy_vector, vector_vector_Statement_ptr,
    vector_vector_Statement_ptr_ptr, vector_vector_usize,
};
use crate::lib::deque::__deque_iterator_string_8526;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::copies::lib::__algorithm::move_::move__string_ptr_string_ptr;

impl rt::Destroy for vector_Accessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Accessor) { vector_Accessor::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Candidate {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Candidate) { vector_Candidate::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Receiver {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Receiver) { vector_Receiver::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_ViewInfo_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_ViewInfo_ptr) { vector_const_ViewInfo_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_BuiltinGlobal_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_BuiltinGlobal_ptr) {
        vector_const_BuiltinGlobal_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_const_Component_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_Component_ptr) { vector_const_Component_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_KnownKey_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_KnownKey_ptr) { vector_const_KnownKey_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_PrivateName_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_PrivateName_ptr) { vector_const_PrivateName_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_Tunable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_Tunable_ptr) { vector_const_Tunable_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_Variable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_Variable_ptr) { vector_const_Variable_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Slot_9e558 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Slot_9e558) { __Cr_vector_Slot_9e558::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_FakeComponent_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FakeComponent_ptr) { vector_FakeComponent_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_HostObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_HostObject) { vector_HostObject::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Param {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Param) { vector_Param::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ViewInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ViewInfo) { vector_ViewInfo::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_AmplifyStrategyInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_AmplifyStrategyInfo) { vector_AmplifyStrategyInfo::__Cr_dtor_f8dcc(this) }
}

impl rt::Destroy for vector_ApiGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ApiGenerator) { vector_ApiGenerator::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ArgSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ArgSpec) { vector_ArgSpec::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_MemberSlot {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MemberSlot) { vector_MemberSlot::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Slot_60d2d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Slot_60d2d) { __Cr_vector_Slot_60d2d::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_BuiltinFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BuiltinFunction) { vector_BuiltinFunction::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ExploreProbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ExploreProbe) { vector_ExploreProbe::__Cr_dtor_8e73c(this) }
}

impl rt::Destroy for vector_GenContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_GenContext) { vector_GenContext::__Cr_dtor_36be9(this) }
}

impl rt::Destroy for vector_Generator_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Generator_ptr) { vector_Generator_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_KnownKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_KnownKey) { vector_KnownKey::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Mutator_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Mutator_ptr) { vector_Mutator_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_OptionKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_OptionKey) { vector_OptionKey::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ParamSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ParamSpec) { vector_ParamSpec::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PrivateName {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PrivateName) { vector_PrivateName::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Reducer_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Reducer_ptr) { vector_Reducer_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ShapesGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ShapesGenerator) { vector_ShapesGenerator::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Variable {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Variable) { vector_Variable::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Binding_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Binding_ptr) { vector_Binding_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Expression_ptr_1a37f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Expression_ptr_1a37f) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for __Cr_vector_Node_ptr_bfb49 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Node_ptr_bfb49) { __Cr_vector_Node_ptr_bfb49::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Statement_ptr_35b77 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Statement_ptr_35b77) {
        __Cr_vector_Statement_ptr_35b77::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_SwitchCase_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SwitchCase_ptr) { vector_SwitchCase_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_VariableDeclarator_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_VariableDeclarator_ptr) { vector_VariableDeclarator_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_8dc0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_8dc0) { vector_8dc0::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_Slot_Statement_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_Slot_Statement_ptr) {
        vector_pair_Slot_Statement_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_pair_string_view_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_view_bool) { vector_pair_string_view_bool::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_string_view_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_view_i32) { vector_pair_string_view_i32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_string_view_Expression_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_view_Expression_ptr) {
        vector_pair_string_view_Expression_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_pair_u32_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_u32_f64) { vector_pair_u32_f64::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ProgramPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ProgramPtr) { vector_ProgramPtr::__Cr_dtor_9a447(this) }
}

impl rt::Destroy for vector_thread {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_thread) { vector_thread::__Cr_dtor_cbf0e(this) }
}

impl rt::Destroy for vector_unique_ptr_Reducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Reducer) { vector_unique_ptr_Reducer::__Cr_dtor_8eda8(this) }
}

impl rt::Destroy for vector_vector_Statement_ptr_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_Statement_ptr_ptr) {
        vector_vector_Statement_ptr_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_vector_Statement_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_Statement_ptr) { vector_vector_Statement_ptr::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_vector_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_usize) { vector_vector_usize::__Cr_dtor_ac359(this) }
}

impl vector_FileResult {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_b91e8(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_FileResult_allocator_FileResult::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_FileResult___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_FileResult___destroy_vector>(
            &raw mut guard,
            vector_FileResult___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_6ac18(this, __n);
        }
        __exception_guard_noexceptions::<vector_FileResult___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7ad2f(this: *mut Self) {
        vector_FileResult___destroy_vector::__Cr_call_a7cc0(&mut vector_FileResult___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_0cc6e(this: *mut Self) {
        Self::__base_destruct_at_end_FileResult_ptr(
            this,
            __vector_layout_FileResult_allocator_FileResult::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_FileResult_ptr(this: *mut Self, __new_last: *mut FileResult) {
        let mut soon_to_be_end = __vector_layout_FileResult_allocator_FileResult::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<FileResult>>::destroy_FileResult_0(
                *__vector_layout_FileResult_allocator_FileResult::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_FileResult_allocator_FileResult::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_6ac18(this: *mut Self, __n: usize) {
        let mut tx = vector_FileResult__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const FileResult != new_end {
            allocator_traits::<allocator<FileResult>>::construct_FileResult_0(
                *__vector_layout_FileResult_allocator_FileResult::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_const_Tunable_ptr {
    #[inline]
    pub unsafe fn ctor_46d5(
        this: *mut Self,
        __first: __wrap_iter<*const *mut Tunable>,
        __last: __wrap_iter<*const *mut Tunable>,
    ) {
        (*this).__layout_ = __vector_layout_cd4a::new();
        let n = __Cr_distance_T_T_73_c1179::<*mut Tunable>(__first, __last) as usize;
        Self::__init_with_size_5a13(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_5a13(
        this: *mut Self,
        __first: __wrap_iter<*const *mut Tunable>,
        __last: __wrap_iter<*const *mut Tunable>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_const_Tunable_ptr___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_const_Tunable_ptr___destroy_vector>(
            &raw mut guard,
            vector_const_Tunable_ptr___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_e346(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_const_Tunable_ptr___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_e346(
        this: *mut Self,
        __first: __wrap_iter<*const *mut Tunable>,
        __last: __wrap_iter<*const *mut Tunable>,
        __n: usize,
    ) {
        let mut tx = vector_const_Tunable_ptr__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_abe7(
            __vector_layout_cd4a::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl __Cr_vector_Node_ptr_bfb49 {
    #[inline]
    pub unsafe fn ctor___wrap_iter_Statement_ptr_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*mut *mut Statement>,
        __last: __wrap_iter<*mut *mut Statement>,
    ) {
        (*this).__layout_ = __Cr___vector_layout_Node_ptr_allocator_Node_ptr_e86bb::new();
        let n = __Cr_distance_T_T_73_d2a2d::<*mut Statement>(__first, __last) as usize;
        Self::__init_with_size_c339(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_c339(
        this: *mut Self,
        __first: __wrap_iter<*mut *mut Statement>,
        __last: __wrap_iter<*mut *mut Statement>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<__Cr_vector_Node_ptr___destroy_vector_d4b46>);
        __Cr___make_exception_guard_T_135_366b1::<__Cr_vector_Node_ptr___destroy_vector_d4b46>(
            &raw mut guard,
            __Cr_vector_Node_ptr___destroy_vector_d4b46::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_4e65(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<__Cr_vector_Node_ptr___destroy_vector_d4b46>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_4e65(
        this: *mut Self,
        __first: __wrap_iter<*mut *mut Statement>,
        __last: __wrap_iter<*mut *mut Statement>,
        __n: usize,
    ) {
        let mut tx = __Cr_vector_Node_ptr__ConstructTransaction_a1ced::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_d72d(
            __Cr___vector_layout_Node_ptr_allocator_Node_ptr_e86bb::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn ctor_const_string_view_ptr_0(
        this: *mut Self,
        __first: *const basic_string_view<i8, char_traits_i8>,
        __last: *const basic_string_view<i8, char_traits_i8>,
    ) {
        (*this).__layout_ = __vector_layout_string_allocator_string::new();
        let n = __Cr_distance_T_T_73_8171f::<basic_string_view<i8, char_traits_i8>>(__first, __last) as usize;
        Self::__init_with_size_84f0(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn ctor_8951(
        this: *mut Self,
        __first: __deque_iterator_string_8526,
        __last: __deque_iterator_string_8526,
    ) {
        (*this).__layout_ = __vector_layout_string_allocator_string::new();
        let n = distance_af76(__first, __last) as usize;
        Self::__init_with_size_6e31(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn assign_a414(
        this: *mut Self,
        __first: __wrap_iter_const_string_view_ptr,
        __last: __wrap_iter_const_string_view_ptr,
    ) {
        Self::__assign_with_size_6e3f(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<basic_string_view<i8, char_traits_i8>>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_string_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        Self::__insert_with_size_9d5c(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<basic_string<i8>>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_string_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: __wrap_iter<*mut basic_string<i8>>,
        __last: __wrap_iter<*mut basic_string<i8>>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        Self::__insert_with_size_2567(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<basic_string<i8>>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __init_with_size_84f0(
        this: *mut Self,
        __first: *const basic_string_view<i8, char_traits_i8>,
        __last: *const basic_string_view<i8, char_traits_i8>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_string___destroy_vector>(
            &raw mut guard,
            vector_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_c52a(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_6e31(
        this: *mut Self,
        __first: __deque_iterator_string_8526,
        __last: __deque_iterator_string_8526,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_string___destroy_vector>(
            &raw mut guard,
            vector_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_60d1(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_10f2(
        this: *mut Self,
        __first: __wrap_iter<*const basic_string<i8>>,
        __n: isize,
        __position: *mut basic_string<i8>,
    ) {
        __copy_n_7731(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_7be7(
        this: *mut Self,
        __first: __wrap_iter<*mut basic_string<i8>>,
        __n: isize,
        __position: *mut basic_string<i8>,
    ) {
        __copy_n_3d0b(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __construct_at_end_c52a(
        this: *mut Self,
        __first: *const basic_string_view<i8, char_traits_i8>,
        __last: *const basic_string_view<i8, char_traits_i8>,
        __n: usize,
    ) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_d88b(
            __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_60d1(
        this: *mut Self,
        __first: __deque_iterator_string_8526,
        __last: __deque_iterator_string_8526,
        __n: usize,
    ) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_3df8(
            __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_0bfb(
        this: *mut Self,
        __first: __wrap_iter<*mut basic_string<i8>>,
        __last: __wrap_iter<*mut basic_string<i8>>,
        __n: usize,
    ) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_623a(
            __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[inline]
    pub unsafe fn __assign_with_size_6e3f(
        this: *mut Self,
        __first: __wrap_iter_const_string_view_ptr,
        __last: __wrap_iter_const_string_view_ptr,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_88a3(
                    __first,
                    size as isize,
                    __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_eb2a(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_41ee(
                    __first,
                    __last,
                    __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__Cr___destruct_at_end_string_ptr_fe9bd(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_4ae4b(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__construct_at_end_eb2a(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_2eecf(this: *mut Self) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_0a9d0(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_i8_ptr_ref_i8_ptr_ref_1060_d5517(
        this: *mut Self,
        __args: *mut *const i8,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::__Cr_construct_allocator_string_ref_string_ptr_i8_ptr_ref_361_b2953(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_view_ref_string_view_ref_1060(
        this: *mut Self,
        __args: *const basic_string_view<i8, char_traits_i8>,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::construct_T_string_ptr_string_view_ref_361(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_e8fc2(this: *mut Self) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_0a9d0(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_2eecf(this);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_i8_ptr_ref_i8_ptr_ref_1091_5fba9(
        this: *mut Self,
        __args: *mut *const i8,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::__Cr_construct_allocator_string_ref_string_ptr_i8_ptr_ref_361_b2953(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_i8_ptr_ref_i8_ptr_ref_1060_d5517(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_string_view_ref_string_view_ref_1091(
        this: *mut Self,
        __args: *const basic_string_view<i8, char_traits_i8>,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::construct_T_string_ptr_string_view_ref_361(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_view_ref_string_view_ref_1060(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_erase___wrap_iter_const_string_ptr_e4503(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        rt::check!(!op_eq_194::<basic_string<i8>>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = __Cr_op_sub_T_T_218_d2053::<basic_string<i8>>(__position, Self::cbegin(this));
        let p = __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__Cr___destruct_at_end_string_ptr_fe9bd(
            this,
            move__string_ptr_string_ptr(
                p.add(1),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_9d5c(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
        __n: isize,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        let mut p = __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<basic_string<i8>>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_string_allocator_string::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<basic_string<i8>>(__first, dx);
                    Self::__construct_at_end_24f5(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_string_ptr_string_ptr_string_ptr_af230(
                            this,
                            p,
                            old_last,
                            p.offset(__n),
                        );
                        Self::__insert_assign_n_unchecked_10f2(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_string_ptr_string_ptr_string_ptr_af230(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_10f2(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
                __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<basic_string<i8>>::__construct_at_end_with_size___wrap_iter_const_string_ptr(v, __first, __n as usize);
                p = __vector_layout_string_allocator_string::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<basic_string<i8>>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_2567(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: __wrap_iter<*mut basic_string<i8>>,
        __last: __wrap_iter<*mut basic_string<i8>>,
        __n: isize,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        let mut p = __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<basic_string<i8>>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_string_allocator_string::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_989f9::<basic_string<i8>>(__first, dx);
                    Self::__construct_at_end_0bfb(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_string_ptr_string_ptr_string_ptr_af230(
                            this,
                            p,
                            old_last,
                            p.offset(__n),
                        );
                        Self::__insert_assign_n_unchecked_7be7(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_string_ptr_string_ptr_string_ptr_af230(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_7be7(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
                __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<basic_string<i8>>::__construct_at_end_with_size___wrap_iter_string_ptr(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_string_allocator_string::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<basic_string<i8>>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_FileResult___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_a7cc0(this: *mut Self) {
        if !__vector_layout_FileResult_allocator_FileResult::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_FileResult::__Cr_clear_0cc6e((*this).__vec_);
            allocator_traits::<allocator<FileResult>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_FileResult_allocator_FileResult::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_FileResult_allocator_FileResult::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_FileResult::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Hit___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_8e365(this: *mut Self) {
        if !__vector_layout_Hit_allocator_Hit::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Hit::__Cr_clear_f26e2((*this).__vec_);
            allocator_traits::<allocator<Hit>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Hit_allocator_Hit::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Hit_allocator_Hit::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Hit::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Rule___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_24073(this: *mut Self) {
        if !__vector_layout_Rule_allocator_Rule::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Rule::__Cr_clear_c71fd((*this).__vec_);
            allocator_traits::<allocator<Rule>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Rule_allocator_Rule::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Rule_allocator_Rule::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Rule::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_AmplifyStrategyInfo___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_50a3b(this: *mut Self) {
        if !__vector_layout_6a1d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_AmplifyStrategyInfo::__Cr_clear_9520e((*this).__vec_);
            allocator_traits::<allocator<AmplifyStrategyInfo>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6a1d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6a1d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_AmplifyStrategyInfo::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BuiltinGlobal___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9a94a(this: *mut Self) {
        if !__vector_layout_BuiltinGlobal_9739::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_BuiltinGlobal::__Cr_clear_711f0((*this).__vec_);
            allocator_traits::<allocator<BuiltinGlobal>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_BuiltinGlobal_9739::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_BuiltinGlobal_9739::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BuiltinGlobal::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BuiltinType___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_734ba(this: *mut Self) {
        if !__vector_layout_BuiltinType_e2de::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_BuiltinType::__Cr_clear_1a5f6((*this).__vec_);
            allocator_traits::<allocator<BuiltinType>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_BuiltinType_e2de::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_BuiltinType_e2de::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BuiltinType::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_DiscoveredApi___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_bed53(this: *mut Self) {
        if !__vector_layout_DiscoveredApi_aced::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_DiscoveredApi::__Cr_clear_6a415((*this).__vec_);
            allocator_traits::<allocator<DiscoveredApi>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_DiscoveredApi_aced::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_DiscoveredApi_aced::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_DiscoveredApi::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_EnumList___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_4add5(this: *mut Self) {
        if !__vector_layout_EnumList_allocator_EnumList::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_EnumList::__Cr_clear_ed9cb((*this).__vec_);
            allocator_traits::<allocator<EnumList>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_EnumList_allocator_EnumList::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_EnumList_allocator_EnumList::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_EnumList::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ExploreArg___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_04d5c(this: *mut Self) {
        if !__vector_layout_ExploreArg_allocator_ExploreArg::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_ExploreArg::__Cr_clear_edce5((*this).__vec_);
            allocator_traits::<allocator<ExploreArg>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ExploreArg_allocator_ExploreArg::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ExploreArg_allocator_ExploreArg::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ExploreArg::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ExploreProbe___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_73651(this: *mut Self) {
        if !__vector_layout_ExploreProbe_8cef::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ExploreProbe::__Cr_clear_a3dc7((*this).__vec_);
            allocator_traits::<allocator<ExploreProbe>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ExploreProbe_8cef::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ExploreProbe_8cef::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ExploreProbe::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TargetFlagEntry___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_85754(this: *mut Self) {
        if !__vector_layout_TargetFlagEntry_5bc5::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TargetFlagEntry::__Cr_clear_93e85((*this).__vec_);
            allocator_traits::<allocator<Fuzzer_TargetFlagEntry>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_TargetFlagEntry_5bc5::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TargetFlagEntry_5bc5::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TargetFlagEntry::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_GenContext___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_ce2ec(this: *mut Self) {
        if !__vector_layout_GenContext_allocator_GenContext::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_GenContext::__Cr_clear_f90cb((*this).__vec_);
            allocator_traits::<allocator<GenContext>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_GenContext_allocator_GenContext::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_GenContext_allocator_GenContext::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_GenContext::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_JsonValue___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3b829(this: *mut Self) {
        if !__Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            vector_JsonValue::__Cr_clear_e2123((*this).__vec_);
            allocator_traits::<allocator<JsonValue>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__begin_ptr(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                vector_JsonValue::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_OptionsBag___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3d7f7(this: *mut Self) {
        if !__vector_layout_OptionsBag_allocator_OptionsBag::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_OptionsBag::__Cr_clear_8da21((*this).__vec_);
            allocator_traits::<allocator<OptionsBag>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_OptionsBag_allocator_OptionsBag::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_OptionsBag_allocator_OptionsBag::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_OptionsBag::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_WasmSignature___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_8d240(this: *mut Self) {
        if !__vector_layout_WasmSignature_46ea::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_WasmSignature::__Cr_clear_80cb5((*this).__vec_);
            allocator_traits::<allocator<WasmSignature>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_WasmSignature_46ea::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_WasmSignature_46ea::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_WasmSignature::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_pair_string_JsonValue___destroy_vector_7cb11 {
    #[inline]
    pub unsafe fn __Cr_call_5b5ba(this: *mut Self) {
        if !__vector_layout_d615::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            __Cr_vector_pair_string_JsonValue_da383::__Cr_clear_e75bc((*this).__vec_);
            allocator_traits::<allocator<pair_string_JsonValue>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_d615::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_d615::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_pair_string_JsonValue_da383::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Generator___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_fdbda(this: *mut Self) {
        if !__vector_layout_4da7::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Generator::__Cr_clear_038d0((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Generator>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_4da7::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4da7::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Generator::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Mutator___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f5062(this: *mut Self) {
        if !__vector_layout_7e36::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Mutator::__Cr_clear_65ad4((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Mutator>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_7e36::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_7e36::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Mutator::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Reducer___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b3bdb(this: *mut Self) {
        if !__vector_layout_8281::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Reducer::__Cr_clear_8d0f3((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Reducer>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_8281::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8281::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Reducer::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Worker___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_65d5a(this: *mut Self) {
        if !__vector_layout_0178::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Worker::__Cr_clear_2f074((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Worker>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_0178::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0178::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Worker::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Hit {
    #[inline]
    pub unsafe fn __Cr_dtor_2beac(this: *mut Self) {
        vector_Hit___destroy_vector::__Cr_call_8e365(&mut vector_Hit___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_Hit_ref(this: *mut Self, __x: *mut Hit) { Self::emplace_back_Hit(this, __x); }

    #[inline]
    pub unsafe fn __Cr_clear_f26e2(this: *mut Self) {
        Self::__base_destruct_at_end_Hit_ptr(
            this,
            __vector_layout_Hit_allocator_Hit::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Hit_ptr(this: *mut Self, __new_last: *mut Hit) {
        let mut soon_to_be_end = __vector_layout_Hit_allocator_Hit::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Hit>>::destroy_Hit_0(
                *__vector_layout_Hit_allocator_Hit::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Hit_allocator_Hit::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Hit(this: *mut Self, __args: *mut Hit) -> *mut Hit {
        rt::local!(v, __Cr___split_buffer_03b59<Hit>);
        __Cr___split_buffer_03b59::<Hit>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Hit_allocator_Hit::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_54be::end(v as *mut __split_buffer_size_layout_54be);
        allocator_traits::<allocator<Hit>>::construct_Hit_Hit_0(
            *__vector_layout_Hit_allocator_Hit::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_54be::__set_sentinel(v as *mut __split_buffer_size_layout_54be, end);
        __vector_layout_Hit_allocator_Hit::__relocate___split_buffer_Hit_883f_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Hit(this: *mut Self, __args: *mut Hit) -> *mut Hit {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Hit>>::construct_Hit_Hit_0(
                *__vector_layout_Hit_allocator_Hit::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Hit_allocator_Hit::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Hit_allocator_Hit::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Hit(this, __args);
        }
        __vector_layout_Hit_allocator_Hit::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Rule {
    #[inline]
    pub unsafe fn __Cr_dtor_c50e6(this: *mut Self) {
        vector_Rule___destroy_vector::__Cr_call_24073(&mut vector_Rule___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_Rule(this: *mut Self, __il: initializer_list<Rule>) {
        (*this).__layout_ = __vector_layout_Rule_allocator_Rule::new();
        Self::__init_with_size_const_Rule_ptr_const_Rule_ptr(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn push_back_Rule_ref(this: *mut Self, __x: *mut Rule) { Self::emplace_back_Rule(this, __x); }

    #[inline]
    pub unsafe fn __Cr_clear_c71fd(this: *mut Self) {
        Self::__base_destruct_at_end_Rule_ptr(
            this,
            __vector_layout_Rule_allocator_Rule::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_const_Rule_ptr_const_Rule_ptr(
        this: *mut Self,
        __first: *const Rule,
        __last: *const Rule,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_Rule___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_Rule___destroy_vector>(
            &raw mut guard,
            vector_Rule___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_const_Rule_ptr_const_Rule_ptr(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_Rule___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Rule_ptr(this: *mut Self, __new_last: *mut Rule) {
        let mut soon_to_be_end = __vector_layout_Rule_allocator_Rule::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Rule>>::destroy_Rule_0(
                *__vector_layout_Rule_allocator_Rule::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Rule_allocator_Rule::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_const_Rule_ptr_const_Rule_ptr(
        this: *mut Self,
        __first: *const Rule,
        __last: *const Rule,
        __n: usize,
    ) {
        let mut tx = vector_Rule__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_Rule_67a7(
            __vector_layout_Rule_allocator_Rule::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Rule(this: *mut Self, __args: *mut Rule) -> *mut Rule {
        rt::local!(v, __Cr___split_buffer_03b59<Rule>);
        __Cr___split_buffer_03b59::<Rule>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Rule_allocator_Rule::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_adc0::end(v as *mut __split_buffer_size_layout_adc0);
        allocator_traits::<allocator<Rule>>::construct_Rule_Rule_0(
            *__vector_layout_Rule_allocator_Rule::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_adc0::__set_sentinel(v as *mut __split_buffer_size_layout_adc0, end);
        __vector_layout_Rule_allocator_Rule::__relocate___split_buffer_Rule_a08e_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Rule(this: *mut Self, __args: *mut Rule) -> *mut Rule {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Rule>>::construct_Rule_Rule_0(
                *__vector_layout_Rule_allocator_Rule::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Rule_allocator_Rule::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Rule_allocator_Rule::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Rule(this, __args);
        }
        __vector_layout_Rule_allocator_Rule::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_f8dcc(this: *mut Self) {
        vector_AmplifyStrategyInfo___destroy_vector::__Cr_call_50a3b(
            &mut vector_AmplifyStrategyInfo___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_AmplifyStrategyInfo(
        this: *mut Self,
        __il: initializer_list<AmplifyStrategyInfo>,
    ) {
        (*this).__layout_ = __vector_layout_6a1d::new();
        Self::__init_with_size_f136(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_9520e(this: *mut Self) {
        Self::__base_destruct_at_end_AmplifyStrategyInfo_ptr(
            this,
            __vector_layout_6a1d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_f136(
        this: *mut Self,
        __first: *const AmplifyStrategyInfo,
        __last: *const AmplifyStrategyInfo,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_AmplifyStrategyInfo___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_AmplifyStrategyInfo___destroy_vector>(
            &raw mut guard,
            vector_AmplifyStrategyInfo___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_2cc6(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_AmplifyStrategyInfo___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_AmplifyStrategyInfo_ptr(
        this: *mut Self,
        __new_last: *mut AmplifyStrategyInfo,
    ) {
        let mut soon_to_be_end = __vector_layout_6a1d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<AmplifyStrategyInfo>>::destroy_AmplifyStrategyInfo_0(
                *__vector_layout_6a1d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6a1d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_2cc6(
        this: *mut Self,
        __first: *const AmplifyStrategyInfo,
        __last: *const AmplifyStrategyInfo,
        __n: usize,
    ) {
        let mut tx = vector_AmplifyStrategyInfo__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_61c7(
            __vector_layout_6a1d::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_BuiltinGlobal {
    #[inline]
    pub unsafe fn __Cr_dtor_2b372(this: *mut Self) {
        vector_BuiltinGlobal___destroy_vector::__Cr_call_9a94a(&mut vector_BuiltinGlobal___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn op_assign_initializer_list_BuiltinGlobal(
        this: *mut Self,
        __il: initializer_list<BuiltinGlobal>,
    ) -> *mut Self {
        Self::assign_const_BuiltinGlobal_ptr_0(this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn assign_const_BuiltinGlobal_ptr_0(
        this: *mut Self,
        __first: *const BuiltinGlobal,
        __last: *const BuiltinGlobal,
    ) {
        Self::__assign_with_size_d3ab(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<BuiltinGlobal>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn push_back_BuiltinGlobal_ref(this: *mut Self, __x: *mut BuiltinGlobal) {
        Self::emplace_back_BuiltinGlobal(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_711f0(this: *mut Self) {
        Self::__base_destruct_at_end_BuiltinGlobal_ptr(
            this,
            __vector_layout_BuiltinGlobal_9739::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BuiltinGlobal_ptr(this: *mut Self, __new_last: *mut BuiltinGlobal) {
        Self::__base_destruct_at_end_BuiltinGlobal_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_BuiltinGlobal_ptr(this: *mut Self, __new_last: *mut BuiltinGlobal) {
        let mut soon_to_be_end = __vector_layout_BuiltinGlobal_9739::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<BuiltinGlobal>>::destroy_BuiltinGlobal_0(
                *__vector_layout_BuiltinGlobal_9739::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_BuiltinGlobal_9739::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_390a3(this: *mut Self) {
        if !__vector_layout_BuiltinGlobal_9739::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_711f0(this);
            allocator_traits::<allocator<BuiltinGlobal>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_BuiltinGlobal_9739::__alloc(&raw mut (*this).__layout_),
                __vector_layout_BuiltinGlobal_9739::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_BuiltinGlobal_9739::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_6aab(
        this: *mut Self,
        __first: *const BuiltinGlobal,
        __last: *const BuiltinGlobal,
        __n: usize,
    ) {
        let mut tx = vector_BuiltinGlobal__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_3b3c(
            __vector_layout_BuiltinGlobal_9739::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __assign_with_size_d3ab(
        this: *mut Self,
        __first: *const BuiltinGlobal,
        __last: *const BuiltinGlobal,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_cc4d(
                    __first,
                    size as isize,
                    __vector_layout_BuiltinGlobal_9739::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_6aab(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_9a3a(
                    __first,
                    __last,
                    __vector_layout_BuiltinGlobal_9739::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end_BuiltinGlobal_ptr(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_390a3(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__construct_at_end_6aab(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_BuiltinGlobal(
        this: *mut Self,
        __args: *mut BuiltinGlobal,
    ) -> *mut BuiltinGlobal {
        rt::local!(v, __Cr___split_buffer_03b59<BuiltinGlobal>);
        __Cr___split_buffer_03b59::<BuiltinGlobal>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_BuiltinGlobal_9739::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ac33::end(v as *mut __split_buffer_size_layout_ac33);
        allocator_traits::<allocator<BuiltinGlobal>>::construct_BuiltinGlobal_BuiltinGlobal_0(
            *__vector_layout_BuiltinGlobal_9739::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ac33::__set_sentinel(v as *mut __split_buffer_size_layout_ac33, end);
        __vector_layout_BuiltinGlobal_9739::__relocate___split_buffer_BuiltinGlobal_40b5_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_BuiltinGlobal(this: *mut Self, __args: *mut BuiltinGlobal) -> *mut BuiltinGlobal {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BuiltinGlobal>>::construct_BuiltinGlobal_BuiltinGlobal_0(
                *__vector_layout_BuiltinGlobal_9739::__alloc(&raw mut (*this).__layout_),
                __vector_layout_BuiltinGlobal_9739::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_BuiltinGlobal_9739::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_BuiltinGlobal(this, __args);
        }
        __vector_layout_BuiltinGlobal_9739::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_BuiltinType {
    #[inline]
    pub unsafe fn __Cr_dtor_00c82(this: *mut Self) {
        vector_BuiltinType___destroy_vector::__Cr_call_734ba(&mut vector_BuiltinType___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn op_assign_initializer_list_BuiltinType(
        this: *mut Self,
        __il: initializer_list<BuiltinType>,
    ) -> *mut Self {
        Self::assign_const_BuiltinType_ptr_0(this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn assign_const_BuiltinType_ptr_0(
        this: *mut Self,
        __first: *const BuiltinType,
        __last: *const BuiltinType,
    ) {
        Self::__assign_with_size_232d(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<BuiltinType>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn push_back_BuiltinType_ref(this: *mut Self, __x: *mut BuiltinType) {
        Self::emplace_back_BuiltinType(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_1a5f6(this: *mut Self) {
        Self::__base_destruct_at_end_BuiltinType_ptr(
            this,
            __vector_layout_BuiltinType_e2de::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BuiltinType_ptr(this: *mut Self, __new_last: *mut BuiltinType) {
        Self::__base_destruct_at_end_BuiltinType_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_BuiltinType_ptr(this: *mut Self, __new_last: *mut BuiltinType) {
        let mut soon_to_be_end = __vector_layout_BuiltinType_e2de::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<BuiltinType>>::destroy_BuiltinType_0(
                *__vector_layout_BuiltinType_e2de::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_BuiltinType_e2de::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_85f3f(this: *mut Self) {
        if !__vector_layout_BuiltinType_e2de::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_1a5f6(this);
            allocator_traits::<allocator<BuiltinType>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_BuiltinType_e2de::__alloc(&raw mut (*this).__layout_),
                __vector_layout_BuiltinType_e2de::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_BuiltinType_e2de::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_151e(
        this: *mut Self,
        __first: *const BuiltinType,
        __last: *const BuiltinType,
        __n: usize,
    ) {
        let mut tx = vector_BuiltinType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_796f(
            __vector_layout_BuiltinType_e2de::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __assign_with_size_232d(
        this: *mut Self,
        __first: *const BuiltinType,
        __last: *const BuiltinType,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_cd1c(
                    __first,
                    size as isize,
                    __vector_layout_BuiltinType_e2de::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_151e(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_e38b(
                    __first,
                    __last,
                    __vector_layout_BuiltinType_e2de::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end_BuiltinType_ptr(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_85f3f(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__construct_at_end_151e(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_BuiltinType(this: *mut Self, __args: *mut BuiltinType) -> *mut BuiltinType {
        rt::local!(v, __Cr___split_buffer_03b59<BuiltinType>);
        __Cr___split_buffer_03b59::<BuiltinType>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_BuiltinType_e2de::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7f9a::end(v as *mut __split_buffer_size_layout_7f9a);
        allocator_traits::<allocator<BuiltinType>>::construct_BuiltinType_BuiltinType_0(
            *__vector_layout_BuiltinType_e2de::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7f9a::__set_sentinel(v as *mut __split_buffer_size_layout_7f9a, end);
        __vector_layout_BuiltinType_e2de::__relocate___split_buffer_BuiltinType_b7db_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_BuiltinType(this: *mut Self, __args: *mut BuiltinType) -> *mut BuiltinType {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BuiltinType>>::construct_BuiltinType_BuiltinType_0(
                *__vector_layout_BuiltinType_e2de::__alloc(&raw mut (*this).__layout_),
                __vector_layout_BuiltinType_e2de::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_BuiltinType_e2de::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_BuiltinType(this, __args);
        }
        __vector_layout_BuiltinType_e2de::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_DiscoveredApi {
    #[inline]
    pub unsafe fn __Cr_dtor_c8497(this: *mut Self) {
        vector_DiscoveredApi___destroy_vector::__Cr_call_bed53(&mut vector_DiscoveredApi___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_DiscoveredApi_ref(this: *mut Self, __x: *mut DiscoveredApi) {
        Self::emplace_back_DiscoveredApi(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_6a415(this: *mut Self) {
        Self::__base_destruct_at_end_DiscoveredApi_ptr(
            this,
            __vector_layout_DiscoveredApi_aced::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_DiscoveredApi_ptr(this: *mut Self, __new_last: *mut DiscoveredApi) {
        let mut soon_to_be_end = __vector_layout_DiscoveredApi_aced::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DiscoveredApi>>::destroy_DiscoveredApi_0(
                *__vector_layout_DiscoveredApi_aced::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_DiscoveredApi_aced::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_DiscoveredApi(
        this: *mut Self,
        __args: *mut DiscoveredApi,
    ) -> *mut DiscoveredApi {
        rt::local!(v, __Cr___split_buffer_03b59<DiscoveredApi>);
        __Cr___split_buffer_03b59::<DiscoveredApi>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_DiscoveredApi_aced::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5f45::end(v as *mut __split_buffer_size_layout_5f45);
        allocator_traits::<allocator<DiscoveredApi>>::construct_DiscoveredApi_DiscoveredApi_0(
            *__vector_layout_DiscoveredApi_aced::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5f45::__set_sentinel(v as *mut __split_buffer_size_layout_5f45, end);
        __vector_layout_DiscoveredApi_aced::__relocate___split_buffer_DiscoveredApi_90db_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_DiscoveredApi(this: *mut Self, __args: *mut DiscoveredApi) -> *mut DiscoveredApi {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DiscoveredApi>>::construct_DiscoveredApi_DiscoveredApi_0(
                *__vector_layout_DiscoveredApi_aced::__alloc(&raw mut (*this).__layout_),
                __vector_layout_DiscoveredApi_aced::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_DiscoveredApi_aced::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_DiscoveredApi(this, __args);
        }
        __vector_layout_DiscoveredApi_aced::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_EnumList {
    #[inline]
    pub unsafe fn __Cr_dtor_6c82f(this: *mut Self) {
        vector_EnumList___destroy_vector::__Cr_call_4add5(&mut vector_EnumList___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_EnumList_ref(this: *mut Self, __x: *mut EnumList) {
        Self::emplace_back_EnumList(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ed9cb(this: *mut Self) {
        Self::__base_destruct_at_end_EnumList_ptr(
            this,
            __vector_layout_EnumList_allocator_EnumList::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_EnumList_ptr(this: *mut Self, __new_last: *mut EnumList) {
        let mut soon_to_be_end = __vector_layout_EnumList_allocator_EnumList::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<EnumList>>::destroy_EnumList_0(
                *__vector_layout_EnumList_allocator_EnumList::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_EnumList_allocator_EnumList::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_EnumList(this: *mut Self, __args: *mut EnumList) -> *mut EnumList {
        rt::local!(v, __Cr___split_buffer_03b59<EnumList>);
        __Cr___split_buffer_03b59::<EnumList>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_EnumList_allocator_EnumList::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fee3::end(v as *mut __split_buffer_size_layout_fee3);
        allocator_traits::<allocator<EnumList>>::construct_EnumList_EnumList_0(
            *__vector_layout_EnumList_allocator_EnumList::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fee3::__set_sentinel(v as *mut __split_buffer_size_layout_fee3, end);
        __vector_layout_EnumList_allocator_EnumList::__relocate___split_buffer_EnumList_8202_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_EnumList(this: *mut Self, __args: *mut EnumList) -> *mut EnumList {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<EnumList>>::construct_EnumList_EnumList_0(
                *__vector_layout_EnumList_allocator_EnumList::__alloc(&raw mut (*this).__layout_),
                __vector_layout_EnumList_allocator_EnumList::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_EnumList_allocator_EnumList::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_EnumList(this, __args);
        }
        __vector_layout_EnumList_allocator_EnumList::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ExploreArg {
    #[inline]
    pub unsafe fn __Cr_dtor_3cb7c(this: *mut Self) {
        vector_ExploreArg___destroy_vector::__Cr_call_04d5c(&mut vector_ExploreArg___destroy_vector::new(this));
    }

    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn push_back_ExploreArg_ref(this: *mut Self, __x: *const ExploreArg) {
        Self::emplace_back_ExploreArg_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_edce5(this: *mut Self) {
        Self::__base_destruct_at_end_ExploreArg_ptr(
            this,
            __vector_layout_ExploreArg_allocator_ExploreArg::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ExploreArg_ptr(this: *mut Self, __new_last: *mut ExploreArg) {
        let mut soon_to_be_end = __vector_layout_ExploreArg_allocator_ExploreArg::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<ExploreArg>>::destroy_ExploreArg_0(
                *__vector_layout_ExploreArg_allocator_ExploreArg::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ExploreArg_allocator_ExploreArg::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ExploreArg_ref(
        this: *mut Self,
        __args: *const ExploreArg,
    ) -> *mut ExploreArg {
        rt::local!(v, __Cr___split_buffer_03b59<ExploreArg>);
        __Cr___split_buffer_03b59::<ExploreArg>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ExploreArg_allocator_ExploreArg::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_6685::end(v as *mut __split_buffer_size_layout_6685);
        allocator_traits::<allocator<ExploreArg>>::construct_ExploreArg_ExploreArg_ref_0(
            *__vector_layout_ExploreArg_allocator_ExploreArg::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_6685::__set_sentinel(v as *mut __split_buffer_size_layout_6685, end);
        __vector_layout_ExploreArg_allocator_ExploreArg::__relocate___split_buffer_ExploreArg_21f7_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ExploreArg_ref(this: *mut Self, __args: *const ExploreArg) -> *mut ExploreArg {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ExploreArg>>::construct_ExploreArg_ExploreArg_ref_0(
                *__vector_layout_ExploreArg_allocator_ExploreArg::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ExploreArg_allocator_ExploreArg::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ExploreArg_allocator_ExploreArg::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ExploreArg_ref(this, __args);
        }
        __vector_layout_ExploreArg_allocator_ExploreArg::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ExploreProbe {
    #[inline]
    pub unsafe fn __Cr_dtor_8e73c(this: *mut Self) {
        vector_ExploreProbe___destroy_vector::__Cr_call_73651(&mut vector_ExploreProbe___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn op_assign_vector_ExploreProbe_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_ExploreProbe_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn push_back_ExploreProbe_ref(this: *mut Self, __x: *mut ExploreProbe) {
        Self::emplace_back_ExploreProbe(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a3dc7(this: *mut Self) {
        Self::__base_destruct_at_end_ExploreProbe_ptr(
            this,
            __vector_layout_ExploreProbe_8cef::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ExploreProbe_ptr(this: *mut Self, __new_last: *mut ExploreProbe) {
        let mut soon_to_be_end = __vector_layout_ExploreProbe_8cef::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<ExploreProbe>>::destroy_ExploreProbe_0(
                *__vector_layout_ExploreProbe_8cef::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ExploreProbe_8cef::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_02062(this: *mut Self) {
        if !__vector_layout_ExploreProbe_8cef::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_a3dc7(this);
            allocator_traits::<allocator<ExploreProbe>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ExploreProbe_8cef::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ExploreProbe_8cef::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_ExploreProbe_8cef::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_vector_ExploreProbe_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_02062(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_ExploreProbe_8cef::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ExploreProbe(
        this: *mut Self,
        __args: *mut ExploreProbe,
    ) -> *mut ExploreProbe {
        rt::local!(v, __Cr___split_buffer_03b59<ExploreProbe>);
        __Cr___split_buffer_03b59::<ExploreProbe>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ExploreProbe_8cef::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_42d0::end(v as *mut __split_buffer_size_layout_42d0);
        allocator_traits::<allocator<ExploreProbe>>::construct_ExploreProbe_ExploreProbe_0(
            *__vector_layout_ExploreProbe_8cef::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_42d0::__set_sentinel(v as *mut __split_buffer_size_layout_42d0, end);
        __vector_layout_ExploreProbe_8cef::__relocate___split_buffer_ExploreProbe_039b_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ExploreProbe(this: *mut Self, __args: *mut ExploreProbe) -> *mut ExploreProbe {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ExploreProbe>>::construct_ExploreProbe_ExploreProbe_0(
                *__vector_layout_ExploreProbe_8cef::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ExploreProbe_8cef::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ExploreProbe_8cef::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ExploreProbe(this, __args);
        }
        __vector_layout_ExploreProbe_8cef::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_TargetFlagEntry {
    #[inline]
    pub unsafe fn __Cr_dtor_120d6(this: *mut Self) {
        vector_TargetFlagEntry___destroy_vector::__Cr_call_85754(&mut vector_TargetFlagEntry___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn push_back_TargetFlagEntry_ref(this: *mut Self, __x: *mut Fuzzer_TargetFlagEntry) {
        Self::emplace_back_TargetFlagEntry(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_93e85(this: *mut Self) {
        Self::__base_destruct_at_end_TargetFlagEntry_ptr(
            this,
            __vector_layout_TargetFlagEntry_5bc5::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_TargetFlagEntry_ptr(this: *mut Self, __new_last: *mut Fuzzer_TargetFlagEntry) {
        let mut soon_to_be_end = __vector_layout_TargetFlagEntry_5bc5::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Fuzzer_TargetFlagEntry>>::destroy_TargetFlagEntry_0(
                *__vector_layout_TargetFlagEntry_5bc5::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TargetFlagEntry_5bc5::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_TargetFlagEntry(
        this: *mut Self,
        __args: *mut Fuzzer_TargetFlagEntry,
    ) -> *mut Fuzzer_TargetFlagEntry {
        rt::local!(v, __Cr___split_buffer_03b59<Fuzzer_TargetFlagEntry>);
        __Cr___split_buffer_03b59::<Fuzzer_TargetFlagEntry>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TargetFlagEntry_5bc5::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_750e::end(v as *mut __split_buffer_size_layout_750e);
        allocator_traits::<allocator<Fuzzer_TargetFlagEntry>>::construct_TargetFlagEntry_e58d(
            *__vector_layout_TargetFlagEntry_5bc5::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_750e::__set_sentinel(v as *mut __split_buffer_size_layout_750e, end);
        __vector_layout_TargetFlagEntry_5bc5::__relocate___split_buffer_TargetFlagEntry_6e3e_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_TargetFlagEntry(
        this: *mut Self,
        __args: *mut Fuzzer_TargetFlagEntry,
    ) -> *mut Fuzzer_TargetFlagEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Fuzzer_TargetFlagEntry>>::construct_TargetFlagEntry_e58d(
                *__vector_layout_TargetFlagEntry_5bc5::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TargetFlagEntry_5bc5::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_TargetFlagEntry_5bc5::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_TargetFlagEntry(this, __args);
        }
        __vector_layout_TargetFlagEntry_5bc5::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_GenContext {
    #[inline]
    pub unsafe fn __Cr_dtor_36be9(this: *mut Self) {
        vector_GenContext___destroy_vector::__Cr_call_ce2ec(&mut vector_GenContext___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_GenContext_ref(this: *mut Self, __x: *mut GenContext) {
        Self::emplace_back_GenContext(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_f90cb(this: *mut Self) {
        Self::__base_destruct_at_end_GenContext_ptr(
            this,
            __vector_layout_GenContext_allocator_GenContext::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_GenContext_ptr(this: *mut Self, __new_last: *mut GenContext) {
        let mut soon_to_be_end = __vector_layout_GenContext_allocator_GenContext::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<GenContext>>::destroy_GenContext_0(
                *__vector_layout_GenContext_allocator_GenContext::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_GenContext_allocator_GenContext::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_c540e(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<GenContext>);
            __Cr___split_buffer_03b59::<GenContext>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_GenContext_allocator_GenContext::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_GenContext_allocator_GenContext::__relocate___split_buffer_GenContext_90cf_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_GenContext(this: *mut Self, __args: *mut GenContext) -> *mut GenContext {
        rt::local!(v, __Cr___split_buffer_03b59<GenContext>);
        __Cr___split_buffer_03b59::<GenContext>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_GenContext_allocator_GenContext::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4347::end(v as *mut __split_buffer_size_layout_4347);
        allocator_traits::<allocator<GenContext>>::construct_GenContext_GenContext_0(
            *__vector_layout_GenContext_allocator_GenContext::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4347::__set_sentinel(v as *mut __split_buffer_size_layout_4347, end);
        __vector_layout_GenContext_allocator_GenContext::__relocate___split_buffer_GenContext_90cf_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_GenContext(this: *mut Self, __args: *mut GenContext) -> *mut GenContext {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GenContext>>::construct_GenContext_GenContext_0(
                *__vector_layout_GenContext_allocator_GenContext::__alloc(&raw mut (*this).__layout_),
                __vector_layout_GenContext_allocator_GenContext::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_GenContext_allocator_GenContext::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_GenContext(this, __args);
        }
        __vector_layout_GenContext_allocator_GenContext::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_JsonValue {
    #[inline]
    pub unsafe fn __Cr_dtor_e9a72(this: *mut Self) {
        vector_JsonValue___destroy_vector::__Cr_call_3b829(&mut vector_JsonValue___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_JsonValue_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<JsonValue>>::select_on_container_copy_construction(
                *__Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_9927(
            this,
            __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_JsonValue_ref_79121(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_JsonValue_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn assign_const_JsonValue_ptr_0(this: *mut Self, __first: *const JsonValue, __last: *const JsonValue) {
        Self::__assign_with_size_5ce9(this, __first, __last, __Cr_distance_T_T_73_8171f::<JsonValue>(__first, __last));
    }

    #[inline]
    pub unsafe fn __Cr_push_back_JsonValue_ref_b6407(this: *mut Self, __x: *const JsonValue) {
        Self::emplace_back_JsonValue_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_e2123(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_JsonValue_ptr_5f0f4(
            this,
            __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_9927(
        this: *mut Self,
        __first: *const JsonValue,
        __last: *const JsonValue,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_JsonValue___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_JsonValue___destroy_vector>(
            &raw mut guard,
            vector_JsonValue___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_f60b(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_JsonValue___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_JsonValue_ptr(this: *mut Self, __new_last: *mut JsonValue) {
        Self::__Cr___base_destruct_at_end_JsonValue_ptr_5f0f4(this, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_JsonValue_ptr_5f0f4(this: *mut Self, __new_last: *mut JsonValue) {
        let mut soon_to_be_end =
            __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<JsonValue>>::__Cr_destroy_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_372_4b006(*__Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_4be97(this: *mut Self) {
        if !__Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__begin_ptr(&raw mut (*this).__layout_).is_null()
        {
            Self::__Cr_clear_e2123(this);
            allocator_traits::<allocator<JsonValue>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__reset_without_allocator(
                &raw mut (*this).__layout_,
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_f60b(
        this: *mut Self,
        __first: *const JsonValue,
        __last: *const JsonValue,
        __n: usize,
    ) {
        let mut tx = vector_JsonValue__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_7f8e(
            __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_JsonValue_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_4be97(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_JsonValue_ref_0ef61(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_const_JsonValue_ptr_0(
                this,
                __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__begin_ptr_const(
                    &raw const (*__x).__layout_,
                ),
                __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __assign_with_size_5ce9(
        this: *mut Self,
        __first: *const JsonValue,
        __last: *const JsonValue,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_03b5(
                    __first,
                    size as isize,
                    __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_f60b(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_a80d(
                    __first,
                    __last,
                    __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end_JsonValue_ptr(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_4be97(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__construct_at_end_f60b(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_cf5db(this: *mut Self) -> *mut JsonValue {
        rt::local!(v, __Cr___split_buffer_03b59<JsonValue>);
        __Cr___split_buffer_03b59::<JsonValue>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_9c88::end(v as *mut __split_buffer_size_layout_9c88);
        allocator_traits::<allocator<JsonValue>>::construct_JsonValue_0(
            *__Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_9c88::__set_sentinel(v as *mut __split_buffer_size_layout_9c88, end);
        __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__relocate___split_buffer_JsonValue_8b83_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_JsonValue_ref(this: *mut Self, __args: *const JsonValue) -> *mut JsonValue {
        rt::local!(v, __Cr___split_buffer_03b59<JsonValue>);
        __Cr___split_buffer_03b59::<JsonValue>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_9c88::end(v as *mut __split_buffer_size_layout_9c88);
        allocator_traits::<allocator<JsonValue>>::construct_JsonValue_JsonValue_ref_0(
            *__Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_9c88::__set_sentinel(v as *mut __split_buffer_size_layout_9c88, end);
        __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__relocate___split_buffer_JsonValue_8b83_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_bc168(this: *mut Self) -> *mut JsonValue {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<JsonValue>>::construct_JsonValue_0(
                *__Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__end_ptr(&raw mut (*this).__layout_),
            );
            __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_cf5db(this);
        }
        __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_JsonValue_ref(this: *mut Self, __args: *const JsonValue) -> *mut JsonValue {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<JsonValue>>::construct_JsonValue_JsonValue_ref_0(
                *__Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_JsonValue_ref(this, __args);
        }
        __Cr___vector_layout_JsonValue_allocator_JsonValue_2dbfa::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_OptionsBag {
    #[inline]
    pub unsafe fn __Cr_dtor_2ab93(this: *mut Self) {
        vector_OptionsBag___destroy_vector::__Cr_call_3d7f7(&mut vector_OptionsBag___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_OptionsBag_ref(this: *mut Self, __x: *mut OptionsBag) {
        Self::emplace_back_OptionsBag(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_8da21(this: *mut Self) {
        Self::__base_destruct_at_end_OptionsBag_ptr(
            this,
            __vector_layout_OptionsBag_allocator_OptionsBag::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_OptionsBag_ptr(this: *mut Self, __new_last: *mut OptionsBag) {
        let mut soon_to_be_end = __vector_layout_OptionsBag_allocator_OptionsBag::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<OptionsBag>>::destroy_OptionsBag_0(
                *__vector_layout_OptionsBag_allocator_OptionsBag::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_OptionsBag_allocator_OptionsBag::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_OptionsBag(this: *mut Self, __args: *mut OptionsBag) -> *mut OptionsBag {
        rt::local!(v, __Cr___split_buffer_03b59<OptionsBag>);
        __Cr___split_buffer_03b59::<OptionsBag>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_OptionsBag_allocator_OptionsBag::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_dd37::end(v as *mut __split_buffer_size_layout_dd37);
        allocator_traits::<allocator<OptionsBag>>::construct_OptionsBag_OptionsBag_0(
            *__vector_layout_OptionsBag_allocator_OptionsBag::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_dd37::__set_sentinel(v as *mut __split_buffer_size_layout_dd37, end);
        __vector_layout_OptionsBag_allocator_OptionsBag::__relocate___split_buffer_OptionsBag_a354_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_OptionsBag(this: *mut Self, __args: *mut OptionsBag) -> *mut OptionsBag {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<OptionsBag>>::construct_OptionsBag_OptionsBag_0(
                *__vector_layout_OptionsBag_allocator_OptionsBag::__alloc(&raw mut (*this).__layout_),
                __vector_layout_OptionsBag_allocator_OptionsBag::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_OptionsBag_allocator_OptionsBag::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_OptionsBag(this, __args);
        }
        __vector_layout_OptionsBag_allocator_OptionsBag::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_WasmSignature {
    #[inline]
    pub unsafe fn __Cr_dtor_df394(this: *mut Self) {
        vector_WasmSignature___destroy_vector::__Cr_call_8d240(&mut vector_WasmSignature___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_WasmSignature_ref(this: *mut Self, __x: *const WasmSignature) {
        Self::emplace_back_WasmSignature_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_80cb5(this: *mut Self) {
        Self::__base_destruct_at_end_WasmSignature_ptr(
            this,
            __vector_layout_WasmSignature_46ea::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_WasmSignature_ptr(this: *mut Self, __new_last: *mut WasmSignature) {
        let mut soon_to_be_end = __vector_layout_WasmSignature_46ea::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<WasmSignature>>::destroy_WasmSignature_0(
                *__vector_layout_WasmSignature_46ea::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_WasmSignature_46ea::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_WasmSignature_ref(
        this: *mut Self,
        __args: *const WasmSignature,
    ) -> *mut WasmSignature {
        rt::local!(v, __Cr___split_buffer_03b59<WasmSignature>);
        __Cr___split_buffer_03b59::<WasmSignature>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_WasmSignature_46ea::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_66af::end(v as *mut __split_buffer_size_layout_66af);
        allocator_traits::<allocator<WasmSignature>>::construct_WasmSignature_70bd(
            *__vector_layout_WasmSignature_46ea::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_66af::__set_sentinel(v as *mut __split_buffer_size_layout_66af, end);
        __vector_layout_WasmSignature_46ea::__relocate___split_buffer_WasmSignature_24fb_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_WasmSignature_ref(this: *mut Self, __args: *const WasmSignature) -> *mut WasmSignature {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmSignature>>::construct_WasmSignature_70bd(
                *__vector_layout_WasmSignature_46ea::__alloc(&raw mut (*this).__layout_),
                __vector_layout_WasmSignature_46ea::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_WasmSignature_46ea::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_WasmSignature_ref(this, __args);
        }
        __vector_layout_WasmSignature_46ea::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_pair_string_JsonValue_da383 {
    #[inline]
    pub unsafe fn __Cr_dtor_3b9a2(this: *mut Self) {
        __Cr_vector_pair_string_JsonValue___destroy_vector_7cb11::__Cr_call_5b5ba(
            &mut __Cr_vector_pair_string_JsonValue___destroy_vector_7cb11::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_pair_string_JsonValue_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_d615::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<pair_string_JsonValue>>::select_on_container_copy_construction(
                *__vector_layout_d615::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_68b6(
            this,
            __vector_layout_d615::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_d615::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_pair_string_JsonValue_ref_e4828(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_pair_string_JsonValue_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn assign_de08(
        this: *mut Self,
        __first: *const pair_string_JsonValue,
        __last: *const pair_string_JsonValue,
    ) {
        Self::__assign_with_size_4369(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<pair_string_JsonValue>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_e75bc(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_pair_string_JsonValue_ptr_a321e(
            this,
            __vector_layout_d615::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_68b6(
        this: *mut Self,
        __first: *const pair_string_JsonValue,
        __last: *const pair_string_JsonValue,
        __n: usize,
    ) {
        let mut guard =
            rt::room!(__exception_guard_noexceptions<__Cr_vector_pair_string_JsonValue___destroy_vector_7cb11>);
        __Cr___make_exception_guard_T_135_366b1::<__Cr_vector_pair_string_JsonValue___destroy_vector_7cb11>(
            &raw mut guard,
            __Cr_vector_pair_string_JsonValue___destroy_vector_7cb11::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_6a74(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<__Cr_vector_pair_string_JsonValue___destroy_vector_7cb11>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_string_JsonValue_ptr(this: *mut Self, __new_last: *mut pair_string_JsonValue) {
        Self::__Cr___base_destruct_at_end_pair_string_JsonValue_ptr_a321e(this, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_pair_string_JsonValue_ptr_a321e(
        this: *mut Self,
        __new_last: *mut pair_string_JsonValue,
    ) {
        let mut soon_to_be_end = __vector_layout_d615::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_string_JsonValue>>::destroy_pair_string_JsonValue_0(
                *__vector_layout_d615::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_d615::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_c35ac(this: *mut Self) {
        if !__vector_layout_d615::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_e75bc(this);
            allocator_traits::<allocator<pair_string_JsonValue>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_d615::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d615::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_d615::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_6a74(
        this: *mut Self,
        __first: *const pair_string_JsonValue,
        __last: *const pair_string_JsonValue,
        __n: usize,
    ) {
        let mut tx = vector_pair_string_JsonValue__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_d9af(
            __vector_layout_d615::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_pair_string_JsonValue_ref(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_c35ac(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_d615::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_pair_string_JsonValue_ref_a8d05(
        this: *mut Self,
        __x: *const Self,
    ) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_de08(
                this,
                __vector_layout_d615::__begin_ptr_const(&raw const (*__x).__layout_),
                __vector_layout_d615::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __assign_with_size_4369(
        this: *mut Self,
        __first: *const pair_string_JsonValue,
        __last: *const pair_string_JsonValue,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_ac96(
                    __first,
                    size as isize,
                    __vector_layout_d615::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_6a74(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m =
                    __copy_aaaa(__first, __last, __vector_layout_d615::__begin_ptr(&raw mut (*this).__layout_)).__out_;
                Self::__destruct_at_end_pair_string_JsonValue_ptr(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_c35ac(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__construct_at_end_6a74(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_JsonValue(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut JsonValue,
    ) -> *mut pair_string_JsonValue {
        rt::local!(v, __Cr___split_buffer_03b59<pair_string_JsonValue>);
        __Cr___split_buffer_03b59::<pair_string_JsonValue>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d615::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b612::end(v as *mut __split_buffer_size_layout_b612);
        allocator_traits::<allocator<pair_string_JsonValue>>::construct_1e53(
            *__vector_layout_d615::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_b612::__set_sentinel(v as *mut __split_buffer_size_layout_b612, end);
        __vector_layout_d615::__relocate___split_buffer_c3e2_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_JsonValue(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut JsonValue,
    ) -> *mut pair_string_JsonValue {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_string_JsonValue>>::construct_1e53(
                *__vector_layout_d615::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d615::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_d615::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_JsonValue(this, __args, __args_2);
        }
        __vector_layout_d615::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_unique_ptr_Generator {
    #[inline]
    pub unsafe fn __Cr_dtor_c92d6(this: *mut Self) {
        vector_unique_ptr_Generator___destroy_vector::__Cr_call_fdbda(
            &mut vector_unique_ptr_Generator___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_038d0(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Generator_ptr(
            this,
            __vector_layout_4da7::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Generator_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Generator,
    ) {
        let mut soon_to_be_end = __vector_layout_4da7::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Generator>>::destroy_unique_ptr_Generator_0(
                *__vector_layout_4da7::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_4da7::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Mutator {
    #[inline]
    pub unsafe fn __Cr_dtor_ff072(this: *mut Self) {
        vector_unique_ptr_Mutator___destroy_vector::__Cr_call_f5062(
            &mut vector_unique_ptr_Mutator___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_65ad4(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Mutator_ptr(
            this,
            __vector_layout_7e36::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Mutator_ptr(this: *mut Self, __new_last: *mut unique_ptr_Mutator) {
        let mut soon_to_be_end = __vector_layout_7e36::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Mutator>>::destroy_unique_ptr_Mutator_0(
                *__vector_layout_7e36::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_7e36::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Reducer {
    #[inline]
    pub unsafe fn __Cr_dtor_8eda8(this: *mut Self) {
        vector_unique_ptr_Reducer___destroy_vector::__Cr_call_b3bdb(
            &mut vector_unique_ptr_Reducer___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_8d0f3(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Reducer_ptr(
            this,
            __vector_layout_8281::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Reducer_ptr(this: *mut Self, __new_last: *mut unique_ptr_Reducer) {
        let mut soon_to_be_end = __vector_layout_8281::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Reducer>>::destroy_unique_ptr_Reducer_0(
                *__vector_layout_8281::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_8281::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Worker {
    #[inline]
    pub unsafe fn __Cr_dtor_820da(this: *mut Self) {
        vector_unique_ptr_Worker___destroy_vector::__Cr_call_65d5a(
            &mut vector_unique_ptr_Worker___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_2f074(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Worker_ptr(
            this,
            __vector_layout_0178::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Worker_ptr(this: *mut Self, __new_last: *mut unique_ptr_Worker) {
        let mut soon_to_be_end = __vector_layout_0178::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Worker>>::destroy_unique_ptr_Worker_0(
                *__vector_layout_0178::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0178::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_pair_string_string {
    #[inline]
    pub unsafe fn ctor_vector_pair_string_string_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_3c0c::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<pair_const_string_const_string>,
        >::select_on_container_copy_construction(
            *__vector_layout_3c0c::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_13ec(
            this,
            __vector_layout_3c0c::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_3c0c::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_pair_string_string_ref_781a2(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_pair_string_string_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn assign_const_pair_string_string_ptr_0(
        this: *mut Self,
        __first: *const pair_const_string_const_string,
        __last: *const pair_const_string_const_string,
    ) {
        Self::__assign_with_size_0f94(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<pair_const_string_const_string>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn __Cr_push_back_pair_string_string_ref_7cf50(
        this: *mut Self,
        __x: *const pair_const_string_const_string,
    ) {
        Self::emplace_back_pair_string_string_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_string_string_ptr(
        this: *mut Self,
        __new_last: *mut pair_const_string_const_string,
    ) {
        Self::__Cr___base_destruct_at_end_pair_string_string_ptr_3cf9f(this, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_d9df7(this: *mut Self) {
        if !__vector_layout_3c0c::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_114c9(this);
            allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_3c0c::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_vector_pair_string_string_ref(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_d9df7(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_3c0c::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_pair_string_string_ref_bbaa3(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_const_pair_string_string_ptr_0(
                this,
                __vector_layout_3c0c::__begin_ptr_const(&raw const (*__x).__layout_),
                __vector_layout_3c0c::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __assign_with_size_0f94(
        this: *mut Self,
        __first: *const pair_const_string_const_string,
        __last: *const pair_const_string_const_string,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_1da7(
                    __first,
                    size as isize,
                    __vector_layout_3c0c::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_2e99(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m =
                    __copy_018e(__first, __last, __vector_layout_3c0c::__begin_ptr(&raw mut (*this).__layout_)).__out_;
                Self::__destruct_at_end_pair_string_string_ptr(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_d9df7(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__construct_at_end_2e99(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_i8_array_ref_string_ref_i8_array_ref_string_ref_1060_d327f(
        this: *mut Self,
        __args: *const [i8; 7],
        __args_2: *const basic_string<i8>,
    ) -> *mut pair_const_string_const_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_const_string>);
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a64d::end(v as *mut __split_buffer_size_layout_a64d);
        allocator_traits::<allocator<pair_const_string_const_string>>::construct_478f(
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_a64d::__set_sentinel(v as *mut __split_buffer_size_layout_a64d, end);
        __vector_layout_3c0c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_const_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_i8_array_ref_string_ref_i8_array_ref_string_ref_1060_4dc5b(
        this: *mut Self,
        __args: *const [i8; 9],
        __args_2: *mut basic_string<i8>,
    ) -> *mut pair_const_string_const_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_const_string>);
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a64d::end(v as *mut __split_buffer_size_layout_a64d);
        allocator_traits::<allocator<pair_const_string_const_string>>::construct_81fb(
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_a64d::__set_sentinel(v as *mut __split_buffer_size_layout_a64d, end);
        __vector_layout_3c0c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_const_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8_ptr_ref_i8_ptr_ref(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *const i8,
    ) -> *mut pair_const_string_const_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_const_string>);
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a64d::end(v as *mut __split_buffer_size_layout_a64d);
        allocator_traits::<allocator<pair_const_string_const_string>>::construct_bf7b(
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_a64d::__set_sentinel(v as *mut __split_buffer_size_layout_a64d, end);
        __vector_layout_3c0c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_const_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pair_string_string_ref(
        this: *mut Self,
        __args: *const pair_const_string_const_string,
    ) -> *mut pair_const_string_const_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_const_string>);
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a64d::end(v as *mut __split_buffer_size_layout_a64d);
        allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_construct_T_T_T_361_57261(
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a64d::__set_sentinel(v as *mut __split_buffer_size_layout_a64d, end);
        __vector_layout_3c0c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_const_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_ref_string_ref(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> *mut pair_const_string_const_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_const_string>);
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a64d::end(v as *mut __split_buffer_size_layout_a64d);
        allocator_traits::<allocator<pair_const_string_const_string>>::construct_5d00(
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_a64d::__set_sentinel(v as *mut __split_buffer_size_layout_a64d, end);
        __vector_layout_3c0c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_const_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_ref_string(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> *mut pair_const_string_const_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_const_string>);
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a64d::end(v as *mut __split_buffer_size_layout_a64d);
        allocator_traits::<allocator<pair_const_string_const_string>>::construct_9085(
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_a64d::__set_sentinel(v as *mut __split_buffer_size_layout_a64d, end);
        __vector_layout_3c0c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_const_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> *mut pair_const_string_const_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_const_string>);
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a64d::end(v as *mut __split_buffer_size_layout_a64d);
        allocator_traits::<allocator<pair_const_string_const_string>>::construct_T_T_string_ref_string_ref_361(
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_a64d::__set_sentinel(v as *mut __split_buffer_size_layout_a64d, end);
        __vector_layout_3c0c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_const_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_i8_array_ref_string_ref_i8_array_ref_string_ref_1091_d28a5(
        this: *mut Self,
        __args: *const [i8; 7],
        __args_2: *const basic_string<i8>,
    ) -> *mut pair_const_string_const_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_const_string>>::construct_478f(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_3c0c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_i8_array_ref_string_ref_i8_array_ref_string_ref_1060_d327f(
                this, __args, __args_2,
            );
        }
        __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_i8_array_ref_string_ref_i8_array_ref_string_ref_1091_e1ee8(
        this: *mut Self,
        __args: *const [i8; 9],
        __args_2: *mut basic_string<i8>,
    ) -> *mut pair_const_string_const_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_const_string>>::construct_81fb(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_3c0c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_i8_array_ref_string_ref_i8_array_ref_string_ref_1060_4dc5b(
                this, __args, __args_2,
            );
        }
        __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_i8_ptr_ref_i8_ptr_ref(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *const i8,
    ) -> *mut pair_const_string_const_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_const_string>>::construct_bf7b(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                __args_2,
            );
            __vector_layout_3c0c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i8_ptr_ref_i8_ptr_ref(this, __args, __args_2);
        }
        __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_pair_string_string_ref(
        this: *mut Self,
        __args: *const pair_const_string_const_string,
    ) -> *mut pair_const_string_const_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_construct_T_T_T_361_57261(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_3c0c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_pair_string_string_ref(this, __args);
        }
        __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_string_ref_string_ref(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> *mut pair_const_string_const_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_const_string>>::construct_5d00(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_3c0c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_ref_string_ref(this, __args, __args_2);
        }
        __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_string_ref_string(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> *mut pair_const_string_const_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_const_string>>::construct_9085(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_3c0c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_ref_string(this, __args, __args_2);
        }
        __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_string_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> *mut pair_const_string_const_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_const_string>>::construct_T_T_string_ref_string_ref_361(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_3c0c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_string(this, __args, __args_2);
        }
        __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_NativeFunction {
    #[inline]
    pub unsafe fn op_assign_initializer_list_NativeFunction(
        this: *mut Self,
        __il: initializer_list<NativeFunction>,
    ) -> *mut Self {
        Self::__Cr_assign_T_T_319_6b069::<21>(this, __il.begin(), __il.end());
        this
    }
}

impl vector_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn insert___wrap_iter_const_usize_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const usize>,
        __x: *const usize,
    ) -> __wrap_iter<*mut usize> {
        Self::emplace_usize_ref(this, __position, __x)
    }

    #[inline]
    pub unsafe fn emplace_usize_ref(
        this: *mut Self,
        __position: __wrap_iter<*const usize>,
        __args: *const usize,
    ) -> __wrap_iter<*mut usize> {
        let mut p =
            __vector_layout_0051::__begin_ptr(&raw mut (*this).__layout_)
                .offset(__Cr_op_sub_T_T_218_e6543::<usize>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_0051::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_T_473_4fa8d(this, __args);
            } else {
                rt::local!(tmp, __temp_value<usize>);
                __temp_value::<usize>::__Cr_ctor_T_T_47_f69df(
                    tmp,
                    __vector_layout_0051::__alloc(&raw mut (*this).__layout_),
                    *__args,
                );
                Self::__Cr___move_range_T_T_T_0aa4f(this, p, end, p.add(1));
                *p = *__temp_value::<usize>::get(tmp);
            }
        } else {
            rt::local!(v, __split_buffer_usize_3b9e);
            __split_buffer_usize_3b9e::__Cr_ctor_usize_usize_allocator_usize_ref_0f961(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_0051::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __split_buffer_usize_3b9e::emplace_back_usize_ref(v, __args);
            p = __vector_layout_0051::__Cr___relocate_with_pivot_T_T_a74f3::<__split_buffer_usize_3b9e>(
                &raw mut (*this).__layout_,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_Variable {
    #[inline]
    pub unsafe fn insert___wrap_iter_const_Variable_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const Variable>,
        __x: *mut Variable,
    ) -> __wrap_iter<*mut Variable> {
        Self::emplace_Variable(this, __position, __x)
    }

    #[inline]
    pub unsafe fn emplace_Variable(
        this: *mut Self,
        __position: __wrap_iter<*const Variable>,
        __args: *mut Variable,
    ) -> __wrap_iter<*mut Variable> {
        let mut p = __vector_layout_Variable_allocator_Variable::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<Variable>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_Variable_allocator_Variable::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_T_473_cd45f(this, __args);
            } else {
                rt::local!(tmp, __temp_value<Variable>);
                __temp_value::<Variable>::__Cr_ctor_T_T_47_c7ae1(
                    tmp,
                    __vector_layout_Variable_allocator_Variable::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                Self::__Cr___move_range_T_T_T_7e4a7::<33>(this, p, end, p.add(1));
                Variable::op_assign(p, __temp_value::<Variable>::get(tmp));
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<Variable>);
            __Cr___split_buffer_03b59::<Variable>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_Variable_allocator_Variable::__begin_ptr(&raw mut (*this).__layout_))
                    as usize,
                *__vector_layout_Variable_allocator_Variable::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<Variable>::__Cr_emplace_back_T_943_f74d5::<33>(v, __args);
            p = __vector_layout_Variable_allocator_Variable::__Cr___relocate_with_pivot_T_T_a74f3::<
                __Cr___split_buffer_03b59<Variable>,
            >(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for vector_const_Component_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_Component_ptr__ConstructTransaction) {
        vector_const_Component_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_const_Tunable_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_Tunable_ptr__ConstructTransaction) {
        vector_const_Tunable_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_FakeComponent_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FakeComponent_ptr__ConstructTransaction) {
        vector_FakeComponent_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_FileResult__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FileResult__ConstructTransaction) {
        vector_FileResult__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Param__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Param__ConstructTransaction) {
        vector_Param__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Rule__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Rule__ConstructTransaction) {
        vector_Rule__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_AmplifyStrategyInfo__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_AmplifyStrategyInfo__ConstructTransaction) {
        vector_AmplifyStrategyInfo__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ApiGenerator__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ApiGenerator__ConstructTransaction) {
        vector_ApiGenerator__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ArgSpec__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ArgSpec__ConstructTransaction) {
        vector_ArgSpec__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BuiltinFunction__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BuiltinFunction__ConstructTransaction) {
        vector_BuiltinFunction__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BuiltinGlobal__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BuiltinGlobal__ConstructTransaction) {
        vector_BuiltinGlobal__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BuiltinType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BuiltinType__ConstructTransaction) {
        vector_BuiltinType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Generator_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Generator_ptr__ConstructTransaction) {
        vector_Generator_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_JsonValue__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_JsonValue__ConstructTransaction) {
        vector_JsonValue__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_KnownKey__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_KnownKey__ConstructTransaction) {
        vector_KnownKey__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Mutator_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Mutator_ptr__ConstructTransaction) {
        vector_Mutator_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_NativeFunction__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_NativeFunction__ConstructTransaction) {
        vector_NativeFunction__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_OptionKey__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_OptionKey__ConstructTransaction) {
        vector_OptionKey__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ParamSpec__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ParamSpec__ConstructTransaction) {
        vector_ParamSpec__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_PrivateName__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PrivateName__ConstructTransaction) {
        vector_PrivateName__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ShapesGenerator__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ShapesGenerator__ConstructTransaction) {
        vector_ShapesGenerator__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Variable__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Variable__ConstructTransaction) {
        vector_Variable__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Binding_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Binding_ptr__ConstructTransaction) {
        vector_Binding_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Expression_ptr__ConstructTransaction_07be1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Expression_ptr__ConstructTransaction_07be1) {
        __Cr_vector_Expression_ptr__ConstructTransaction_07be1::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Node_ptr__ConstructTransaction_a1ced {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Node_ptr__ConstructTransaction_a1ced) {
        __Cr_vector_Node_ptr__ConstructTransaction_a1ced::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Scope_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Scope_ptr__ConstructTransaction) {
        vector_Scope_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Statement_ptr__ConstructTransaction_43784 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Statement_ptr__ConstructTransaction_43784) {
        __Cr_vector_Statement_ptr__ConstructTransaction_43784::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_SwitchCase_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SwitchCase_ptr__ConstructTransaction) {
        vector_SwitchCase_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TemplateElement_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TemplateElement_ptr__ConstructTransaction) {
        vector_TemplateElement_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_VariableDeclarator_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_VariableDeclarator_ptr__ConstructTransaction) {
        vector_VariableDeclarator_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_string_JsonValue__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_JsonValue__ConstructTransaction) {
        vector_pair_string_JsonValue__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_string_view_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_view_i32__ConstructTransaction) {
        vector_pair_string_view_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_string_view_string_view__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_view_string_view__ConstructTransaction) {
        vector_pair_string_view_string_view__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_u32_f64__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_u32_f64__ConstructTransaction) {
        vector_pair_u32_f64__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ProgramPtr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ProgramPtr__ConstructTransaction) {
        vector_ProgramPtr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl vector_thread {
    #[inline]
    pub unsafe fn __Cr_reserve_usize_0bfd4(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<thread>);
            __Cr___split_buffer_03b59::<thread>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_thread_allocator_thread::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_thread_allocator_thread::__relocate___split_buffer_thread_2c8b_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Lambda(this: *mut Self, __args: *mut Harness_Run_Lambda) -> *mut thread {
        rt::local!(v, __Cr___split_buffer_03b59<thread>);
        __Cr___split_buffer_03b59::<thread>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_thread_allocator_thread::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b7b8::end(v as *mut __split_buffer_size_layout_b7b8);
        allocator_traits::<allocator<thread>>::construct_thread_Lambda_0(
            *__vector_layout_thread_allocator_thread::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_b7b8::__set_sentinel(v as *mut __split_buffer_size_layout_b7b8, end);
        __vector_layout_thread_allocator_thread::__relocate___split_buffer_thread_2c8b_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Lambda(this: *mut Self, __args: *mut Harness_Run_Lambda) -> *mut thread {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<thread>>::construct_thread_Lambda_0(
                *__vector_layout_thread_allocator_thread::__alloc(&raw mut (*this).__layout_),
                __vector_layout_thread_allocator_thread::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_thread_allocator_thread::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Lambda(this, __args);
        }
        __vector_layout_thread_allocator_thread::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_string_f64 {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_ref_f64_ref(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *const f64,
    ) -> *mut pair_const_string_f64 {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_f64>);
        __Cr___split_buffer_03b59::<pair_const_string_f64>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3bb9::end(v as *mut __split_buffer_size_layout_3bb9);
        allocator_traits::<allocator<pair_const_string_f64>>::__Cr_construct_T_T_string_ref_T_361_4d685::<f64>(
            *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_3bb9::__set_sentinel(v as *mut __split_buffer_size_layout_3bb9, end);
        __vector_layout_pair_string_f64_63a3::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_f64>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_ref_f64(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut f64,
    ) -> *mut pair_const_string_f64 {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_f64>);
        __Cr___split_buffer_03b59::<pair_const_string_f64>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3bb9::end(v as *mut __split_buffer_size_layout_3bb9);
        allocator_traits::<allocator<pair_const_string_f64>>::__Cr_construct_T_T_string_ref_T_361_fb2d9::<f64>(
            *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_3bb9::__set_sentinel(v as *mut __split_buffer_size_layout_3bb9, end);
        __vector_layout_pair_string_f64_63a3::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_f64>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_ref_f64_ref(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *const f64,
    ) -> *mut pair_const_string_f64 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_f64>>::__Cr_construct_T_T_string_ref_T_361_4d685::<f64>(
                *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
                __vector_layout_pair_string_f64_63a3::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_pair_string_f64_63a3::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_ref_f64_ref(this, __args, __args_2);
        }
        __vector_layout_pair_string_f64_63a3::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_string_ref_f64(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut f64,
    ) -> *mut pair_const_string_f64 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_f64>>::__Cr_construct_T_T_string_ref_T_361_fb2d9::<f64>(
                *__vector_layout_pair_string_f64_63a3::__alloc(&raw mut (*this).__layout_),
                __vector_layout_pair_string_f64_63a3::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_pair_string_f64_63a3::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_ref_f64(this, __args, __args_2);
        }
        __vector_layout_pair_string_f64_63a3::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_string_view {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_i8_ptr_ref_i8_ptr_ref_1060_a26d5(
        this: *mut Self,
        __args: *const i8,
    ) -> *mut basic_string_view<i8, char_traits_i8> {
        rt::local!(v, __split_buffer_string_view_d355);
        __split_buffer_string_view_d355::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_view_eb05::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_e771_0e771::end(v as *mut __Cr___split_buffer_size_layout_e771_0e771);
        allocator_traits::<allocator_string_view>::construct_string_view_i8_ptr_ref_0(
            *__vector_layout_string_view_eb05::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_e771_0e771::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_e771_0e771,
            end,
        );
        __vector_layout_string_view_eb05::__Cr___relocate_T_1d32f::<__split_buffer_string_view_d355>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_i8_ptr_ref_i8_ptr_ref_1091_ae7ba(
        this: *mut Self,
        __args: *const i8,
    ) -> *mut basic_string_view<i8, char_traits_i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_string_view>::construct_string_view_i8_ptr_ref_0(
                *__vector_layout_string_view_eb05::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_view_eb05::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_string_view_eb05::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_i8_ptr_ref_i8_ptr_ref_1060_a26d5(this, __args);
        }
        __vector_layout_string_view_eb05::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_vector_Statement_ptr {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_vector_Statement_ptr_ref(
        this: *mut Self,
        __args: *mut __Cr_vector_Statement_ptr_35b77,
    ) -> *mut __Cr_vector_Statement_ptr_35b77 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_vector_Statement_ptr_35b77>);
        __Cr___split_buffer_03b59::<__Cr_vector_Statement_ptr_35b77>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_81c2::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5900::end(v as *mut __split_buffer_size_layout_5900);
        allocator_traits::<allocator<__Cr_vector_Statement_ptr_35b77>>::construct_5d48(
            *__vector_layout_81c2::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5900::__set_sentinel(v as *mut __split_buffer_size_layout_5900, end);
        __vector_layout_81c2::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_vector_Statement_ptr_35b77>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_vector_Statement_ptr_ref(
        this: *mut Self,
        __args: *mut __Cr_vector_Statement_ptr_35b77,
    ) -> *mut __Cr_vector_Statement_ptr_35b77 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_vector_Statement_ptr_35b77>>::construct_5d48(
                *__vector_layout_81c2::__alloc(&raw mut (*this).__layout_),
                __vector_layout_81c2::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_81c2::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_vector_Statement_ptr_ref(this, __args);
        }
        __vector_layout_81c2::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_JsType {
    #[inline]
    pub unsafe fn resize_u8_ref(this: *mut Self, __new_size: usize, __x: *const u8) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_T_8a4e3(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__construct_at_end_usize_T(
                    v,
                    __new_size.wrapping_sub(current_size),
                    __x,
                );
                __vector_layout_JsType_allocator_JsType::__Cr___relocate_T_9f4ef::<__Cr___split_buffer_03b59<u8>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

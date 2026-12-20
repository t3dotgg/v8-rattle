//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_Global_Object};
use crate::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_size_layout_71aa, __split_buffer_size_layout_9ff2,
    __split_buffer_size_layout_ccc5, __split_buffer_size_layout_f782,
};
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__vector::layout::{
    __vector_layout_1010, __vector_layout_28da, __vector_layout_4b69, __vector_layout_4c18,
    __vector_layout_Global_Object_2e10, __vector_layout_ScriptData_allocator_ScriptData,
    __vector_layout_SymbolVectorElem_3c05, __vector_layout_b097, __vector_layout_f4aa,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Node_ptr_71f02, __Cr_vector_Node_ptr__ConstructTransaction_5d2b7, vector_4d61,
    vector_4d61__ConstructTransaction, vector_4d61___destroy_vector, vector_CodeEntry_ptr__ConstructTransaction,
    vector_ContextId, vector_DynamicScriptCompiledEvent, vector_DynamicScriptCompiledEvent___destroy_vector,
    vector_Global_ArrayBuffer, vector_Global_Object, vector_JoinableThread_ptr, vector_PersistentScriptData,
    vector_PersistentScriptData___destroy_vector, vector_ScriptData, vector_ScriptData__ConstructTransaction,
    vector_ScriptData___destroy_vector, vector_ScriptIdAndContext, vector_ScriptIdAndContext__ConstructTransaction,
    vector_ScriptIdAndContext___destroy_vector, vector_SymbolVectorElem, vector_SymbolVectorElem___destroy_vector,
    vector_const_RegisterThreadedTest_ptr, vector_pair_const_UseCounterFeature_i32, vector_unique_ptr_ApiTestFuzzer,
    vector_unique_ptr_ApiTestFuzzer___destroy_vector, vector_unique_ptr_MockTraceObject,
    vector_unique_ptr_MockTraceObject___destroy_vector,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::test_::cctest::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_copy_a4ca;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;

impl rt::Destroy for vector_4d61 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_4d61) { vector_4d61::__Cr_dtor_93258(this) }
}

impl rt::Destroy for vector_DynamicScriptCompiledEvent {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DynamicScriptCompiledEvent) {
        vector_DynamicScriptCompiledEvent::__Cr_dtor_5fdef(this)
    }
}

impl rt::Destroy for vector_PersistentScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PersistentScriptData) { vector_PersistentScriptData::__Cr_dtor_4f160(this) }
}

impl rt::Destroy for vector_const_RegisterThreadedTest_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_RegisterThreadedTest_ptr) {
        vector_const_RegisterThreadedTest_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_pair_const_UseCounterFeature_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_const_UseCounterFeature_i32) {
        vector_pair_const_UseCounterFeature_i32::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_unique_ptr_ApiTestFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_ApiTestFuzzer) {
        vector_unique_ptr_ApiTestFuzzer::__Cr_dtor_51123(this)
    }
}

impl rt::Destroy for __Cr_vector_Node_ptr_71f02 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Node_ptr_71f02) { __Cr_vector_Node_ptr_71f02::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Global_ArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_ArrayBuffer) { vector_Global_ArrayBuffer::__Cr_dtor_797b5(this) }
}

impl rt::Destroy for vector_ScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ScriptData) { vector_ScriptData::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ScriptIdAndContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ScriptIdAndContext) { vector_ScriptIdAndContext::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_SymbolVectorElem {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SymbolVectorElem) { vector_SymbolVectorElem::__Cr_dtor_54867(this) }
}

impl rt::Destroy for vector_JoinableThread_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_JoinableThread_ptr) { vector_JoinableThread_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ContextId {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ContextId) { vector_ContextId::__Cr_dtor_6810b(this) }
}

impl vector_ScriptData {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_e1788(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_ScriptData_allocator_ScriptData::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_ScriptData___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_ScriptData___destroy_vector>(
            &raw mut guard,
            vector_ScriptData___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_562cd(this, __n);
        }
        __exception_guard_noexceptions::<vector_ScriptData___destroy_vector>::__complete(&raw mut guard);
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_562cd(this: *mut Self, __n: usize) {
        let mut tx = vector_ScriptData__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const StackTrace_ScriptData != new_end {
            allocator_traits::<allocator<StackTrace_ScriptData>>::construct_ScriptData_0(
                *__vector_layout_ScriptData_allocator_ScriptData::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_f7b32(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_4c18::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_ScriptIdAndContext___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_ScriptIdAndContext___destroy_vector>(
            &raw mut guard,
            vector_ScriptIdAndContext___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_f543d(this, __n);
        }
        __exception_guard_noexceptions::<vector_ScriptIdAndContext___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_f543d(this: *mut Self, __n: usize) {
        let mut tx = vector_ScriptIdAndContext__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const StackTrace_ScriptIdAndContext != new_end {
            allocator_traits::<allocator<StackTrace_ScriptIdAndContext>>::construct_ScriptIdAndContext_0(
                *__vector_layout_4c18::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_4d61___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3d1bd(this: *mut Self) {
        if !__vector_layout_1010::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_4d61::__Cr_clear_9cbc2((*this).__vec_);
            allocator_traits::<allocator<DefineNamedOwnICInterceptorConfig>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_1010::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_1010::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_4d61::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_DynamicScriptCompiledEvent___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_61c6a(this: *mut Self) {
        if !__vector_layout_f4aa::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_DynamicScriptCompiledEvent::__Cr_clear_69f29((*this).__vec_);
            allocator_traits::<allocator<DynamicScriptCompiledEvent>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_f4aa::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f4aa::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_DynamicScriptCompiledEvent::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PersistentScriptData___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_7d6ae(this: *mut Self) {
        if !__vector_layout_b097::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_PersistentScriptData::__Cr_clear_49324((*this).__vec_);
            allocator_traits::<allocator<PersistentScriptData>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_b097::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b097::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PersistentScriptData::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_MockTraceObject___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9a25e(this: *mut Self) {
        if !__vector_layout_4b69::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_MockTraceObject::__Cr_clear_9e089((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_MockTraceObject>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_4b69::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4b69::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_MockTraceObject::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_ApiTestFuzzer___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_a6da0(this: *mut Self) {
        if !__vector_layout_28da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_ApiTestFuzzer::__Cr_clear_896df((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_ApiTestFuzzer>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_28da::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_28da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_ApiTestFuzzer::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_SymbolVectorElem___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_d4cb6(this: *mut Self) {
        if !__vector_layout_SymbolVectorElem_3c05::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_SymbolVectorElem::__Cr_clear_01311((*this).__vec_);
            allocator_traits::<allocator<RegexParser_SymbolVectorElem>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_SymbolVectorElem_3c05::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_SymbolVectorElem_3c05::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_SymbolVectorElem::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn __Cr_dtor_93258(this: *mut Self) {
        vector_4d61___destroy_vector::__Cr_call_3d1bd(&mut vector_4d61___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_e826(
        this: *mut Self,
        __il: initializer_list<DefineNamedOwnICInterceptorConfig>,
    ) {
        (*this).__layout_ = __vector_layout_1010::new();
        Self::__init_with_size_c248(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_9cbc2(this: *mut Self) {
        Self::__base_destruct_at_end_DefineNamedOwnICInterceptorConfig_ptr(
            this,
            __vector_layout_1010::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_c248(
        this: *mut Self,
        __first: *const DefineNamedOwnICInterceptorConfig,
        __last: *const DefineNamedOwnICInterceptorConfig,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_4d61___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_4d61___destroy_vector>(
            &raw mut guard,
            vector_4d61___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_3edf(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_4d61___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_DefineNamedOwnICInterceptorConfig_ptr(
        this: *mut Self,
        __new_last: *mut DefineNamedOwnICInterceptorConfig,
    ) {
        let mut soon_to_be_end = __vector_layout_1010::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DefineNamedOwnICInterceptorConfig>>::destroy_d16c(
                *__vector_layout_1010::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_1010::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_3edf(
        this: *mut Self,
        __first: *const DefineNamedOwnICInterceptorConfig,
        __last: *const DefineNamedOwnICInterceptorConfig,
        __n: usize,
    ) {
        let mut tx = vector_4d61__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_a4ca(
            __vector_layout_1010::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn __Cr_dtor_5fdef(this: *mut Self) {
        vector_DynamicScriptCompiledEvent___destroy_vector::__Cr_call_61c6a(
            &mut vector_DynamicScriptCompiledEvent___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_DynamicScriptCompiledEvent_ref(this: *mut Self, __x: *mut DynamicScriptCompiledEvent) {
        Self::emplace_back_DynamicScriptCompiledEvent(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_69f29(this: *mut Self) {
        Self::__base_destruct_at_end_DynamicScriptCompiledEvent_ptr(
            this,
            __vector_layout_f4aa::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_DynamicScriptCompiledEvent_ptr(
        this: *mut Self,
        __new_last: *mut DynamicScriptCompiledEvent,
    ) {
        let mut soon_to_be_end = __vector_layout_f4aa::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DynamicScriptCompiledEvent>>::destroy_DynamicScriptCompiledEvent_0(
                *__vector_layout_f4aa::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_f4aa::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_DynamicScriptCompiledEvent(
        this: *mut Self,
        __args: *mut DynamicScriptCompiledEvent,
    ) -> *mut DynamicScriptCompiledEvent {
        rt::local!(v, __Cr___split_buffer_03b59<DynamicScriptCompiledEvent>);
        __Cr___split_buffer_03b59::<DynamicScriptCompiledEvent>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f4aa::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_71aa::end(v as *mut __split_buffer_size_layout_71aa);
        allocator_traits::<allocator<DynamicScriptCompiledEvent>>::construct_ecf2(
            *__vector_layout_f4aa::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_71aa::__set_sentinel(v as *mut __split_buffer_size_layout_71aa, end);
        __vector_layout_f4aa::__relocate___split_buffer_2169_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_DynamicScriptCompiledEvent(
        this: *mut Self,
        __args: *mut DynamicScriptCompiledEvent,
    ) -> *mut DynamicScriptCompiledEvent {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DynamicScriptCompiledEvent>>::construct_ecf2(
                *__vector_layout_f4aa::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f4aa::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_f4aa::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_DynamicScriptCompiledEvent(this, __args);
        }
        __vector_layout_f4aa::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn __Cr_dtor_4f160(this: *mut Self) {
        vector_PersistentScriptData___destroy_vector::__Cr_call_7d6ae(
            &mut vector_PersistentScriptData___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_PersistentScriptData_ref(this: *mut Self, __x: *mut PersistentScriptData) {
        Self::emplace_back_PersistentScriptData(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_49324(this: *mut Self) {
        Self::__base_destruct_at_end_PersistentScriptData_ptr(
            this,
            __vector_layout_b097::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_PersistentScriptData_ptr(
        this: *mut Self,
        __new_last: *mut PersistentScriptData,
    ) {
        let mut soon_to_be_end = __vector_layout_b097::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PersistentScriptData>>::destroy_PersistentScriptData_0(
                *__vector_layout_b097::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_b097::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_PersistentScriptData(
        this: *mut Self,
        __args: *mut PersistentScriptData,
    ) -> *mut PersistentScriptData {
        rt::local!(v, __Cr___split_buffer_03b59<PersistentScriptData>);
        __Cr___split_buffer_03b59::<PersistentScriptData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b097::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ccc5::end(v as *mut __split_buffer_size_layout_ccc5);
        allocator_traits::<allocator<PersistentScriptData>>::construct_2897(
            *__vector_layout_b097::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ccc5::__set_sentinel(v as *mut __split_buffer_size_layout_ccc5, end);
        __vector_layout_b097::__relocate___split_buffer_1e7e_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_PersistentScriptData(
        this: *mut Self,
        __args: *mut PersistentScriptData,
    ) -> *mut PersistentScriptData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PersistentScriptData>>::construct_2897(
                *__vector_layout_b097::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b097::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_b097::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_PersistentScriptData(this, __args);
        }
        __vector_layout_b097::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn __Cr_dtor_d069e(this: *mut Self) {
        vector_unique_ptr_MockTraceObject___destroy_vector::__Cr_call_9a25e(
            &mut vector_unique_ptr_MockTraceObject___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_9e089(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_MockTraceObject_ptr(
            this,
            __vector_layout_4b69::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_MockTraceObject_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_MockTraceObject,
    ) {
        let mut soon_to_be_end = __vector_layout_4b69::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_MockTraceObject>>::destroy_unique_ptr_MockTraceObject_0(
                *__vector_layout_4b69::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_4b69::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn __Cr_dtor_51123(this: *mut Self) {
        vector_unique_ptr_ApiTestFuzzer___destroy_vector::__Cr_call_a6da0(
            &mut vector_unique_ptr_ApiTestFuzzer___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_896df(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_ApiTestFuzzer_ptr(
            this,
            __vector_layout_28da::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_ApiTestFuzzer_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ApiTestFuzzer,
    ) {
        let mut soon_to_be_end = __vector_layout_28da::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_ApiTestFuzzer>>::destroy_unique_ptr_ApiTestFuzzer_0(
                *__vector_layout_28da::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_28da::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn __Cr_dtor_54867(this: *mut Self) {
        vector_SymbolVectorElem___destroy_vector::__Cr_call_d4cb6(&mut vector_SymbolVectorElem___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_01311(this: *mut Self) {
        Self::__base_destruct_at_end_SymbolVectorElem_ptr(
            this,
            __vector_layout_SymbolVectorElem_3c05::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_SymbolVectorElem_ptr(
        this: *mut Self,
        __new_last: *mut RegexParser_SymbolVectorElem,
    ) {
        let mut soon_to_be_end = __vector_layout_SymbolVectorElem_3c05::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<RegexParser_SymbolVectorElem>>::destroy_SymbolVectorElem_0(
                *__vector_layout_SymbolVectorElem_3c05::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_SymbolVectorElem_3c05::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_bool_string_ref(
        this: *mut Self,
        __args: *mut bool,
        __args_2: *const basic_string<i8>,
    ) -> *mut RegexParser_SymbolVectorElem {
        rt::local!(v, __Cr___split_buffer_03b59<RegexParser_SymbolVectorElem>);
        __Cr___split_buffer_03b59::<RegexParser_SymbolVectorElem>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_SymbolVectorElem_3c05::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_9ff2::end(v as *mut __split_buffer_size_layout_9ff2);
        allocator_traits::<allocator<RegexParser_SymbolVectorElem>>::construct_SymbolVectorElem_0ed8(
            *__vector_layout_SymbolVectorElem_3c05::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_9ff2::__set_sentinel(v as *mut __split_buffer_size_layout_9ff2, end);
        __vector_layout_SymbolVectorElem_3c05::__relocate___split_buffer_SymbolVectorElem_bf79_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_bool_string_ref(
        this: *mut Self,
        __args: *mut bool,
        __args_2: *const basic_string<i8>,
    ) -> *mut RegexParser_SymbolVectorElem {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<RegexParser_SymbolVectorElem>>::construct_SymbolVectorElem_0ed8(
                *__vector_layout_SymbolVectorElem_3c05::__alloc(&raw mut (*this).__layout_),
                __vector_layout_SymbolVectorElem_3c05::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                __args_2,
            );
            __vector_layout_SymbolVectorElem_3c05::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_bool_string_ref(this, __args, __args_2);
        }
        __vector_layout_SymbolVectorElem_3c05::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl rt::Destroy for vector_4d61__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_4d61__ConstructTransaction) {
        vector_4d61__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Node_ptr__ConstructTransaction_5d2b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Node_ptr__ConstructTransaction_5d2b7) {
        __Cr_vector_Node_ptr__ConstructTransaction_5d2b7::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ScriptData__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ScriptData__ConstructTransaction) {
        vector_ScriptData__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ScriptIdAndContext__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ScriptIdAndContext__ConstructTransaction) {
        vector_ScriptIdAndContext__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_CodeEntry_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CodeEntry_ptr__ConstructTransaction) {
        vector_CodeEntry_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl vector_Global_Object {
    #[inline]
    pub unsafe fn __Cr_reserve_usize_42afa(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<Global<Object>>);
            __Cr___split_buffer_03b59::<Global<Object>>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_Global_Object_2e10::__Cr___relocate_T_bdc1f(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Global_Object(
        this: *mut Self,
        __args: *mut Global<Object>,
    ) -> *mut Global<Object> {
        rt::local!(v, __Cr___split_buffer_03b59<Global<Object>>);
        __Cr___split_buffer_03b59::<Global<Object>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_f782::end(v as *mut __split_buffer_size_layout_f782);
        allocator_traits_allocator_Global_Object::__Cr_construct_T_T_T_361_bebeb(
            *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_f782::__set_sentinel(v as *mut __split_buffer_size_layout_f782, end);
        __vector_layout_Global_Object_2e10::__Cr___relocate_T_bdc1f(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Global_Object(this: *mut Self, __args: *mut Global<Object>) -> *mut Global<Object> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_Global_Object::__Cr_construct_T_T_T_361_bebeb(
                *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Global_Object_2e10::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Global_Object_2e10::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Global_Object(this, __args);
        }
        __vector_layout_Global_Object_2e10::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

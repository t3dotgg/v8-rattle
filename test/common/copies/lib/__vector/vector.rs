//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_context::Context;
use crate::include::v8_persistent_handle::Global;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143};
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::distance::{__Cr_distance_T_T_73_0369b, __Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_c1179};
use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_cmp_T_T_200_6820b, __Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053, __Cr_op_sub_T_T_218_e6543, __wrap_iter,
};
use crate::lib::__memory::allocator::{allocator, allocator_pair_WasmValue_WasmValue};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__memory::temp_value::__temp_value;
use crate::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_b02f, __split_buffer_size_layout_344a, __split_buffer_size_layout_4e20,
    __split_buffer_size_layout_61b9, __split_buffer_size_layout_8155, __split_buffer_size_layout_b65a,
    __split_buffer_size_layout_d2d1, __split_buffer_size_layout_d89d,
};
use crate::lib::__tree::{__tree_iterator_ce59, __tree_node___value_type_u32_u32_void_ptr};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::layout::{
    __Cr___vector_layout_67a1_c67a1, __Cr___vector_layout_LabelInfo_allocator_LabelInfo_a5f7c, __vector_layout_0ef9,
    __vector_layout_Global_Context_b81b, __vector_layout_JsType_allocator_JsType, __vector_layout_TestPartResult_2622,
    __vector_layout_TestProperty_a912, __vector_layout_TraceInfo_allocator_TraceInfo,
    __vector_layout_f64_allocator_f64, __vector_layout_pair_u32_u32_a58c, __vector_layout_path_allocator_path,
    __vector_layout_string_allocator_string,
};
use crate::lib::__vector::vector::{
    GlobalTrace, MemoryTrace, __Cr_vector_Entry_eddd7, __Cr_vector_LabelInfo_450ce, vector_ExpectationBase_ptr,
    vector_ExpectationBase_ptr__ConstructTransaction, vector_Global_Context, vector_JsType,
    vector_JsType___destroy_vector, vector_TestPartResult, vector_TestPartResult___destroy_vector, vector_TestProperty,
    vector_TestProperty___destroy_vector, vector_TestSuite_ptr__ConstructTransaction, vector_TraceInfo,
    vector_TraceInfo___destroy_vector, vector_V8URLBreakpoint__ConstructTransaction, vector_const_ExpectationBase_ptr,
    vector_const_ExpectationBase_ptr__ConstructTransaction, vector_f64, vector_f64__ConstructTransaction,
    vector_f64___destroy_vector, vector_pair_WasmValue_WasmValue,
    vector_pair_WasmValue_WasmValue__ConstructTransaction, vector_pair_u32_u32,
    vector_pair_u32_u32__ConstructTransaction, vector_pair_u32_u32___destroy_vector, vector_path,
    vector_path__ConstructTransaction, vector_path___destroy_vector, vector_shared_ptr_ExpectationBase, vector_string,
    vector_string__ConstructTransaction, vector_string___destroy_vector, vector_unique_ptr_SetupGlobalTask,
    vector_unique_ptr_SetupGlobalTask___destroy_vector, vector_variant_WasmValue_PrintSymbol,
    vector_variant_WasmValue_PrintSymbol__ConstructTransaction, vector_vector_EditType,
    vector_vector_EditType__ConstructTransaction, vector_vector_f64, vector_vector_f64__ConstructTransaction,
};
use crate::lib::map::__map_iterator;
use crate::lib::string::basic_string;
use crate::src::wasm::string_builder_multiline::LabelInfo;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::__algorithm::move_::move__a37a;
use crate::test_::common::copies::lib::__iterator::istreambuf_iterator::op_eq_i8_char_traits_i8;
use crate::test_::common::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_copy_aceb, __uninitialized_allocator_copy_allocator_path_5d47,
    __uninitialized_allocator_copy_allocator_string_4723,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;

impl rt::Destroy for vector_const_ExpectationBase_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_ExpectationBase_ptr) {
        vector_const_ExpectationBase_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_path {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_path) { vector_path::__Cr_dtor_5ac33(this) }
}

impl rt::Destroy for vector_pair_WasmValue_WasmValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_WasmValue_WasmValue) {
        vector_pair_WasmValue_WasmValue::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_shared_ptr_ExpectationBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_shared_ptr_ExpectationBase) {
        vector_shared_ptr_ExpectationBase::__Cr_dtor_9a447(this)
    }
}

impl rt::Destroy for vector_unique_ptr_SetupGlobalTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_SetupGlobalTask) {
        vector_unique_ptr_SetupGlobalTask::__Cr_dtor_5a7db(this)
    }
}

impl rt::Destroy for vector_variant_WasmValue_PrintSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_variant_WasmValue_PrintSymbol) {
        vector_variant_WasmValue_PrintSymbol::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_vector_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_f64) { vector_vector_f64::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_vector_EditType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_EditType) { vector_vector_EditType::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_ExpectationBase_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ExpectationBase_ptr) { vector_ExpectationBase_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for GlobalTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalTrace) { GlobalTrace::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Entry_eddd7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Entry_eddd7) { __Cr_vector_Entry_eddd7::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for MemoryTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryTrace) { MemoryTrace::__Cr_dtor_6810b(this) }
}

impl vector_f64 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_748cc(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_f64_allocator_f64::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_f64___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_f64___destroy_vector>(
            &raw mut guard,
            vector_f64___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_4cd42(this, __n);
        }
        __exception_guard_noexceptions::<vector_f64___destroy_vector>::__complete(&raw mut guard);
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_4cd42(this: *mut Self, __n: usize) {
        let mut tx = vector_f64__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const f64 != new_end {
            allocator_traits::<allocator<f64>>::construct_f64_0(
                *__vector_layout_f64_allocator_f64::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_JsType {
    #[inline]
    pub unsafe fn ctor_istreambuf_iterator_i8_0(
        this: *mut Self,
        __first: istreambuf_iterator_i8,
        __last: istreambuf_iterator_i8,
    ) {
        (*this).__layout_ = __vector_layout_JsType_allocator_JsType::new();
        Self::__init_with_sentinel_0b96(this, __first, __last);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_0b96(
        this: *mut Self,
        mut __first: istreambuf_iterator_i8,
        __last: istreambuf_iterator_i8,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_JsType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_JsType___destroy_vector>(
            &raw mut guard,
            vector_JsType___destroy_vector::new(this),
        );
        while !op_eq_i8_char_traits_i8(&raw const __first, &raw const __last) {
            Self::emplace_back_i8(this, istreambuf_iterator_i8::op_deref(&raw const __first));
            istreambuf_iterator_i8::op_inc(&raw mut __first);
        }
        __exception_guard_noexceptions::<vector_JsType___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8(this: *mut Self, __args: i8) -> *mut u8 {
        rt::local!(v, __Cr___split_buffer_03b59<u8>);
        __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_344a::end(v as *mut __split_buffer_size_layout_344a);
        allocator_traits::<allocator<u8>>::construct_allocator_u8_ref(
            *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_344a::__set_sentinel(v as *mut __split_buffer_size_layout_344a, end);
        __vector_layout_JsType_allocator_JsType::__Cr___relocate_T_9f4ef::<__Cr___split_buffer_03b59<u8>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i8(this: *mut Self, __args: i8) -> *mut u8 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<u8>>::construct_allocator_u8_ref(
                *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_JsType_allocator_JsType::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i8(this, __args);
        }
        __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_u32_u32 {
    #[inline]
    pub unsafe fn ctor_4c32(
        this: *mut Self,
        __first: __map_iterator<__tree_iterator_ce59>,
        __last: __map_iterator<__tree_iterator_ce59>,
    ) {
        (*this).__layout_ = __vector_layout_pair_u32_u32_a58c::new();
        let n =
            __Cr_distance_T_T_73_0369b::<u32, u32, __tree_node___value_type_u32_u32_void_ptr>(__first, __last) as usize;
        Self::__init_with_size_6e11(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_6e11(
        this: *mut Self,
        __first: __map_iterator<__tree_iterator_ce59>,
        __last: __map_iterator<__tree_iterator_ce59>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_pair_u32_u32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_pair_u32_u32___destroy_vector>(
            &raw mut guard,
            vector_pair_u32_u32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_9cd4(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_pair_u32_u32___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_9cd4(
        this: *mut Self,
        __first: __map_iterator<__tree_iterator_ce59>,
        __last: __map_iterator<__tree_iterator_ce59>,
        __n: usize,
    ) {
        let mut tx = vector_pair_u32_u32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_aceb(
            __vector_layout_pair_u32_u32_a58c::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr_ptr_0(this: *mut Self, __first: *const *const i8, __last: *const *const i8) {
        (*this).__layout_ = __vector_layout_string_allocator_string::new();
        let n = __Cr_distance_T_T_73_8171f::<*const i8>(__first, __last) as usize;
        Self::__init_with_size_const_i8_ptr_ptr_de8a(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___wrap_iter_const_string_ptr_0___wrap_iter_const_string_ptr___wrap_iter_const__d0983(
        this: *mut Self,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
    ) {
        (*this).__layout_ = __vector_layout_string_allocator_string::new();
        let n = __Cr_distance_T_T_73_c1179::<basic_string<i8>>(__first, __last) as usize;
        Self::__init_with_size_1b83(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_string_string_ref_473_0c434(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_1effb(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __Cr_insert___wrap_iter_const_string_ptr_string_ref_39802(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __x: *mut basic_string<i8>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        Self::__Cr_emplace_string___wrap_iter_const_string_ptr_string_ref_1147_02295(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __init_with_size_const_i8_ptr_ptr_de8a(
        this: *mut Self,
        __first: *const *const i8,
        __last: *const *const i8,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_string___destroy_vector>(
            &raw mut guard,
            vector_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_const_i8_ptr_ptr_e61d(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_1b83(
        this: *mut Self,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_string___destroy_vector>(
            &raw mut guard,
            vector_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_24f5(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_const_i8_ptr_ptr_e61d(
        this: *mut Self,
        __first: *const *const i8,
        __last: *const *const i8,
        __n: usize,
    ) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_4723(
            __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_string___wrap_iter_const_string_ptr_string_ref_1147_02295(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __args: *mut basic_string<i8>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        let mut p = __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<basic_string<i8>>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_string_string_ref_473_0c434(this, __args);
            } else {
                rt::local!(tmp, __temp_value<basic_string<i8>>);
                __temp_value::<basic_string<i8>>::__Cr_ctor_string_allocator_string_ref_string_ref_47_86fdf(
                    tmp,
                    __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__Cr___move_range_string_ptr_string_ptr_string_ptr_af230(this, p, end, p.add(1));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(p, __temp_value::<basic_string<i8>>::get(tmp));
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
            __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_))
                    as usize,
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_emplace_back_string_string_ref_943_f1d06(v, __args);
            p = __vector_layout_string_allocator_string::__Cr___relocate_with_pivot_T_T_a74f3::<
                __Cr___split_buffer_03b59<basic_string<i8>>,
            >(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl vector_path___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_4479b(this: *mut Self) {
        if !__vector_layout_path_allocator_path::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_path::__Cr_clear_2c83c((*this).__vec_);
            allocator_traits::<allocator<path>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_path_allocator_path::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_path_allocator_path::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_path::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_SetupGlobalTask___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_d733b(this: *mut Self) {
        if !__vector_layout_0ef9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_SetupGlobalTask::__Cr_clear_6ff81((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_SetupGlobalTask>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_0ef9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0ef9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_SetupGlobalTask::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TestPartResult___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_7bc6c(this: *mut Self) {
        if !__vector_layout_TestPartResult_2622::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TestPartResult::__Cr_clear_a1a4b((*this).__vec_);
            allocator_traits::<allocator<TestPartResult>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_TestPartResult_2622::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TestPartResult_2622::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TestPartResult::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TestProperty___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_d9bbf(this: *mut Self) {
        if !__vector_layout_TestProperty_a912::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TestProperty::__Cr_clear_daf32((*this).__vec_);
            allocator_traits::<allocator<TestProperty>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_TestProperty_a912::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TestProperty_a912::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TestProperty::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TraceInfo___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_1c69c(this: *mut Self) {
        if !__vector_layout_TraceInfo_allocator_TraceInfo::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TraceInfo::__Cr_clear_5e1f3((*this).__vec_);
            allocator_traits::<allocator<TraceInfo>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TraceInfo_allocator_TraceInfo::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TraceInfo::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __Cr_dtor_5ac33(this: *mut Self) {
        vector_path___destroy_vector::__Cr_call_4479b(&mut vector_path___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_path_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_path_allocator_path::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<path>>::select_on_container_copy_construction(
                *__vector_layout_path_allocator_path::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_const_path_ptr_const_path_ptr(
            this,
            __vector_layout_path_allocator_path::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_path_allocator_path::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn op_assign_vector_path_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_path_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn __Cr_push_back_path_ref_ae2ab(this: *mut Self, __x: *const path) {
        Self::emplace_back_path_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_path_ref_0d3a2(this: *mut Self, __x: *mut path) { Self::emplace_back_path(this, __x); }

    #[inline]
    pub unsafe fn __Cr_clear_2c83c(this: *mut Self) {
        Self::__base_destruct_at_end_path_ptr(
            this,
            __vector_layout_path_allocator_path::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_const_path_ptr_const_path_ptr(
        this: *mut Self,
        __first: *const path,
        __last: *const path,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_path___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_path___destroy_vector>(
            &raw mut guard,
            vector_path___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_const_path_ptr_const_path_ptr(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_path___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_path_ptr(this: *mut Self, __new_last: *mut path) {
        let mut soon_to_be_end = __vector_layout_path_allocator_path::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<path>>::destroy_path_0(
                *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_path_allocator_path::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_193e7(this: *mut Self) {
        if !__vector_layout_path_allocator_path::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_2c83c(this);
            allocator_traits::<allocator<path>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
                __vector_layout_path_allocator_path::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_path_allocator_path::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_const_path_ptr_const_path_ptr(
        this: *mut Self,
        __first: *const path,
        __last: *const path,
        __n: usize,
    ) {
        let mut tx = vector_path__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_path_5d47(
            __vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_path_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_193e7(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_path_allocator_path::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_path_ref(this: *mut Self, __args: *const path) -> *mut path {
        rt::local!(v, __Cr___split_buffer_03b59<path>);
        __Cr___split_buffer_03b59::<path>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_61b9::end(v as *mut __split_buffer_size_layout_61b9);
        allocator_traits::<allocator<path>>::construct_path_path_ref_0(
            *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_61b9::__set_sentinel(v as *mut __split_buffer_size_layout_61b9, end);
        __vector_layout_path_allocator_path::__relocate___split_buffer_path_62d1_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_path(this: *mut Self, __args: *mut path) -> *mut path {
        rt::local!(v, __Cr___split_buffer_03b59<path>);
        __Cr___split_buffer_03b59::<path>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_61b9::end(v as *mut __split_buffer_size_layout_61b9);
        allocator_traits::<allocator<path>>::construct_path_path_0(
            *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_61b9::__set_sentinel(v as *mut __split_buffer_size_layout_61b9, end);
        __vector_layout_path_allocator_path::__relocate___split_buffer_path_62d1_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_path_ref(this: *mut Self, __args: *const path) -> *mut path {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<path>>::construct_path_path_ref_0(
                *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
                __vector_layout_path_allocator_path::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_path_allocator_path::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_path_ref(this, __args);
        }
        __vector_layout_path_allocator_path::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_path(this: *mut Self, __args: *mut path) -> *mut path {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<path>>::construct_path_path_0(
                *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
                __vector_layout_path_allocator_path::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_path_allocator_path::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_path(this, __args);
        }
        __vector_layout_path_allocator_path::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn __Cr_dtor_5a7db(this: *mut Self) {
        vector_unique_ptr_SetupGlobalTask___destroy_vector::__Cr_call_d733b(
            &mut vector_unique_ptr_SetupGlobalTask___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_6ff81(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_SetupGlobalTask_ptr(
            this,
            __vector_layout_0ef9::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_SetupGlobalTask_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SetupGlobalTask,
    ) {
        let mut soon_to_be_end = __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_SetupGlobalTask>>::destroy_unique_ptr_SetupGlobalTask_0(
                *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0ef9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn __Cr_dtor_3435e(this: *mut Self) {
        vector_TestPartResult___destroy_vector::__Cr_call_7bc6c(&mut vector_TestPartResult___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_TestPartResult_ref(this: *mut Self, __x: *const TestPartResult) {
        Self::emplace_back_TestPartResult_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a1a4b(this: *mut Self) {
        Self::__base_destruct_at_end_TestPartResult_ptr(
            this,
            __vector_layout_TestPartResult_2622::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_TestPartResult_ptr(this: *mut Self, __new_last: *mut TestPartResult) {
        let mut soon_to_be_end = __vector_layout_TestPartResult_2622::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TestPartResult>>::destroy_TestPartResult_0(
                *__vector_layout_TestPartResult_2622::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TestPartResult_2622::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_TestPartResult_ref(
        this: *mut Self,
        __args: *const TestPartResult,
    ) -> *mut TestPartResult {
        rt::local!(v, __Cr___split_buffer_03b59<TestPartResult>);
        __Cr___split_buffer_03b59::<TestPartResult>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TestPartResult_2622::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b65a::end(v as *mut __split_buffer_size_layout_b65a);
        allocator_traits::<allocator<TestPartResult>>::construct_TestPartResult_042b(
            *__vector_layout_TestPartResult_2622::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_b65a::__set_sentinel(v as *mut __split_buffer_size_layout_b65a, end);
        __vector_layout_TestPartResult_2622::__relocate___split_buffer_TestPartResult_3a62_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_TestPartResult_ref(
        this: *mut Self,
        __args: *const TestPartResult,
    ) -> *mut TestPartResult {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TestPartResult>>::construct_TestPartResult_042b(
                *__vector_layout_TestPartResult_2622::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TestPartResult_2622::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_TestPartResult_2622::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_TestPartResult_ref(this, __args);
        }
        __vector_layout_TestPartResult_2622::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn __Cr_dtor_eaa43(this: *mut Self) {
        vector_TestProperty___destroy_vector::__Cr_call_d9bbf(&mut vector_TestProperty___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_TestProperty_ref(this: *mut Self, __x: *const TestProperty) {
        Self::emplace_back_TestProperty_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_daf32(this: *mut Self) {
        Self::__base_destruct_at_end_TestProperty_ptr(
            this,
            __vector_layout_TestProperty_a912::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_TestProperty_ptr(this: *mut Self, __new_last: *mut TestProperty) {
        let mut soon_to_be_end = __vector_layout_TestProperty_a912::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TestProperty>>::destroy_TestProperty_0(
                *__vector_layout_TestProperty_a912::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TestProperty_a912::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_TestProperty_ref(
        this: *mut Self,
        __args: *const TestProperty,
    ) -> *mut TestProperty {
        rt::local!(v, __Cr___split_buffer_03b59<TestProperty>);
        __Cr___split_buffer_03b59::<TestProperty>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TestProperty_a912::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8155::end(v as *mut __split_buffer_size_layout_8155);
        allocator_traits::<allocator<TestProperty>>::construct_TestProperty_TestProperty_ref_0(
            *__vector_layout_TestProperty_a912::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_8155::__set_sentinel(v as *mut __split_buffer_size_layout_8155, end);
        __vector_layout_TestProperty_a912::__relocate___split_buffer_TestProperty_77d8_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_TestProperty_ref(this: *mut Self, __args: *const TestProperty) -> *mut TestProperty {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TestProperty>>::construct_TestProperty_TestProperty_ref_0(
                *__vector_layout_TestProperty_a912::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TestProperty_a912::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_TestProperty_a912::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_TestProperty_ref(this, __args);
        }
        __vector_layout_TestProperty_a912::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_d448f(this: *mut Self) {
        vector_TraceInfo___destroy_vector::__Cr_call_1c69c(&mut vector_TraceInfo___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_TraceInfo_ref(this: *mut Self, __x: *const TraceInfo) {
        Self::emplace_back_TraceInfo_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_112d2(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<TraceInfo>>::destroy_TraceInfo_0(
            *__vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*this).__layout_),
            __vector_layout_TraceInfo_allocator_TraceInfo::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_TraceInfo_allocator_TraceInfo::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_5e1f3(this: *mut Self) {
        Self::__base_destruct_at_end_TraceInfo_ptr(
            this,
            __vector_layout_TraceInfo_allocator_TraceInfo::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_TraceInfo_ptr(this: *mut Self, __new_last: *mut TraceInfo) {
        let mut soon_to_be_end = __vector_layout_TraceInfo_allocator_TraceInfo::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TraceInfo>>::destroy_TraceInfo_0(
                *__vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TraceInfo_allocator_TraceInfo::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_TraceInfo_ref(this: *mut Self, __args: *const TraceInfo) -> *mut TraceInfo {
        rt::local!(v, __Cr___split_buffer_03b59<TraceInfo>);
        __Cr___split_buffer_03b59::<TraceInfo>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d2d1::end(v as *mut __split_buffer_size_layout_d2d1);
        allocator_traits::<allocator<TraceInfo>>::construct_TraceInfo_TraceInfo_ref_0(
            *__vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_d2d1::__set_sentinel(v as *mut __split_buffer_size_layout_d2d1, end);
        __vector_layout_TraceInfo_allocator_TraceInfo::__relocate___split_buffer_TraceInfo_ef8f_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_TraceInfo_ref(this: *mut Self, __args: *const TraceInfo) -> *mut TraceInfo {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TraceInfo>>::construct_TraceInfo_TraceInfo_ref_0(
                *__vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TraceInfo_allocator_TraceInfo::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_TraceInfo_allocator_TraceInfo::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_TraceInfo_ref(this, __args);
        }
        __vector_layout_TraceInfo_allocator_TraceInfo::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn __destruct_at_end_Global_Context_ptr(this: *mut Self, __new_last: *mut Global<Context>) {
        Self::__Cr___base_destruct_at_end_T_d3543(this, __new_last);
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_Global_Context_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const Global<Context>>,
        __last: __wrap_iter<*const Global<Context>>,
    ) -> __wrap_iter<*mut Global<Context>> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<Global<Context>>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_Global_Context_b81b::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<Global<Context>>(__first, Self::begin(this)));
        if !__Cr_op_eq_T_T_1f82b::<Global<Context>>(__first, __last) {
            Self::__destruct_at_end_Global_Context_ptr(
                this,
                move__a37a(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<Global<Context>>(__last, __first)),
                    __vector_layout_Global_Context_b81b::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for vector_const_ExpectationBase_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_ExpectationBase_ptr__ConstructTransaction) {
        vector_const_ExpectationBase_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_path__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_path__ConstructTransaction) {
        vector_path__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_WasmValue_WasmValue__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_WasmValue_WasmValue__ConstructTransaction) {
        vector_pair_WasmValue_WasmValue__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_variant_WasmValue_PrintSymbol__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_variant_WasmValue_PrintSymbol__ConstructTransaction) {
        vector_variant_WasmValue_PrintSymbol__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_f64__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_f64__ConstructTransaction) {
        vector_vector_f64__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_EditType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_EditType__ConstructTransaction) {
        vector_vector_EditType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TestSuite_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TestSuite_ptr__ConstructTransaction) {
        vector_TestSuite_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ExpectationBase_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ExpectationBase_ptr__ConstructTransaction) {
        vector_ExpectationBase_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_V8URLBreakpoint__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_V8URLBreakpoint__ConstructTransaction) {
        vector_V8URLBreakpoint__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_WasmValue_WasmValue(
        this: *mut Self,
        __args: *mut WasmValue,
        __args_2: *mut WasmValue,
    ) -> *mut pair<WasmValue, WasmValue> {
        rt::local!(v, __split_buffer_b02f);
        __split_buffer_b02f::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_67a1_c67a1::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4e20::end(v as *mut __split_buffer_size_layout_4e20);
        allocator_traits::<allocator_pair_WasmValue_WasmValue>::construct_f56b(
            *__Cr___vector_layout_67a1_c67a1::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_4e20::__set_sentinel(v as *mut __split_buffer_size_layout_4e20, end);
        __Cr___vector_layout_67a1_c67a1::__Cr___relocate_T_1d32f::<__split_buffer_b02f>(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_WasmValue_WasmValue(
        this: *mut Self,
        __args: *mut WasmValue,
        __args_2: *mut WasmValue,
    ) -> *mut pair<WasmValue, WasmValue> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_pair_WasmValue_WasmValue>::construct_f56b(
                *__Cr___vector_layout_67a1_c67a1::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_67a1_c67a1::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __Cr___vector_layout_67a1_c67a1::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_WasmValue_WasmValue(this, __args, __args_2);
        }
        __Cr___vector_layout_67a1_c67a1::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_LabelInfo_450ce {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize_usize_u32(
        this: *mut Self,
        __args: usize,
        __args_2: usize,
        __args_3: u32,
    ) -> *mut LabelInfo {
        rt::local!(v, __Cr___split_buffer_03b59<LabelInfo>);
        __Cr___split_buffer_03b59::<LabelInfo>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_LabelInfo_allocator_LabelInfo_a5f7c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d89d::end(v as *mut __split_buffer_size_layout_d89d);
        allocator_traits::<allocator<LabelInfo>>::construct_LabelInfo_usize_usize_u32_0(
            *__Cr___vector_layout_LabelInfo_allocator_LabelInfo_a5f7c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_d89d::__set_sentinel(v as *mut __split_buffer_size_layout_d89d, end);
        __Cr___vector_layout_LabelInfo_allocator_LabelInfo_a5f7c::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<LabelInfo>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize_usize_u32(
        this: *mut Self,
        __args: usize,
        __args_2: usize,
        __args_3: u32,
    ) -> *mut LabelInfo {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<LabelInfo>>::construct_LabelInfo_usize_usize_u32_0(
                *__Cr___vector_layout_LabelInfo_allocator_LabelInfo_a5f7c::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_LabelInfo_allocator_LabelInfo_a5f7c::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __Cr___vector_layout_LabelInfo_allocator_LabelInfo_a5f7c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_usize_usize_u32(this, __args, __args_2, __args_3);
        }
        __Cr___vector_layout_LabelInfo_allocator_LabelInfo_a5f7c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

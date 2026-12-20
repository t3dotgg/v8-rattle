// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::lib::__algorithm::equal::{__Cr_equal_T_T_T_T_315_1a62f, __Cr_equal_T_T_T_T_315_60a8b};
use crate::lib::__algorithm::fill_n::fill_n_T_usize_T_67;
use crate::lib::__iterator::data::{
    __Cr_data_T_31_0dfef, __Cr_data_T_31_1abc7, __Cr_data_T_31_4bc01, __Cr_data_T_31_cfca7, __Cr_data_T_31_f04cd,
    __Cr_data_T_37_40e5b, data_ZoneBuffer,
};
use crate::lib::__iterator::reverse_iterator::{make_reverse_iterator, reverse_iterator};
use crate::lib::__iterator::size::{
    __Cr_size_T_29_1840f, __Cr_size_T_29_8d5b5, __Cr_size_T_29_9d331, __Cr_size_T_29_b1df7, __Cr_size_T_29_d889f,
    size_34,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_80a71, make_unique_for_overwrite, make_unique_usize, unique_ptr_CallSiteFeedback_array,
    unique_ptr_OptimizingCompileTaskState_array, unique_ptr_WasmFunctionCoverageData, unique_ptr_const_u8_array,
};
use crate::lib::__vector::vector::vector_BigO;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::algorithm::Copy_;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileTaskState;
use crate::src::copies::lib::__iterator::size::size_ZoneBuffer;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_18cf, make_unique_WasmDeoptEntry_array_0, make_unique_a40d,
    make_unique_for_overwrite_CallSiteFeedback_array_0, make_unique_for_overwrite_Unit_array_0,
    make_unique_for_overwrite_ValueType_array_0, make_unique_for_overwrite_Value_array_0,
    make_unique_for_overwrite_WasmCodeRange_array_0,
};
use crate::src::wasm::module_compiler::ValidateFunctionsStreamingJobData_Unit;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;
use crate::src::wasm::wasm_module::CallSiteFeedback;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::zone_containers::ZoneVector;

/// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
/// analogous to std::dynarray or base::HeapArray in Chromium.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray<T, U> {
    pub data_: __Cr_unique_ptr_80a71<[T; 0], U>,
    pub length_: usize,
    pub _of: std::marker::PhantomData<T>,
}

impl rt::Destroy for UniqueArray<*mut i8, *mut *mut i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<*mut i8, *mut *mut i8>) {
        UniqueArray::<*mut i8, *mut *mut i8>::base_dtor_4cf7b(this)
    }
}

impl<T: Copy> UniqueArray<T, *mut T> {
    #[inline]
    pub unsafe fn base_dtor_4cf7b(this: *mut Self) {
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_dtor_1d923(&raw mut (*this).data_);
    }

    #[inline]
    pub unsafe fn base_dtor_aa88d(this: *mut Self)
    where
        T: rt::Destroy,
    {
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_dtor_67e15(&raw mut (*this).data_);
    }

    /// Allocates a new array of the specified size via the default allocator.
    /// Elements in the new array are value-initialized.
    #[inline]
    pub unsafe fn base_New_usize_ecb4d(ret: *mut Self, size: usize)
    where
        __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
    {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        *ret = Self::new_T(make_unique_usize::<T>(size), size);
    }

    /// Allocates a new array of the specified size via the default allocator and
    /// initializes all elements by assigning from `init`.
    #[inline]
    pub unsafe fn New_T(ret: *mut Self, size: usize, init: T)
    where
        UniqueArray<T, *mut T>: rt::Destroy,
        __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
    {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        Self::base_NewForOverwrite_usize_e4919(ret, size);
        let _arr = rt::guard(ret);
        fill_n_T_usize_T_67::<T>(Self::begin(ret), size, &raw const init);
        core::mem::forget(_arr);
    }

    /// Allocates a new array of the specified size via the default allocator.
    /// Elements in the new array are default-initialized.
    #[inline]
    pub unsafe fn base_NewForOverwrite_usize_e4919(ret: *mut Self, size: usize)
    where
        __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
    {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        *ret = Self::new_T(make_unique_for_overwrite::<T>(size), size);
    }

    /// Allocates a new array containing the specified collection of values.
    #[inline]
    pub unsafe fn CopiedFrom_usize(ret: *mut Self, data: *const T, size: usize)
    where
        UniqueArray<T, *mut T>: rt::Destroy,
        __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
    {
        Self::base_NewForOverwrite_usize_e4919(ret, size);
        let _result = rt::guard(ret);
        Copy_::<T>(data, data.add(size), Self::begin(ret));
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn CopiedFrom(ret: *mut Self, that: __Cr_span_af3c9<T, *const T>)
    where
        UniqueArray<T, *mut T>: rt::Destroy,
        __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
    {
        Self::CopiedFrom_usize(ret, that.data(), that.size());
    }

    #[inline]
    pub unsafe fn base_new_491a7() -> Self {
        Self {
            data_: __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_new_435_2f58f(),
            length_: 0,
            _of: std::marker::PhantomData,
        }
    }

    /// Move construction and move assignment from `UniqueArray<U>` to
    /// `UniqueArray<T>`, instantiable if `std::unique_ptr<U[]>` can be converted
    /// to `std::unique_ptr<T[]>`. Can also be used to convert `UniqueArray<T>` to
    /// `UniqueArray<const T>`.
    /// These also function as the standard move construction/assignment operator.
    /// `other` is left as an empty array.
    #[inline]
    pub unsafe fn base_ctor_T_79_06f03(this: *mut Self, other: *mut Self) {
        (*this).data_ = __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_new_435_2f58f();
        (*this).length_ = 0;
        Self::base_op_assign_T_85_a9415(this, other);
    }

    #[inline]
    pub unsafe fn base_op_assign_T_85_a9415(this: *mut Self, other: *mut Self) -> *mut Self {
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_op_assign_T_2ad63(
            &raw mut (*this).data_,
            &raw mut (*other).data_,
        );
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }

    #[inline]
    pub unsafe fn base_op_assign_T_85_e5aff(this: *mut Self, other: *mut Self) -> *mut Self
    where
        T: rt::Destroy,
    {
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_op_assign_T_ad569(
            &raw mut (*this).data_,
            &raw mut (*other).data_,
        );
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }

    #[inline]
    pub unsafe fn base_end_const_b725b(this: *const Self) -> *mut T { Self::begin(this).add((*this).length_) }

    /// Access individual array elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn base_op_index_usize_const_9276d(this: *const Self, index: usize) -> *mut T {
        (*this).data_.__Cr_op_index_usize_const_49957(index)
    }

    #[inline]
    pub unsafe fn base_op_index_usize_const_a2667(this: *const Self, index: usize) -> *mut T {
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_op_index_usize_const_7c687(&raw const (*this).data_, index)
    }

    /// Returns a `std::span<T>` view of the data in this array.
    #[inline]
    pub unsafe fn base_as_span_const_05b4d(this: *const Self) -> __Cr_span_af3c9<T, *mut T> {
        __Cr_span_af3c9::<T, *mut T>::__Cr_new_T_usize_439_06eeb(Self::begin(this), Self::size(this))
    }

    #[inline]
    pub unsafe fn base_subspan_usize_usize_const_a4915(
        this: *const Self,
        offset: usize,
        count: usize,
    ) -> __Cr_span_af3c9<T, *mut T> {
        Self::base_as_span_const_05b4d(this).__Cr_subspan_usize_usize_const_0928d(offset, count)
    }

    /// Releases the backing data from this array and transfers ownership to the
    /// caller. This array will be empty afterwards.
    #[inline]
    pub unsafe fn base_ReleaseData_a075d(this: *mut Self) -> __Cr_unique_ptr_80a71<[T; 0], *mut T> {
        (*this).length_ = 0;
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_new_T_79e49(&raw mut (*this).data_)
    }

    #[inline]
    pub unsafe fn new_T(mut data: __Cr_unique_ptr_80a71<[T; 0], *mut T>, length: usize) -> Self
    where
        __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
    {
        let _data = rt::guard(&raw mut data);
        Self {
            data_: __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_new_T_79e49(&raw mut data),
            length_: length,
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for UniqueArray<i8, *mut i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<i8, *mut i8>) { UniqueArray::<i8, *mut i8>::base_dtor_4cf7b(this) }
}

impl<T: Copy> UniqueArray<T, *const T> {
    #[inline]
    pub unsafe fn base_dtor_e54b7(this: *mut Self) {
        __Cr_unique_ptr_80a71::<[T; 0], *const T>::__Cr_dtor_a338f(&raw mut (*this).data_);
    }

    #[inline]
    pub unsafe fn base_new_b2129() -> Self {
        Self {
            data_: __Cr_unique_ptr_80a71::<[T; 0], *const T>::__Cr_new_435_25e41(),
            length_: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn base_ctor_T_79_7626b(this: *mut Self, other: *mut UniqueArray<T, *mut T>) {
        (*this).data_ = __Cr_unique_ptr_80a71::<[T; 0], *const T>::__Cr_new_435_25e41();
        (*this).length_ = 0;
        Self::base_op_assign_T_85_ede2f(this, other);
    }

    #[inline]
    pub unsafe fn base_ctor_T_79_54fb1(this: *mut Self, other: *mut Self) {
        (*this).data_ = __Cr_unique_ptr_80a71::<[T; 0], *const T>::__Cr_new_435_25e41();
        (*this).length_ = 0;
        Self::base_op_assign_T_85_47bdb(this, other);
    }

    #[inline]
    pub unsafe fn base_op_assign_T_85_ede2f(this: *mut Self, other: *mut UniqueArray<T, *mut T>) -> *mut Self {
        __Cr_unique_ptr_80a71::<[T; 0], *const T>::op_assign_515(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }

    #[inline]
    pub unsafe fn base_op_assign_T_85_47bdb(this: *mut Self, other: *mut Self) -> *mut Self {
        __Cr_unique_ptr_80a71::<[T; 0], *const T>::__Cr_op_assign_T_9af7d(
            &raw mut (*this).data_,
            &raw mut (*other).data_,
        );
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }

    #[inline]
    pub unsafe fn base_end_const_300d1(this: *const Self) -> *const T { Self::begin(this).add((*this).length_) }

    #[inline]
    pub unsafe fn base_op_index_usize_const_40485(this: *const Self, index: usize) -> *const T {
        (*this).data_.__Cr_op_index_usize_const_37e07(index)
    }

    #[inline]
    pub unsafe fn base_as_span_const_38485(this: *const Self) -> __Cr_span_af3c9<T, *const T> {
        __Cr_span_af3c9::<T, *const T>::__Cr_new_T_usize_439_c8865(Self::begin(this), Self::size(this))
    }
}

impl rt::Destroy for UniqueArray<*const u8, *mut *const u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<*const u8, *mut *const u8>) {
        UniqueArray::<*const u8, *mut *const u8>::base_dtor_4cf7b(this)
    }
}

impl rt::Destroy for UniqueArray<u8, *const u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<u8, *const u8>) { UniqueArray::<u8, *const u8>::base_dtor_e54b7(this) }
}

impl rt::Destroy for UniqueArray<u16, *const u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<u16, *const u16>) { UniqueArray::<u16, *const u16>::base_dtor_e54b7(this) }
}

impl rt::Destroy for UniqueArray<i32, *mut i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<i32, *mut i32>) { UniqueArray::<i32, *mut i32>::base_dtor_4cf7b(this) }
}

impl rt::Destroy for UniqueArray<unique_ptr_WasmFunctionCoverageData, *mut unique_ptr_WasmFunctionCoverageData> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut UniqueArray<unique_ptr_WasmFunctionCoverageData, *mut unique_ptr_WasmFunctionCoverageData>,
    ) {
        UniqueArray::<unique_ptr_WasmFunctionCoverageData, *mut unique_ptr_WasmFunctionCoverageData>::base_dtor_aa88d(
            this,
        )
    }
}

impl rt::Destroy for UniqueArray<u8, *mut u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<u8, *mut u8>) { UniqueArray::<u8, *mut u8>::base_dtor_4cf7b(this) }
}

impl rt::Destroy for UniqueArray<u32, *mut u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<u32, *mut u32>) { UniqueArray::<u32, *mut u32>::base_dtor_4cf7b(this) }
}

impl rt::Destroy for UniqueArray<u16, *mut u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<u16, *mut u16>) { UniqueArray::<u16, *mut u16>::base_dtor_4cf7b(this) }
}

impl rt::Destroy for UniqueArray<OptimizingCompileTaskState, *mut OptimizingCompileTaskState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>) {
        UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::base_dtor_f33b6(this)
    }
}

impl UniqueArray<OptimizingCompileTaskState, *mut OptimizingCompileTaskState> {
    #[inline]
    pub unsafe fn base_dtor_f33b6(this: *mut Self) {
        unique_ptr_OptimizingCompileTaskState_array::__Cr_dtor_2006b(&raw mut (*this).data_);
    }

    #[inline]
    pub unsafe fn base_New_usize_c3aae(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        *ret = Self::new_T(make_unique_18cf(size), size);
    }

    #[inline]
    pub unsafe fn op_assign_OptimizingCompileTaskState(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_OptimizingCompileTaskState_array::op_assign_unique_ptr_OptimizingCompileTaskState_array_ref(
            &raw mut (*this).data_,
            &raw mut (*other).data_,
        );
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl rt::Destroy for UniqueArray<CallSiteFeedback, *mut CallSiteFeedback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<CallSiteFeedback, *mut CallSiteFeedback>) {
        UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_dtor_aa88d(this)
    }
}

impl rt::Destroy for UniqueArray<DebugSideTable_Entry_Value, *mut DebugSideTable_Entry_Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<DebugSideTable_Entry_Value, *mut DebugSideTable_Entry_Value>) {
        UniqueArray::<DebugSideTable_Entry_Value, *mut DebugSideTable_Entry_Value>::base_dtor_4cf7b(this)
    }
}

impl rt::Destroy for UniqueArray<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut UniqueArray<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>,
    ) {
        UniqueArray::<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>::base_dtor_4cf7b(this)
    }
}

impl rt::Destroy for UniqueArray<ValueType, *mut ValueType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<ValueType, *mut ValueType>) {
        UniqueArray::<ValueType, *mut ValueType>::base_dtor_4cf7b(this)
    }
}

impl rt::Destroy for UniqueArray<WasmCodeRange, *mut WasmCodeRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<WasmCodeRange, *mut WasmCodeRange>) {
        UniqueArray::<WasmCodeRange, *mut WasmCodeRange>::base_dtor_4cf7b(this)
    }
}

impl rt::Destroy for UniqueArray<WasmDeoptEntry, *mut WasmDeoptEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<WasmDeoptEntry, *mut WasmDeoptEntry>) {
        UniqueArray::<WasmDeoptEntry, *mut WasmDeoptEntry>::base_dtor_4cf7b(this)
    }
}

impl UniqueArray<unique_ptr_WasmFunctionCoverageData, *mut unique_ptr_WasmFunctionCoverageData> {
    #[inline]
    pub unsafe fn base_New_usize_ba98b(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        *ret = Self::new_T(make_unique_a40d(size), size);
    }
}

impl UniqueArray<WasmDeoptEntry, *mut WasmDeoptEntry> {
    #[inline]
    pub unsafe fn base_New_usize_e6ee6(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        *ret = Self::new_T(make_unique_WasmDeoptEntry_array_0(size), size);
    }
}

impl UniqueArray<CallSiteFeedback, *mut CallSiteFeedback> {
    #[inline]
    pub unsafe fn base_NewForOverwrite_usize_f29bb(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        *ret = Self::new_T(make_unique_for_overwrite_CallSiteFeedback_array_0(size), size);
    }

    #[inline]
    pub unsafe fn ctor_CallSiteFeedback(this: *mut Self, other: *mut Self) {
        (*this).data_ = unique_ptr_CallSiteFeedback_array::__Cr_new_435_2f58f();
        (*this).length_ = 0;
        Self::base_op_assign_T_85_e5aff(this, other);
    }
}

impl UniqueArray<DebugSideTable_Entry_Value, *mut DebugSideTable_Entry_Value> {
    #[inline]
    pub unsafe fn base_NewForOverwrite_usize_bf2b1(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        *ret = Self::new_T(make_unique_for_overwrite_Value_array_0(size), size);
    }
}

impl UniqueArray<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit> {
    #[inline]
    pub unsafe fn base_NewForOverwrite_usize_175d6(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        *ret = Self::new_T(make_unique_for_overwrite_Unit_array_0(size), size);
    }
}

impl UniqueArray<ValueType, *mut ValueType> {
    #[inline]
    pub unsafe fn base_NewForOverwrite_usize_1f720(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        *ret = Self::new_T(make_unique_for_overwrite_ValueType_array_0(size), size);
    }

    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<*mut ValueType> {
        make_reverse_iterator::<*mut ValueType>(Self::base_end_const_b725b(this))
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator<*mut ValueType> {
        make_reverse_iterator::<*mut ValueType>(Self::begin(this))
    }
}

impl UniqueArray<WasmCodeRange, *mut WasmCodeRange> {
    #[inline]
    pub unsafe fn base_NewForOverwrite_usize_50894(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::base_new_491a7();
            return;
        }
        *ret = Self::new_T(make_unique_for_overwrite_WasmCodeRange_array_0(size), size);
    }

    #[inline]
    pub unsafe fn CopiedFrom_WasmCodeRange_ptr(ret: *mut Self, data: *const WasmCodeRange, size: usize) {
        Self::base_NewForOverwrite_usize_50894(ret, size);
        let _result = rt::guard(ret);
        Copy_::<WasmCodeRange>(data, data.add(size), Self::begin(ret));
        core::mem::forget(_result);
    }
}

impl<T: Copy, U: Copy> UniqueArray<T, U> {
    /// Returns the length of the array as a size_t.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }

    /// Returns whether or not the array is empty.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).length_ == 0 }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> U { (*this).data_.get() }

    /// In addition to `begin`, do provide a `data()` accessor for API
    /// compatibility with other sequential containers.
    #[inline]
    pub unsafe fn data(this: *const Self) -> U { Self::begin(this) }
}

impl UniqueArray<u8, *const u8> {
    #[inline]
    pub unsafe fn base_subspan_usize_usize_const_9dbaf(
        this: *const Self,
        offset: usize,
        count: usize,
    ) -> __Cr_span_af3c9<u8, *const u8> {
        Self::base_as_span_const_38485(this).__Cr_subspan_usize_usize_const_b53e7(offset, count)
    }

    #[inline]
    pub unsafe fn base_ReleaseData_714b8(this: *mut Self) -> unique_ptr_const_u8_array {
        (*this).length_ = 0;
        unique_ptr_const_u8_array::__Cr_new_T_288ed(&raw mut (*this).data_)
    }
}

#[inline]
pub unsafe fn op_eq<T: Copy>(lhs: *const UniqueArray<T, *mut T>, rhs: *const UniqueArray<T, *mut T>) -> bool {
    __Cr_equal_T_T_T_T_315_1a62f::<T>(
        UniqueArray::<T, *mut T>::begin(lhs),
        UniqueArray::<T, *mut T>::base_end_const_b725b(lhs),
        UniqueArray::<T, *mut T>::begin(rhs),
        UniqueArray::<T, *mut T>::base_end_const_b725b(rhs),
    )
}

#[inline]
pub unsafe fn op_eq_173<T: Copy>(lhs: *const UniqueArray<T, *const T>, rhs: __Cr_span_af3c9<T, *const T>) -> bool {
    __Cr_equal_T_T_T_T_315_60a8b::<T>(
        UniqueArray::<T, *const T>::begin(lhs),
        UniqueArray::<T, *const T>::base_end_const_300d1(lhs),
        rhs.begin(),
        rhs.__Cr_end_const_2c54d(),
    )
}

/// Construct a UniqueArray from a start pointer and a size.
/// The data will be copied.
#[inline]
pub unsafe fn UniqueCopyOf_usize<T: Copy>(ret: *mut UniqueArray<T, *mut T>, data: *const T, size: usize)
where
    UniqueArray<T, *mut T>: rt::Destroy,
    __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
{
    UniqueArray::<T, *mut T>::CopiedFrom_usize(ret, data, size);
}

#[inline]
pub unsafe fn UniqueCopyOf_WasmCodeRange(
    ret: *mut UniqueArray<WasmCodeRange, *mut WasmCodeRange>,
    data: *const WasmCodeRange,
    size: usize,
) {
    UniqueArray::<WasmCodeRange, *mut WasmCodeRange>::CopiedFrom_WasmCodeRange_ptr(ret, data, size);
}

/// Construct a UniqueArray from anything compatible with std::data and
/// std::size (e.g. an array, or a container providing a `data()` and `size()`
/// accessor). The data will be copied.
#[inline]
pub unsafe fn base_UniqueCopyOf_T_189_0cccf<T: Copy, const N: usize>(ret: *mut UniqueArray<T, *mut T>, c: *const [T; N])
where
    UniqueArray<T, *mut T>: rt::Destroy,
    __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
{
    UniqueCopyOf_usize::<T>(ret, __Cr_data_T_37_40e5b::<T, N>(c), size_34::<T, N>(c));
}

#[inline]
pub unsafe fn base_UniqueCopyOf_T_189_66395<T: Copy>(ret: *mut UniqueArray<T, *mut T>, c: __Cr_span_af3c9<T, *const T>)
where
    UniqueArray<T, *mut T>: rt::Destroy,
    __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
{
    UniqueCopyOf_usize::<T>(ret, __Cr_data_T_31_0dfef::<T>(c), __Cr_size_T_29_1840f::<T>(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_vector_u32(ret: *mut UniqueArray<u32, *mut u32>, c: *const vector_BigO) {
    UniqueCopyOf_usize::<u32>(ret, __Cr_data_T_31_f04cd::<u32>(c), __Cr_size_T_29_8d5b5::<u32>(c));
}

#[inline]
pub unsafe fn base_UniqueCopyOf_T_189_36b79<T: Copy>(ret: *mut UniqueArray<T, *mut T>, c: base_Vector_d161b<T>)
where
    UniqueArray<T, *mut T>: rt::Destroy,
    __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
{
    UniqueCopyOf_usize::<T>(ret, __Cr_data_T_31_1abc7::<T>(c), __Cr_size_T_29_b1df7::<T>(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_Vector_const_WasmCodeRange(
    ret: *mut UniqueArray<WasmCodeRange, *mut WasmCodeRange>,
    c: base_Vector_d161b<WasmCodeRange>,
) {
    UniqueCopyOf_WasmCodeRange(ret, __Cr_data_T_31_1abc7::<WasmCodeRange>(c), __Cr_size_T_29_b1df7::<WasmCodeRange>(c));
}

#[inline]
pub unsafe fn base_UniqueCopyOf_T_189_d3509<T: Copy>(ret: *mut UniqueArray<T, *mut T>, c: base_Vector_02473<T>)
where
    UniqueArray<T, *mut T>: rt::Destroy,
    __Cr_unique_ptr_80a71<[T; 0], *mut T>: rt::Destroy,
{
    UniqueCopyOf_usize::<T>(ret, __Cr_data_T_31_cfca7::<T>(c), __Cr_size_T_29_d889f::<T>(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_ZoneVector_u8(ret: *mut UniqueArray<u8, *mut u8>, c: *const ZoneVector<u8>) {
    UniqueCopyOf_usize::<u8>(ret, __Cr_data_T_31_4bc01::<u8>(c), __Cr_size_T_29_9d331::<u8>(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_ZoneBuffer(ret: *mut UniqueArray<u8, *mut u8>, c: *const ZoneBuffer) {
    UniqueCopyOf_usize::<u8>(ret, data_ZoneBuffer(c), size_ZoneBuffer(c));
}

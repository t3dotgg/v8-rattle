// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::lib::iterator::{data, data_2, make_reverse_iterator, reverse_iterator, size, size_2};
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, make_unique_with_n_2, unique_ptr};
use crate::lib::span::span;
use crate::lib::vector::vector;
use crate::src::base::algorithm::copy;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_with_size};
use crate::src::base::vector::ConstVector;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileTaskState;
use crate::src::copies::lib::iterator::size_u32;
use crate::src::copies::lib::memory::{
    make_unique_for_overwrite, make_unique_usize_optimizing_compile_task_state,
    make_unique_usize_wasm_function_coverage_data,
};
use crate::src::wasm::module_compiler::ValidateFunctionsStreamingJobDataUnit;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_coverage::{WasmCodeRange, WasmFunctionCoverageData};
use crate::src::wasm::wasm_debug::EntryValue;
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;
use crate::src::wasm::wasm_module::CallSiteFeedback;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;

impl UniqueArray<OptimizingCompileTaskState> {
    #[inline]
    pub unsafe fn destroy_optimizing_compile_task_state(this: *mut Self) {
        UniquePtrArray_2::<[OptimizingCompileTaskState; 0], *mut OptimizingCompileTaskState>::destroy_optimizing_compile_task_state(&raw mut (*this).data);
    }

    /// Allocates a new array of the specified size via the default allocator.
    /// Elements in the new array are value-initialized.
    #[inline]
    pub unsafe fn make_optimizing_compile_task_state(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::with_data(make_unique_usize_optimizing_compile_task_state(size), size);
    }

    #[inline]
    pub unsafe fn assign_optimizing_compile_task_state(this: *mut Self, other: *mut Self) -> *mut Self {
        UniquePtrArray_2::<[OptimizingCompileTaskState; 0], *mut OptimizingCompileTaskState>::assign_move_optimizing_compile_task_state(&raw mut (*this).data, &raw mut (*other).data);
        (*this).length = (*other).length;
        // DCHECK_NULL(other.data);
        (*other).length = 0;
        this
    }
}

impl UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>> {
    #[inline]
    pub unsafe fn make_wasm_function_coverage_data(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::with_data(make_unique_usize_wasm_function_coverage_data(size), size);
    }
}

impl UniqueArray<WasmDeoptEntry> {
    #[inline]
    pub unsafe fn make_wasm_deopt_entry(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::with_data(make_unique_with_n_2::<WasmDeoptEntry>(size), size);
    }
}

impl UniqueArray<CallSiteFeedback> {
    /// Allocates a new array of the specified size via the default allocator.
    /// Elements in the new array are default-initialized.
    #[inline]
    pub unsafe fn new_for_overwrite_call_site_feedback(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::with_data(make_unique_for_overwrite(size), size);
    }

    /// Move construction and move assignment from `UniqueArray<U>` to
    /// `UniqueArray<T>`, instantiable if `std::unique_ptr<U[]>` can be converted
    /// to `std::unique_ptr<T[]>`. Can also be used to convert `UniqueArray<T>` to
    /// `UniqueArray<const T>`.
    /// These also function as the standard move construction/assignment operator.
    /// `other` is left as an empty array.
    #[inline]
    pub unsafe fn construct_from_call_site_feedback(this: *mut Self, other: *mut Self) {
        (*this).data = UniquePtrArray_2::<[CallSiteFeedback; 0], *mut CallSiteFeedback>::new();
        (*this).length = 0;
        Self::assign_2(this, other);
    }
}

impl UniqueArray<WasmCodeRange> {
    /// Allocates a new array containing the specified collection of values.
    #[inline]
    pub unsafe fn copied_from_data_wasm_code_range(ret: *mut Self, data: *const WasmCodeRange, size: usize) {
        Self::new_for_overwrite_usize(ret, size);
        let _result = rt::guard(ret);
        copy(data, data.add(size), Self::begin(ret));
        core::mem::forget(_result);
    }
}

impl UniqueArray<u8> {
    /// Returns the length of the array as a size_t.
    #[inline]
    pub unsafe fn size_u8(this: *const Self) -> usize { (*this).length }

    #[inline]
    // DCHECK_IMPLIES(length > 0, data != nullptr);
    pub unsafe fn begin_u8(this: *const Self) -> *mut u8 { (*this).data.get() }

    /// Returns a `std::span<T>` view of the data in this array.
    #[inline]
    pub unsafe fn as_span_u8(this: *const Self) -> span<u8> {
        <span<u8>>::with_first(Self::begin_u8(this), Self::size_u8(this))
    }
}

impl UniqueArray<i8> {
    #[inline]
    // DCHECK_IMPLIES(length > 0, data != nullptr);
    pub unsafe fn begin_i8(this: *const Self) -> *mut i8 { (*this).data.get() }
}

impl UniqueArray<ValueType> {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<*mut ValueType> {
        make_reverse_iterator(Self::end(this))
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator<*mut ValueType> {
        make_reverse_iterator(Self::begin(this))
    }
}

/// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
/// analogous to std::dynarray or base::HeapArray in Chromium.
impl rt::Destroy for UniqueArray<*mut i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<*mut i8>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<i8>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<*const u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<*const u8>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<u8, *const u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<u8, *const u8>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<u16, *const u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<u16, *const u16>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<i32>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut UniqueArray<unique_ptr<WasmFunctionCoverageData, default_delete<WasmFunctionCoverageData>>>,
    ) {
        UniqueArray::destroy_2(this)
    }
}

impl rt::Destroy for UniqueArray<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<u8>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<u32>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<u16>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<OptimizingCompileTaskState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<OptimizingCompileTaskState>) {
        <UniqueArray<OptimizingCompileTaskState>>::destroy_optimizing_compile_task_state(this)
    }
}

impl rt::Destroy for UniqueArray<CallSiteFeedback> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<CallSiteFeedback>) { UniqueArray::destroy_2(this) }
}

impl rt::Destroy for UniqueArray<EntryValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<EntryValue>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<ValidateFunctionsStreamingJobDataUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<ValidateFunctionsStreamingJobDataUnit>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<ValueType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<ValueType>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<WasmCodeRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<WasmCodeRange>) { UniqueArray::destroy(this) }
}

impl rt::Destroy for UniqueArray<WasmDeoptEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<WasmDeoptEntry>) { UniqueArray::destroy(this) }
}

/// Construct a UniqueArray from a start pointer and a size.
/// The data will be copied.
#[inline]
pub unsafe fn unique_copy_of_wasm_code_range_2(
    ret: *mut UniqueArray<WasmCodeRange>,
    data: *const WasmCodeRange,
    size: usize,
) {
    <UniqueArray<WasmCodeRange>>::copied_from_data_wasm_code_range(ret, data, size);
}

/// Construct a UniqueArray from anything compatible with std::data and
/// std::size (e.g. an array, or a container providing a `data()` and `size()`
/// accessor). The data will be copied.
#[inline]
pub unsafe fn unique_copy_of_u32(ret: *mut UniqueArray<u32>, c: *const vector<u32, allocator<u32>>) {
    unique_copy_of_with_size(ret, data(c), size_u32(c));
}

#[inline]
pub unsafe fn unique_copy_of_wasm_code_range(ret: *mut UniqueArray<WasmCodeRange>, c: ConstVector<WasmCodeRange>) {
    unique_copy_of_wasm_code_range_2(ret, data_2(c), size(c));
}

#[inline]
pub unsafe fn unique_copy_of_zone_buffer(ret: *mut UniqueArray<u8>, c: *const ZoneBuffer) {
    unique_copy_of_with_size(ret, data::<_, *mut u8>(c), size_2(c));
}

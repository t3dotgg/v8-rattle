// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::lib::__iterator::data::{
    data_Vector_const_WasmCodeRange, data_Vector_const_i32, data_Vector_const_u16, data_Vector_const_u8,
    data_Vector_u8, data_ZoneBuffer, data_ZoneVector_u8_31, data_span_const_u8_31, data_vector_u32,
};
use crate::lib::__memory::unique_ptr::{make_unique_i8_array_0, unique_ptr_i8_array};
use crate::lib::span::span_i8;
use crate::src::base::algorithm::{
    Copy__2426, Copy__const_i32_ptr_i32_ptr, Copy__const_i8_ptr_i8_ptr, Copy__const_u16_ptr_u16_ptr,
    Copy__const_u32_ptr_u32_ptr, Copy__const_u8_ptr_u8_ptr,
};
use crate::src::base::vector::{Vector_const_WasmCodeRange, Vector_const_i32, Vector_const_u16, Vector_const_u8, Vector_u8};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileTaskState;
use crate::src::copies::lib::__algorithm::equal::{equal_const_i32_ptr_84e4, equal_u32_ptr_u32_ptr};
use crate::src::copies::lib::__algorithm::fill_n::fill_n_u8_ptr_usize_u8;
use crate::src::copies::lib::__iterator::reverse_iterator::{
    make_reverse_iterator_ValueType_ptr, reverse_iterator_ValueType_ptr,
};
use crate::src::copies::lib::__iterator::size::{
    size_Vector_const_WasmCodeRange, size_Vector_const_i32, size_Vector_const_u16, size_Vector_const_u8,
    size_Vector_u8, size_ZoneBuffer, size_ZoneVector_u8, size_span_const_u8, size_vector_u32,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_i8_ptr_array_36965, __Cr_unique_ptr_u16_array_96984, make_unique_18cf,
    make_unique_WasmDeoptEntry_array_0, make_unique_a40d, make_unique_for_overwrite_CallSiteFeedback_array_0,
    make_unique_for_overwrite_Unit_array_0, make_unique_for_overwrite_ValueType_array_0,
    make_unique_for_overwrite_Value_array_0, make_unique_for_overwrite_WasmCodeRange_array_0,
    make_unique_for_overwrite_i32_array_0, make_unique_for_overwrite_i8_array_0,
    make_unique_for_overwrite_i8_ptr_array_0, make_unique_for_overwrite_u16_array_0,
    make_unique_for_overwrite_u32_array_0, make_unique_for_overwrite_u8_array_0,
    make_unique_for_overwrite_u8_ptr_array_0, make_unique_u32_array_0, make_unique_u8_array_0, unique_ptr_55b7,
    unique_ptr_CallSiteFeedback_array, unique_ptr_OptimizingCompileTaskState_array, unique_ptr_Unit_array,
    unique_ptr_ValueType_array, unique_ptr_Value_array, unique_ptr_WasmCodeRange_array,
    unique_ptr_WasmDeoptEntry_array, unique_ptr_WasmFunctionCoverageData, unique_ptr_const_WasmCodeRange_array,
    unique_ptr_const_i32_array, unique_ptr_const_u16_array, unique_ptr_const_u8_array, unique_ptr_i32_array,
    unique_ptr_u32_array, unique_ptr_u8_array, unique_ptr_u8_ptr_array,
};
use crate::src::copies::lib::__vector::vector::vector_u32;
use crate::src::copies::lib::span::{
    __Cr_span_Value_96650, span_CallSiteFeedback, span_const_i32, span_const_u8, span_u16, span_u32, span_u8,
};
use crate::src::wasm::module_compiler::ValidateFunctionsStreamingJobData_Unit;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_deopt_data::WasmDeoptEntry;
use crate::src::wasm::wasm_module::CallSiteFeedback;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::zone_containers::ZoneVector_u8;

// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
// analogous to std::dynarray or base::HeapArray in Chromium.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_i8_ptr {
    pub data_: __Cr_unique_ptr_i8_ptr_array_36965,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_i8_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_i8_ptr) { UniqueArray_i8_ptr::dtor(this) }
}

impl UniqueArray_i8_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_i8_ptr_array_36965::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_i8 {
    pub data_: unique_ptr_i8_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_i8) { UniqueArray_i8::dtor(this) }
}

impl UniqueArray_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_i8_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_const_i32 {
    pub data_: unique_ptr_const_i32_array,
    pub length_: usize,
}

impl UniqueArray_const_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_i32_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_const_u8_ptr {
    pub data_: unique_ptr_u8_ptr_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_const_u8_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_const_u8_ptr) { UniqueArray_const_u8_ptr::dtor(this) }
}

impl UniqueArray_const_u8_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_u8_ptr_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_const_u8 {
    pub data_: unique_ptr_const_u8_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_const_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_const_u8) { UniqueArray_const_u8::dtor(this) }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_u8_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_const_u16 {
    pub data_: unique_ptr_const_u16_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_const_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_const_u16) { UniqueArray_const_u16::dtor(this) }
}

impl UniqueArray_const_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_u16_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_const_WasmCodeRange {
    pub data_: unique_ptr_const_WasmCodeRange_array,
    pub length_: usize,
}

impl UniqueArray_const_WasmCodeRange {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_WasmCodeRange_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_i32 {
    pub data_: unique_ptr_i32_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_i32) { UniqueArray_i32::dtor(this) }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_i32_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_c6d4 {
    pub data_: unique_ptr_55b7,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_c6d4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_c6d4) { UniqueArray_c6d4::dtor(this) }
}

impl UniqueArray_c6d4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_55b7::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_u8 {
    pub data_: unique_ptr_u8_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_u8) { UniqueArray_u8::dtor(this) }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_u8_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_u32 {
    pub data_: unique_ptr_u32_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_u32) { UniqueArray_u32::dtor(this) }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_u32_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_u16 {
    pub data_: __Cr_unique_ptr_u16_array_96984,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_u16) { UniqueArray_u16::dtor(this) }
}

impl UniqueArray_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_u16_array_96984::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_OptimizingCompileTaskState {
    pub data_: unique_ptr_OptimizingCompileTaskState_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_OptimizingCompileTaskState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_OptimizingCompileTaskState) {
        UniqueArray_OptimizingCompileTaskState::dtor(this)
    }
}

impl UniqueArray_OptimizingCompileTaskState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_OptimizingCompileTaskState_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_CallSiteFeedback {
    pub data_: unique_ptr_CallSiteFeedback_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_CallSiteFeedback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_CallSiteFeedback) { UniqueArray_CallSiteFeedback::dtor(this) }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_CallSiteFeedback_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_Value {
    pub data_: unique_ptr_Value_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_Value) { UniqueArray_Value::dtor(this) }
}

impl UniqueArray_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Value_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_Unit {
    pub data_: unique_ptr_Unit_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_Unit {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_Unit) { UniqueArray_Unit::dtor(this) }
}

impl UniqueArray_Unit {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Unit_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_ValueType {
    pub data_: unique_ptr_ValueType_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_ValueType) { UniqueArray_ValueType::dtor(this) }
}

impl UniqueArray_ValueType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ValueType_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_WasmCodeRange {
    pub data_: unique_ptr_WasmCodeRange_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_WasmCodeRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_WasmCodeRange) { UniqueArray_WasmCodeRange::dtor(this) }
}

impl UniqueArray_WasmCodeRange {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_WasmCodeRange_array::dtor(&raw mut (*this).data_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_WasmDeoptEntry {
    pub data_: unique_ptr_WasmDeoptEntry_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_WasmDeoptEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_WasmDeoptEntry) { UniqueArray_WasmDeoptEntry::dtor(this) }
}

impl UniqueArray_WasmDeoptEntry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_WasmDeoptEntry_array::dtor(&raw mut (*this).data_); }
}

impl UniqueArray_i8 {
    // Allocates a new array of the specified size via the default allocator.
    // Elements in the new array are value-initialized.
    #[inline]
    pub unsafe fn New(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_i8_array(make_unique_i8_array_0(size), size);
    }
}

impl UniqueArray_c6d4 {
    #[inline]
    pub unsafe fn New(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_55b7(make_unique_a40d(size), size);
    }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn New(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_u8_array(make_unique_u8_array_0(size), size);
    }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn New(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_u32_array(make_unique_u32_array_0(size), size);
    }
}

impl UniqueArray_OptimizingCompileTaskState {
    #[inline]
    pub unsafe fn New(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_OptimizingCompileTaskState_array(make_unique_18cf(size), size);
    }
}

impl UniqueArray_WasmDeoptEntry {
    #[inline]
    pub unsafe fn New(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_WasmDeoptEntry_array(make_unique_WasmDeoptEntry_array_0(size), size);
    }
}

impl UniqueArray_u8 {
    // Allocates a new array of the specified size via the default allocator and
    // initializes all elements by assigning from `init`.
    #[inline]
    pub unsafe fn New_u8(ret: *mut Self, size: usize, init: u8) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        Self::NewForOverwrite(ret, size);
        let _arr = rt::guard(ret);
        fill_n_u8_ptr_usize_u8(Self::begin(ret), size, &raw const init);
        _arr.forget();
    }
}

impl UniqueArray_i8_ptr {
    // Allocates a new array of the specified size via the default allocator.
    // Elements in the new array are default-initialized.
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_i8_ptr_array(make_unique_for_overwrite_i8_ptr_array_0(size), size);
    }
}

impl UniqueArray_i8 {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_i8_array(make_unique_for_overwrite_i8_array_0(size), size);
    }
}

impl UniqueArray_const_u8_ptr {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_u8_ptr_array(make_unique_for_overwrite_u8_ptr_array_0(size), size);
    }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_i32_array(make_unique_for_overwrite_i32_array_0(size), size);
    }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_u8_array(make_unique_for_overwrite_u8_array_0(size), size);
    }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_u32_array(make_unique_for_overwrite_u32_array_0(size), size);
    }
}

impl UniqueArray_u16 {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_u16_array(make_unique_for_overwrite_u16_array_0(size), size);
    }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret =
            Self::new_unique_ptr_CallSiteFeedback_array(make_unique_for_overwrite_CallSiteFeedback_array_0(size), size);
    }
}

impl UniqueArray_Value {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_Value_array(make_unique_for_overwrite_Value_array_0(size), size);
    }
}

impl UniqueArray_Unit {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_Unit_array(make_unique_for_overwrite_Unit_array_0(size), size);
    }
}

impl UniqueArray_ValueType {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_ValueType_array(make_unique_for_overwrite_ValueType_array_0(size), size);
    }
}

impl UniqueArray_WasmCodeRange {
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_WasmCodeRange_array(make_unique_for_overwrite_WasmCodeRange_array_0(size), size);
    }
}

impl UniqueArray_i8 {
    // Allocates a new array containing the specified collection of values.
    #[inline]
    pub unsafe fn CopiedFrom(ret: *mut Self, data: *const i8, size: usize) {
        Self::NewForOverwrite(ret, size);
        let _result = rt::guard(ret);
        Copy__const_i8_ptr_i8_ptr(data, data.add(size), Self::begin(ret));
        _result.forget();
    }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn CopiedFrom_i32_ptr(ret: *mut Self, data: *const i32, size: usize) {
        Self::NewForOverwrite(ret, size);
        let _result = rt::guard(ret);
        Copy__const_i32_ptr_i32_ptr(data, data.add(size), Self::begin(ret));
        _result.forget();
    }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn CopiedFrom_u8_ptr(ret: *mut Self, data: *const u8, size: usize) {
        Self::NewForOverwrite(ret, size);
        let _result = rt::guard(ret);
        Copy__const_u8_ptr_u8_ptr(data, data.add(size), Self::begin(ret));
        _result.forget();
    }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn CopiedFrom(ret: *mut Self, data: *const u32, size: usize) {
        Self::NewForOverwrite(ret, size);
        let _result = rt::guard(ret);
        Copy__const_u32_ptr_u32_ptr(data, data.add(size), Self::begin(ret));
        _result.forget();
    }
}

impl UniqueArray_u16 {
    #[inline]
    pub unsafe fn CopiedFrom(ret: *mut Self, data: *const u16, size: usize) {
        Self::NewForOverwrite(ret, size);
        let _result = rt::guard(ret);
        Copy__const_u16_ptr_u16_ptr(data, data.add(size), Self::begin(ret));
        _result.forget();
    }
}

impl UniqueArray_WasmCodeRange {
    #[inline]
    pub unsafe fn CopiedFrom(ret: *mut Self, data: *const WasmCodeRange, size: usize) {
        Self::NewForOverwrite(ret, size);
        let _result = rt::guard(ret);
        Copy__2426(data, data.add(size), Self::begin(ret));
        _result.forget();
    }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn CopiedFrom(ret: *mut Self, that: span_const_u8) {
        Self::CopiedFrom_u8_ptr(ret, that.data(), that.size());
    }
}

impl UniqueArray_i8_ptr {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: __Cr_unique_ptr_i8_ptr_array_36965::new_default_delete_i8_ptr_array_0(), length_: 0 }
    }
}

impl UniqueArray_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_i8_array::new_default_delete_i8_array_0(), length_: 0 } }
}

impl UniqueArray_const_u8_ptr {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: unique_ptr_u8_ptr_array::new_default_delete_u8_ptr_array_0(), length_: 0 }
    }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: unique_ptr_const_u8_array::new_default_delete_const_u8_array_0(), length_: 0 }
    }
}

impl UniqueArray_const_u16 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: unique_ptr_const_u16_array::new_default_delete_const_u16_array_0(), length_: 0 }
    }
}

impl UniqueArray_const_WasmCodeRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_const_WasmCodeRange_array::new_d117(), length_: 0 } }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_i32_array::new_default_delete_i32_array_0(), length_: 0 } }
}

impl UniqueArray_c6d4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_55b7::new_c798(), length_: 0 } }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_u8_array::new_default_delete_u8_array_0(), length_: 0 } }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_u32_array::new_default_delete_u32_array_0(), length_: 0 } }
}

impl UniqueArray_u16 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: __Cr_unique_ptr_u16_array_96984::new_default_delete_u16_array_0(), length_: 0 }
    }
}

impl UniqueArray_OptimizingCompileTaskState {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_OptimizingCompileTaskState_array::new_79ff(), length_: 0 } }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_CallSiteFeedback_array::new_9a8f(), length_: 0 } }
}

impl UniqueArray_Value {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: unique_ptr_Value_array::new_default_delete_Value_array_0(), length_: 0 }
    }
}

impl UniqueArray_Unit {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_Unit_array::new_default_delete_Unit_array_0(), length_: 0 } }
}

impl UniqueArray_ValueType {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: unique_ptr_ValueType_array::new_default_delete_ValueType_array_0(), length_: 0 }
    }
}

impl UniqueArray_WasmCodeRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_WasmCodeRange_array::new_a4bf(), length_: 0 } }
}

impl UniqueArray_WasmDeoptEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_WasmDeoptEntry_array::new_791e(), length_: 0 } }
}

impl UniqueArray_i8 {
    // Move construction and move assignment from `UniqueArray<U>` to
    // `UniqueArray<T>`, instantiable if `std::unique_ptr<U[]>` can be converted
    // to `std::unique_ptr<T[]>`. Can also be used to convert `UniqueArray<T>` to
    // `UniqueArray<const T>`.
    // These also function as the standard move construction/assignment operator.
    // `other` is left as an empty array.
    #[inline]
    pub unsafe fn ctor_i8(this: *mut Self, other: *mut Self) {
        (*this).data_ = unique_ptr_i8_array::new_default_delete_i8_array_0();
        (*this).length_ = 0;
        Self::op_assign_i8(this, other);
    }
}

impl UniqueArray_const_i32 {
    #[inline]
    pub unsafe fn ctor_const_i32(this: *mut Self, other: *mut Self) {
        (*this).data_ = unique_ptr_const_i32_array::new_default_delete_const_i32_array_0();
        (*this).length_ = 0;
        Self::op_assign_const_i32(this, other);
    }

    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, other: *mut UniqueArray_i32) {
        (*this).data_ = unique_ptr_const_i32_array::new_default_delete_const_i32_array_0();
        (*this).length_ = 0;
        Self::op_assign_i32(this, other);
    }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn ctor_const_u8(this: *mut Self, other: *mut Self) {
        (*this).data_ = unique_ptr_const_u8_array::new_default_delete_const_u8_array_0();
        (*this).length_ = 0;
        Self::op_assign_const_u8(this, other);
    }

    #[inline]
    pub unsafe fn ctor_u8(this: *mut Self, other: *mut UniqueArray_u8) {
        (*this).data_ = unique_ptr_const_u8_array::new_default_delete_const_u8_array_0();
        (*this).length_ = 0;
        Self::op_assign_u8(this, other);
    }
}

impl UniqueArray_const_u16 {
    #[inline]
    pub unsafe fn ctor_const_u16(this: *mut Self, other: *mut Self) {
        (*this).data_ = unique_ptr_const_u16_array::new_default_delete_const_u16_array_0();
        (*this).length_ = 0;
        Self::op_assign_const_u16(this, other);
    }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn ctor_u8(this: *mut Self, other: *mut Self) {
        (*this).data_ = unique_ptr_u8_array::new_default_delete_u8_array_0();
        (*this).length_ = 0;
        Self::op_assign_u8(this, other);
    }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn ctor_u32(this: *mut Self, other: *mut Self) {
        (*this).data_ = unique_ptr_u32_array::new_default_delete_u32_array_0();
        (*this).length_ = 0;
        Self::op_assign_u32(this, other);
    }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn ctor_CallSiteFeedback(this: *mut Self, other: *mut Self) {
        (*this).data_ = unique_ptr_CallSiteFeedback_array::new_9a8f();
        (*this).length_ = 0;
        Self::op_assign_CallSiteFeedback(this, other);
    }
}

impl UniqueArray_i8 {
    #[inline]
    pub unsafe fn op_assign_i8(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_i8_array::op_assign_unique_ptr_i8_array_ref(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_const_i32 {
    #[inline]
    pub unsafe fn op_assign_const_i32(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_const_i32_array::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }

    #[inline]
    pub unsafe fn op_assign_i32(this: *mut Self, other: *mut UniqueArray_i32) -> *mut Self {
        unique_ptr_const_i32_array::op_assign_i32_array_8f93(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn op_assign_const_u8(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_const_u8_array::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }

    #[inline]
    pub unsafe fn op_assign_u8(this: *mut Self, other: *mut UniqueArray_u8) -> *mut Self {
        unique_ptr_const_u8_array::op_assign_u8_array_552d(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_const_u16 {
    #[inline]
    pub unsafe fn op_assign_const_u16(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_const_u16_array::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }

    #[inline]
    pub unsafe fn op_assign_u16(this: *mut Self, other: *mut UniqueArray_u16) -> *mut Self {
        unique_ptr_const_u16_array::op_assign_u16_array_3660(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_const_WasmCodeRange {
    #[inline]
    pub unsafe fn op_assign_WasmCodeRange(this: *mut Self, other: *mut UniqueArray_WasmCodeRange) -> *mut Self {
        unique_ptr_const_WasmCodeRange_array::op_assign_7be6(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_c6d4 {
    #[inline]
    pub unsafe fn op_assign_d6c3(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_55b7::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn op_assign_u8(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_u8_array::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn op_assign_u32(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_u32_array::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_u16 {
    #[inline]
    pub unsafe fn op_assign_u16(this: *mut Self, other: *mut Self) -> *mut Self {
        __Cr_unique_ptr_u16_array_96984::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_OptimizingCompileTaskState {
    #[inline]
    pub unsafe fn op_assign_OptimizingCompileTaskState(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_OptimizingCompileTaskState_array::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn op_assign_CallSiteFeedback(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_CallSiteFeedback_array::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_Unit {
    #[inline]
    pub unsafe fn op_assign_Unit(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_Unit_array::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_ValueType {
    #[inline]
    pub unsafe fn op_assign_ValueType(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_ValueType_array::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_i8 {
    // Returns the length of the array as a size_t.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_const_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_const_u8_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_const_u16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_const_WasmCodeRange {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_c6d4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_u16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_OptimizingCompileTaskState {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_Value {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_WasmDeoptEntry {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_i8 {
    // Returns whether or not the array is empty.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl UniqueArray_i8_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut *mut i8 { (*this).data_.get() }
}

impl UniqueArray_i8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut i8 { (*this).data_.get() }
}

impl UniqueArray_const_i32 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const i32 { (*this).data_.get() }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const u8 { (*this).data_.get() }
}

impl UniqueArray_const_WasmCodeRange {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const WasmCodeRange { (*this).data_.get() }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut i32 { (*this).data_.get() }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut u8 { (*this).data_.get() }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut u32 { (*this).data_.get() }
}

impl UniqueArray_u16 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut u16 { (*this).data_.get() }
}

impl UniqueArray_OptimizingCompileTaskState {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut OptimizingCompileTaskState { (*this).data_.get() }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut CallSiteFeedback { (*this).data_.get() }
}

impl UniqueArray_Value {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut DebugSideTable_Entry_Value { (*this).data_.get() }
}

impl UniqueArray_Unit {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut ValidateFunctionsStreamingJobData_Unit { (*this).data_.get() }
}

impl UniqueArray_ValueType {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut ValueType { (*this).data_.get() }
}

impl UniqueArray_WasmCodeRange {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut WasmCodeRange { (*this).data_.get() }
}

impl UniqueArray_WasmDeoptEntry {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut WasmDeoptEntry { (*this).data_.get() }
}

impl UniqueArray_i8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut i8 { Self::begin(this).add((*this).length_) }
}

impl UniqueArray_const_i32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const i32 { Self::begin(this).add((*this).length_) }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut u8 { Self::begin(this).add((*this).length_) }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut u32 { Self::begin(this).add((*this).length_) }
}

impl UniqueArray_OptimizingCompileTaskState {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut OptimizingCompileTaskState { Self::begin(this).add((*this).length_) }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut CallSiteFeedback { Self::begin(this).add((*this).length_) }
}

impl UniqueArray_Unit {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut ValidateFunctionsStreamingJobData_Unit {
        Self::begin(this).add((*this).length_)
    }
}

impl UniqueArray_ValueType {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut ValueType { Self::begin(this).add((*this).length_) }
}

impl UniqueArray_i8 {
    // In addition to `begin`, do provide a `data()` accessor for API
    // compatibility with other sequential containers.
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut i8 { Self::begin(this) }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { Self::begin(this) }
}

impl UniqueArray_const_WasmCodeRange {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const WasmCodeRange { Self::begin(this) }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut u8 { Self::begin(this) }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut u32 { Self::begin(this) }
}

impl UniqueArray_u16 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut u16 { Self::begin(this) }
}

impl UniqueArray_WasmDeoptEntry {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut WasmDeoptEntry { Self::begin(this) }
}

impl UniqueArray_ValueType {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator_ValueType_ptr {
        make_reverse_iterator_ValueType_ptr(Self::end(this))
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator_ValueType_ptr {
        make_reverse_iterator_ValueType_ptr(Self::begin(this))
    }
}

impl UniqueArray_i8_ptr {
    // Access individual array elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut *mut i8 { (*this).data_.op_index(index) }
}

impl UniqueArray_i8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut i8 { (*this).data_.op_index(index) }
}

impl UniqueArray_const_u8_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut *const u8 { (*this).data_.op_index(index) }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *const u8 { (*this).data_.op_index(index) }
}

impl UniqueArray_const_u16 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *const u16 { (*this).data_.op_index(index) }
}

impl UniqueArray_c6d4 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut unique_ptr_WasmFunctionCoverageData {
        unique_ptr_55b7::op_index(&raw const (*this).data_, index)
    }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut u8 { (*this).data_.op_index(index) }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut u32 { (*this).data_.op_index(index) }
}

impl UniqueArray_OptimizingCompileTaskState {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut OptimizingCompileTaskState {
        (*this).data_.op_index(index)
    }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut CallSiteFeedback {
        unique_ptr_CallSiteFeedback_array::op_index(&raw const (*this).data_, index)
    }
}

impl UniqueArray_Value {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut DebugSideTable_Entry_Value {
        (*this).data_.op_index(index)
    }
}

impl UniqueArray_WasmDeoptEntry {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut WasmDeoptEntry { (*this).data_.op_index(index) }
}

impl UniqueArray_i8 {
    // Returns a `std::span<T>` view of the data in this array.
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span_i8 { span_i8::new_i8_ptr(Self::begin(this), Self::size(this)) }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span_const_u8 {
        span_const_u8::new_const_u8_ptr(Self::begin(this), Self::size(this))
    }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span_u8 { span_u8::new_u8_ptr(Self::begin(this), Self::size(this)) }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span_u32 { span_u32::new_u32_ptr(Self::begin(this), Self::size(this)) }
}

impl UniqueArray_u16 {
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span_u16 { span_u16::new_u16_ptr(Self::begin(this), Self::size(this)) }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span_CallSiteFeedback {
        span_CallSiteFeedback::new_CallSiteFeedback_ptr(Self::begin(this), Self::size(this))
    }
}

impl UniqueArray_Value {
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> __Cr_span_Value_96650 {
        __Cr_span_Value_96650::new_Value_ptr(Self::begin(this), Self::size(this))
    }
}

impl UniqueArray_i8 {
    #[inline]
    pub unsafe fn subspan(this: *const Self, offset: usize, count: usize) -> span_i8 {
        Self::as_span(this).subspan(offset, count)
    }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn subspan(this: *const Self, offset: usize, count: usize) -> span_const_u8 {
        Self::as_span(this).subspan(offset, count)
    }
}

impl UniqueArray_i8 {
    // Releases the backing data from this array and transfers ownership to the
    // caller. This array will be empty afterwards.
    #[inline]
    pub unsafe fn ReleaseData(this: *mut Self) -> unique_ptr_i8_array {
        (*this).length_ = 0;
        unique_ptr_i8_array::new(&raw mut (*this).data_)
    }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn ReleaseData(this: *mut Self) -> unique_ptr_const_u8_array {
        (*this).length_ = 0;
        unique_ptr_const_u8_array::new(&raw mut (*this).data_)
    }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn ReleaseData(this: *mut Self) -> unique_ptr_u8_array {
        (*this).length_ = 0;
        unique_ptr_u8_array::new(&raw mut (*this).data_)
    }
}

impl UniqueArray_i8_ptr {
    #[inline]
    pub unsafe fn new_unique_ptr_i8_ptr_array(mut data: __Cr_unique_ptr_i8_ptr_array_36965, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: __Cr_unique_ptr_i8_ptr_array_36965::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_i8 {
    #[inline]
    pub unsafe fn new_unique_ptr_i8_array(mut data: unique_ptr_i8_array, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_i8_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_const_u8_ptr {
    #[inline]
    pub unsafe fn new_unique_ptr_u8_ptr_array(mut data: unique_ptr_u8_ptr_array, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_u8_ptr_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn new_unique_ptr_i32_array(mut data: unique_ptr_i32_array, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_i32_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_c6d4 {
    #[inline]
    pub unsafe fn new_unique_ptr_55b7(mut data: unique_ptr_55b7, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_55b7::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_u8 {
    #[inline]
    pub unsafe fn new_unique_ptr_u8_array(mut data: unique_ptr_u8_array, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_u8_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_u32 {
    #[inline]
    pub unsafe fn new_unique_ptr_u32_array(mut data: unique_ptr_u32_array, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_u32_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_u16 {
    #[inline]
    pub unsafe fn new_unique_ptr_u16_array(mut data: __Cr_unique_ptr_u16_array_96984, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: __Cr_unique_ptr_u16_array_96984::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_OptimizingCompileTaskState {
    #[inline]
    pub unsafe fn new_unique_ptr_OptimizingCompileTaskState_array(
        mut data: unique_ptr_OptimizingCompileTaskState_array,
        length: usize,
    ) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_OptimizingCompileTaskState_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_CallSiteFeedback {
    #[inline]
    pub unsafe fn new_unique_ptr_CallSiteFeedback_array(
        mut data: unique_ptr_CallSiteFeedback_array,
        length: usize,
    ) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_CallSiteFeedback_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_Value {
    #[inline]
    pub unsafe fn new_unique_ptr_Value_array(mut data: unique_ptr_Value_array, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_Value_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_Unit {
    #[inline]
    pub unsafe fn new_unique_ptr_Unit_array(mut data: unique_ptr_Unit_array, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_Unit_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_ValueType {
    #[inline]
    pub unsafe fn new_unique_ptr_ValueType_array(mut data: unique_ptr_ValueType_array, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_ValueType_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_WasmCodeRange {
    #[inline]
    pub unsafe fn new_unique_ptr_WasmCodeRange_array(mut data: unique_ptr_WasmCodeRange_array, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_WasmCodeRange_array::new(&raw mut data), length_: length }
    }
}

impl UniqueArray_WasmDeoptEntry {
    #[inline]
    pub unsafe fn new_unique_ptr_WasmDeoptEntry_array(
        mut data: unique_ptr_WasmDeoptEntry_array,
        length: usize,
    ) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_WasmDeoptEntry_array::new(&raw mut data), length_: length }
    }
}

#[inline]
pub unsafe fn op_eq_u32(lhs: *const UniqueArray_u32, rhs: *const UniqueArray_u32) -> bool {
    equal_u32_ptr_u32_ptr(
        UniqueArray_u32::begin(lhs),
        UniqueArray_u32::end(lhs),
        UniqueArray_u32::begin(rhs),
        UniqueArray_u32::end(rhs),
    )
}

#[inline]
pub unsafe fn op_eq_const_i32(lhs: *const UniqueArray_const_i32, rhs: span_const_i32) -> bool {
    equal_const_i32_ptr_84e4(UniqueArray_const_i32::begin(lhs), UniqueArray_const_i32::end(lhs), rhs.begin(), rhs.end())
}

// Construct a UniqueArray from a start pointer and a size.
// The data will be copied.
#[inline]
pub unsafe fn UniqueCopyOf_i32(ret: *mut UniqueArray_i32, data: *const i32, size: usize) {
    UniqueArray_i32::CopiedFrom_i32_ptr(ret, data, size);
}

#[inline]
pub unsafe fn UniqueCopyOf_u8(ret: *mut UniqueArray_u8, data: *const u8, size: usize) {
    UniqueArray_u8::CopiedFrom_u8_ptr(ret, data, size);
}

#[inline]
pub unsafe fn UniqueCopyOf_u32(ret: *mut UniqueArray_u32, data: *const u32, size: usize) {
    UniqueArray_u32::CopiedFrom(ret, data, size);
}

#[inline]
pub unsafe fn UniqueCopyOf_u16(ret: *mut UniqueArray_u16, data: *const u16, size: usize) {
    UniqueArray_u16::CopiedFrom(ret, data, size);
}

#[inline]
pub unsafe fn UniqueCopyOf_WasmCodeRange(ret: *mut UniqueArray_WasmCodeRange, data: *const WasmCodeRange, size: usize) {
    UniqueArray_WasmCodeRange::CopiedFrom(ret, data, size);
}

// Construct a UniqueArray from anything compatible with std::data and
// std::size (e.g. an array, or a container providing a `data()` and `size()`
// accessor). The data will be copied.
#[inline]
pub unsafe fn UniqueCopyOf_span_const_u8(ret: *mut UniqueArray_u8, c: span_const_u8) {
    UniqueCopyOf_u8(ret, data_span_const_u8_31(c), size_span_const_u8(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_vector_u32(ret: *mut UniqueArray_u32, c: *const vector_u32) {
    UniqueCopyOf_u32(ret, data_vector_u32(c), size_vector_u32(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_Vector_const_i32(ret: *mut UniqueArray_i32, c: Vector_const_i32) {
    UniqueCopyOf_i32(ret, data_Vector_const_i32(c), size_Vector_const_i32(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_Vector_const_u8(ret: *mut UniqueArray_u8, c: Vector_const_u8) {
    UniqueCopyOf_u8(ret, data_Vector_const_u8(c), size_Vector_const_u8(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_Vector_const_u16(ret: *mut UniqueArray_u16, c: Vector_const_u16) {
    UniqueCopyOf_u16(ret, data_Vector_const_u16(c), size_Vector_const_u16(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_Vector_const_WasmCodeRange(
    ret: *mut UniqueArray_WasmCodeRange,
    c: Vector_const_WasmCodeRange,
) {
    UniqueCopyOf_WasmCodeRange(ret, data_Vector_const_WasmCodeRange(c), size_Vector_const_WasmCodeRange(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_Vector_u8(ret: *mut UniqueArray_u8, c: Vector_u8) {
    UniqueCopyOf_u8(ret, data_Vector_u8(c), size_Vector_u8(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_ZoneVector_u8(ret: *mut UniqueArray_u8, c: *const ZoneVector_u8) {
    UniqueCopyOf_u8(ret, data_ZoneVector_u8_31(c), size_ZoneVector_u8(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_ZoneBuffer(ret: *mut UniqueArray_u8, c: *const ZoneBuffer) {
    UniqueCopyOf_u8(ret, data_ZoneBuffer(c), size_ZoneBuffer(c));
}

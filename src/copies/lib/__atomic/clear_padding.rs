//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/clear_padding.h

use crate::src::base::enum_set::EnumSet_Flag_u16;
use crate::src::copies::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_0ffb8,
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_18d03,
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_1ae26,
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_3b2d5,
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_c5952,
    __cxx_atomic_compare_exchange_strong_215e_Lambda, __cxx_atomic_compare_exchange_strong_Hash_Lambda,
    __cxx_atomic_compare_exchange_strong_Status_Lambda, __cxx_atomic_compare_exchange_strong_V8StartupState_Lambda,
    __cxx_atomic_compare_exchange_strong_bool_Lambda, __cxx_atomic_compare_exchange_strong_i32_Lambda,
    __cxx_atomic_compare_exchange_strong_u16_Lambda, __cxx_atomic_compare_exchange_strong_usize_Lambda,
    __cxx_atomic_compare_exchange_weak_1ffd_Lambda, __cxx_atomic_compare_exchange_weak_6856_Lambda,
    __cxx_atomic_compare_exchange_weak_EnumSet_Flag_u16_Lambda, __cxx_atomic_compare_exchange_weak_Unit_ptr_Lambda,
    __cxx_atomic_compare_exchange_weak_WasmDetectedFeatures_Lambda, __cxx_atomic_compare_exchange_weak_f64_Lambda,
    __cxx_atomic_compare_exchange_weak_f94f_Lambda, __cxx_atomic_compare_exchange_weak_i32_Lambda,
    __cxx_atomic_compare_exchange_weak_isize_Lambda, __cxx_atomic_compare_exchange_weak_u32_Lambda,
    __cxx_atomic_compare_exchange_weak_u8_Lambda, __cxx_atomic_compare_exchange_weak_usize_Lambda,
};
use crate::src::init::v8::V8StartupState;
use crate::src::objects::name::Name_Hash;
use crate::src::sandbox::segmented_table::{
    SegmentedTable_63dc_FreelistHead, SegmentedTable_6649_FreelistHead,
    SegmentedTable_JSDispatchEntry_536870912_FreelistHead, SegmentedTable_b8f1_FreelistHead,
    SegmentedTable_f810_FreelistHead,
};
use crate::src::sandbox::tagged_payload::{
    TaggedPayload_1ede, TaggedPayload_TrustedPointerTaggingScheme, TaggedPayload_c6e9,
};
use crate::src::tasks::cancelable_task::Cancelable_Status;
use crate::src::wasm::module_compiler::ValidateFunctionsStreamingJobData_Unit;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;

// clang fails to inline the function when the memory order is a constant
#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_bool_bool_Lambda_0(
    __expected: *mut bool,
    __value: bool,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_bool_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_bool_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_f64_f64_Lambda_0(
    __expected: *mut f64,
    __value: f64,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_f64_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_f64_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __Cr___atomic_cas_with_clear_padding_i32_i32_Lambda_0_i32_ptr_i32_Lambda_ref_45_e4efd(
    __expected: *mut i32,
    __value: i32,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_i32_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_i32_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __Cr___atomic_cas_with_clear_padding_i32_i32_Lambda_0_i32_ptr_i32_Lambda_ref_45_bd5b5(
    __expected: *mut i32,
    __value: i32,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_i32_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_i32_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_isize_isize_Lambda_0(
    __expected: *mut isize,
    __value: isize,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_isize_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_isize_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_u8_u8_Lambda_0(
    __expected: *mut u8,
    __value: u8,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_u8_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_u8_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_u32_u32_Lambda_0(
    __expected: *mut u32,
    __value: u32,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_u32_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_u32_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __Cr___atomic_cas_with_clear_padding_usize_usize_Lambda_0_usize_ptr_usize_Lambda_ref_45_48773(
    __expected: *mut usize,
    __value: usize,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_usize_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_usize_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __Cr___atomic_cas_with_clear_padding_usize_usize_Lambda_0_usize_ptr_usize_Lambda_ref_45_97601(
    __expected: *mut usize,
    __value: usize,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_usize_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_usize_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_u16_u16_Lambda_0(
    __expected: *mut u16,
    __value: u16,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_u16_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_u16_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_EnumSet_Flag_u16_7e10(
    __expected: *mut EnumSet_Flag_u16,
    __value: EnumSet_Flag_u16,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_EnumSet_Flag_u16_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_EnumSet_Flag_u16_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_V8StartupState_e9ea(
    __expected: *mut V8StartupState,
    __value: V8StartupState,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_V8StartupState_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_V8StartupState_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_Status_Status_Lambda_0(
    __expected: *mut Cancelable_Status,
    __value: Cancelable_Status,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_Status_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_Status_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_Hash_Hash_Lambda_0(
    __expected: *mut Name_Hash,
    __value: Name_Hash,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_Hash_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_Hash_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_FreelistHead_fc4c(
    __expected: *mut SegmentedTable_f810_FreelistHead,
    __value: SegmentedTable_f810_FreelistHead,
    __cas_func: *mut __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_1ae26,
) -> bool {
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_1ae26::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_FreelistHead_5d59(
    __expected: *mut SegmentedTable_63dc_FreelistHead,
    __value: SegmentedTable_63dc_FreelistHead,
    __cas_func: *mut __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_0ffb8,
) -> bool {
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_0ffb8::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_FreelistHead_668f(
    __expected: *mut SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
    __value: SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
    __cas_func: *mut __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_c5952,
) -> bool {
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_c5952::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_FreelistHead_6be6(
    __expected: *mut SegmentedTable_6649_FreelistHead,
    __value: SegmentedTable_6649_FreelistHead,
    __cas_func: *mut __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_18d03,
) -> bool {
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_18d03::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_FreelistHead_79fd(
    __expected: *mut SegmentedTable_b8f1_FreelistHead,
    __value: SegmentedTable_b8f1_FreelistHead,
    __cas_func: *mut __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_3b2d5,
) -> bool {
    __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_3b2d5::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_9326(
    __expected: *mut TaggedPayload_1ede,
    __value: TaggedPayload_1ede,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_1ffd_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_1ffd_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_ed1c(
    __expected: *mut TaggedPayload_c6e9,
    __value: TaggedPayload_c6e9,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_215e_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_215e_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_c501(
    __expected: *mut TaggedPayload_c6e9,
    __value: TaggedPayload_c6e9,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_f94f_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_f94f_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_7dff(
    __expected: *mut TaggedPayload_TrustedPointerTaggingScheme,
    __value: TaggedPayload_TrustedPointerTaggingScheme,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_6856_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_6856_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_Unit_ptr_Unit_ptr_Lambda_0(
    __expected: *mut *mut ValidateFunctionsStreamingJobData_Unit,
    __value: *mut ValidateFunctionsStreamingJobData_Unit,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_Unit_ptr_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_Unit_ptr_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_9e4b(
    __expected: *mut WasmDetectedFeatures,
    __value: WasmDetectedFeatures,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_WasmDetectedFeatures_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_WasmDetectedFeatures_Lambda::call(__cas_func, __expected, __value)
}

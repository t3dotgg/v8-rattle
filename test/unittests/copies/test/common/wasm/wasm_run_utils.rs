// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__utility::empty::__empty;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::{
    ReadLittleEndianValue_u16, ReadLittleEndianValue_u32, ReadLittleEndianValue_u8, ReadLittleEndianValue_usize,
    WriteLittleEndianValue_u32, WriteLittleEndianValue_usize,
};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{
    VectorOf_array_DirectHandle_Object_1_ref, VectorOf_array_DirectHandle_Object_2_ref, Vector_MachineType,
};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::allocation_type;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::array::{array_DirectHandle_Object_1, array_DirectHandle_Object_2};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle_Object;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{Cast_BigInt_Object_Tagged, Cast_Number_Object_Tagged};
use crate::src::objects::heap_object::IsBigInt;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::wasm::wasm_module::AddressType;
use crate::test_::common::c_signature::{
    MachineTypeForC_f32, MachineTypeForC_f64, MachineTypeForC_i16, MachineTypeForC_i32, MachineTypeForC_i8,
    MachineTypeForC_isize, MachineTypeForC_u16, MachineTypeForC_u32, MachineTypeForC_u8, MachineTypeForC_usize,
    MachineTypeForC_void,
};
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::common::copies::src::base::memory::ReadLittleEndianValue_i32;
use crate::test_::common::wasm::wasm_run_utils::{
    IsSameNan, IsSameNan_f64, ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder,
    WasmFunctionCompiler, WasmRunnerBase,
};
use crate::test_::shared::copies::lib::array::{array_DirectHandle_Object_0, array_MachineType_0, array_MachineType_2};
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_f64_i32, CmpEQImpl_f64_u32};
use crate::test_::shared::copies::src::base::vector::VectorOf_array_DirectHandle_Object_0_ref;
use crate::test_::shared::copies::test_::common::wasm::wasm_run_utils::CommonWasmRunner_i32_i32_i32;
use crate::test_::unittests::copies::lib::array::{
    array_DirectHandle_Object_3, array_DirectHandle_Object_4, array_MachineType_1, array_MachineType_3,
    array_MachineType_32, array_MachineType_4,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_f64_f32;
use crate::test_::unittests::copies::src::base::memory::{
    ReadLittleEndianValue_f32, ReadLittleEndianValue_f64, ReadLittleEndianValue_i16, ReadLittleEndianValue_i8,
    ReadLittleEndianValue_isize, WriteLittleEndianValue_f32, WriteLittleEndianValue_f64, WriteLittleEndianValue_i16,
    WriteLittleEndianValue_i32, WriteLittleEndianValue_i8, WriteLittleEndianValue_isize, WriteLittleEndianValue_u16,
    WriteLittleEndianValue_u8,
};
use crate::test_::unittests::copies::src::base::vector::{
    VectorOf_array_DirectHandle_Object_3_ref, VectorOf_array_DirectHandle_Object_4_ref,
};

impl TestingModuleBuilder {
    #[inline]
    pub unsafe fn AddMemoryElems_f64(this: *mut Self, count: u32, address_type: AddressType) -> *mut f64 {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<f64>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_f64(this)
    }

    #[inline]
    pub unsafe fn AddMemoryElems_f32(this: *mut Self, count: u32, address_type: AddressType) -> *mut f32 {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<f32>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_f32(this)
    }

    #[inline]
    pub unsafe fn AddMemoryElems_i32(this: *mut Self, count: u32, address_type: AddressType) -> *mut i32 {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<i32>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_i32(this)
    }

    #[inline]
    pub unsafe fn AddMemoryElems_isize(this: *mut Self, count: u32, address_type: AddressType) -> *mut isize {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<isize>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_isize(this)
    }

    #[inline]
    pub unsafe fn AddMemoryElems_i16(this: *mut Self, count: u32, address_type: AddressType) -> *mut i16 {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<i16>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_i16(this)
    }

    #[inline]
    pub unsafe fn AddMemoryElems_i8(this: *mut Self, count: u32, address_type: AddressType) -> *mut i8 {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<i8>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_i8(this)
    }

    #[inline]
    pub unsafe fn AddMemoryElems_u8(this: *mut Self, count: u32, address_type: AddressType) -> *mut u8 {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<u8>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_u8(this)
    }

    #[inline]
    pub unsafe fn AddMemoryElems_u32(this: *mut Self, count: u32, address_type: AddressType) -> *mut u32 {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<u32>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_u32(this)
    }

    #[inline]
    pub unsafe fn AddMemoryElems_usize(this: *mut Self, count: u32, address_type: AddressType) -> *mut usize {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<usize>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_usize(this)
    }

    #[inline]
    pub unsafe fn AddMemoryElems_u16(this: *mut Self, count: u32, address_type: AddressType) -> *mut u16 {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<u16>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_u16(this)
    }

    #[inline]
    pub unsafe fn AddMemoryElems_Simd128(this: *mut Self, count: u32, address_type: AddressType) -> *mut Simd128 {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<Simd128>() as u32),
            SharedFlag::base_new_bool_ref_758fd(false),
            address_type,
            optional_usize::new(),
        );
        Self::raw_mem_start_Simd128(this)
    }

    #[inline]
    pub unsafe fn raw_mem_start_f64(this: *const Self) -> *mut f64 { (*this).mem0_start_ as *mut f64 }

    #[inline]
    pub unsafe fn raw_mem_start_f32(this: *const Self) -> *mut f32 { (*this).mem0_start_ as *mut f32 }

    #[inline]
    pub unsafe fn raw_mem_start_i32(this: *const Self) -> *mut i32 { (*this).mem0_start_ as *mut i32 }

    #[inline]
    pub unsafe fn raw_mem_start_isize(this: *const Self) -> *mut isize { (*this).mem0_start_ as *mut isize }

    #[inline]
    pub unsafe fn raw_mem_start_i16(this: *const Self) -> *mut i16 { (*this).mem0_start_ as *mut i16 }

    #[inline]
    pub unsafe fn raw_mem_start_i8(this: *const Self) -> *mut i8 { (*this).mem0_start_ as *mut i8 }

    #[inline]
    pub unsafe fn raw_mem_start_u8(this: *const Self) -> *mut u8 { (*this).mem0_start_ }

    #[inline]
    pub unsafe fn raw_mem_start_u32(this: *const Self) -> *mut u32 { (*this).mem0_start_ as *mut u32 }

    #[inline]
    pub unsafe fn raw_mem_start_usize(this: *const Self) -> *mut usize { (*this).mem0_start_ as *mut usize }

    #[inline]
    pub unsafe fn raw_mem_start_u16(this: *const Self) -> *mut u16 { (*this).mem0_start_ as *mut u16 }

    #[inline]
    pub unsafe fn raw_mem_start_Simd128(this: *const Self) -> *mut Simd128 { (*this).mem0_start_ as *mut Simd128 }

    #[inline]
    pub unsafe fn raw_mem_end_u8(this: *const Self) -> *mut u8 {
        (*this).mem0_start_.offset((*this).mem0_size_ as isize)
    }

    #[inline]
    pub unsafe fn raw_mem_at_u8(this: *mut Self, i: i32) -> u8 {
        Self::ReadMemory_u8(this, (*this).mem0_start_.offset(i as isize))
    }

    #[inline]
    pub unsafe fn raw_val_at_i32(this: *mut Self, i: i32) -> i32 {
        Self::ReadMemory_i32(this, (*this).mem0_start_.offset(i as isize) as *mut i32)
    }

    #[inline]
    pub unsafe fn WriteMemory_f64(this: *mut Self, p: *mut f64, val: f64) {
        WriteLittleEndianValue_f64(p as usize, val);
    }

    #[inline]
    pub unsafe fn WriteMemory_f32(this: *mut Self, p: *mut f32, val: f32) {
        WriteLittleEndianValue_f32(p as usize, val);
    }

    #[inline]
    pub unsafe fn WriteMemory_i32(this: *mut Self, p: *mut i32, val: i32) {
        WriteLittleEndianValue_i32(p as usize, val);
    }

    #[inline]
    pub unsafe fn WriteMemory_isize(this: *mut Self, p: *mut isize, val: isize) {
        WriteLittleEndianValue_isize(p as usize, val);
    }

    #[inline]
    pub unsafe fn WriteMemory_i16(this: *mut Self, p: *mut i16, val: i16) {
        WriteLittleEndianValue_i16(p as usize, val);
    }

    #[inline]
    pub unsafe fn WriteMemory_i8(this: *mut Self, p: *mut i8, val: i8) { WriteLittleEndianValue_i8(p as usize, val); }

    #[inline]
    pub unsafe fn WriteMemory_u8(this: *mut Self, p: *mut u8, val: u8) { WriteLittleEndianValue_u8(p as usize, val); }

    #[inline]
    pub unsafe fn WriteMemory_u32(this: *mut Self, p: *mut u32, val: u32) {
        WriteLittleEndianValue_u32(p as usize, val);
    }

    #[inline]
    pub unsafe fn WriteMemory_usize(this: *mut Self, p: *mut usize, val: usize) {
        WriteLittleEndianValue_usize(p as usize, val);
    }

    #[inline]
    pub unsafe fn WriteMemory_u16(this: *mut Self, p: *mut u16, val: u16) {
        WriteLittleEndianValue_u16(p as usize, val);
    }

    #[inline]
    pub unsafe fn ReadMemory_f64(this: *mut Self, p: *mut f64) -> f64 { ReadLittleEndianValue_f64(p as usize) }

    #[inline]
    pub unsafe fn ReadMemory_f32(this: *mut Self, p: *mut f32) -> f32 { ReadLittleEndianValue_f32(p as usize) }

    #[inline]
    pub unsafe fn ReadMemory_i32(this: *mut Self, p: *mut i32) -> i32 { ReadLittleEndianValue_i32(p as usize) }

    #[inline]
    pub unsafe fn ReadMemory_isize(this: *mut Self, p: *mut isize) -> isize { ReadLittleEndianValue_isize(p as usize) }

    #[inline]
    pub unsafe fn ReadMemory_i16(this: *mut Self, p: *mut i16) -> i16 { ReadLittleEndianValue_i16(p as usize) }

    #[inline]
    pub unsafe fn ReadMemory_i8(this: *mut Self, p: *mut i8) -> i8 { ReadLittleEndianValue_i8(p as usize) }

    #[inline]
    pub unsafe fn ReadMemory_u8(this: *mut Self, p: *mut u8) -> u8 { ReadLittleEndianValue_u8(p as usize) }

    #[inline]
    pub unsafe fn ReadMemory_u32(this: *mut Self, p: *mut u32) -> u32 { ReadLittleEndianValue_u32(p as usize) }

    #[inline]
    pub unsafe fn ReadMemory_usize(this: *mut Self, p: *mut usize) -> usize { ReadLittleEndianValue_usize(p as usize) }

    #[inline]
    pub unsafe fn ReadMemory_u16(this: *mut Self, p: *mut u16) -> u16 { ReadLittleEndianValue_u16(p as usize) }
}

impl WasmRunnerBase {
    // Resets the state for building the next function.
    // The main function called will always be the first function.
    #[inline]
    pub unsafe fn NewFunction_f64_f64_f64_f64_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_f64_f64_f64_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_f64_f64_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_f64_f64_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_f64_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_f64_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_i32_isize_f32_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_i32_isize_f32_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_f32_f32_f32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_f32_f32_f32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_f32_f32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_f32_f32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_f32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_f32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f64_f64_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f64_f64_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f64_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f64_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f32_f32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f32_f32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i32_i32_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32_i32_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i32_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i32_i32_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32_i32_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i32_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_isize_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_isize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i16_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i16_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i16_i16(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i16_i16(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i16(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i16(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i8_i16(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i8_i16(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i8_i8_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i8_i8_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i8_i8(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i8_i8(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i8(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i8(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u8_u8(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u8_u8(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u8_u16(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u8_u16(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u32_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u32_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u16_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u16_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u16_u16(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u16_u16(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_i32_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_i32_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_isize_isize_isize_isize(
        this: *mut Self,
        name: *const i8,
    ) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_isize_isize_isize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_isize_isize_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_isize_isize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_isize_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_isize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i8(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i8(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_u32_u32_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_u32_u32_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_u32_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_u32_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_usize_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_usize_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_usize_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_usize_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_void_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_void_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_void(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_void(this), name)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_f64_f64_f64_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_4 {
            __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_f64()],
        };
        let param_vec = Vector_MachineType::new(
            array_MachineType_4::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_f64_f64_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_3 { __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_3::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_f64_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f64()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_i32_isize_f32_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_4 {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_isize(), MachineTypeForC_f32(), MachineTypeForC_f64()],
        };
        let param_vec = Vector_MachineType::new(
            array_MachineType_4::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_isize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_usize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_usize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_0 { __elems_: [__empty { _empty: 0 }; 2] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_0::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_f32_f32_f32_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_4 {
            __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32(), MachineTypeForC_f32(), MachineTypeForC_f32()],
        };
        let param_vec = Vector_MachineType::new(
            array_MachineType_4::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_f32_f32_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_3 { __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32(), MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_3::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_f32_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_i32_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_isize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_usize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_usize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_0 { __elems_: [__empty { _empty: 0 }; 2] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_0::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f64_f64_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_3 { __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_f64()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_3::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f64_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f64()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f32_f32_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_3 { __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32(), MachineTypeForC_f32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_3::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f32_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32_i32_i32_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_4 {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_i32()],
        };
        let param_vec = Vector_MachineType::new(
            array_MachineType_4::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32_i32_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_3 { __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_3::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32_i32_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_3 { __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_isize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_3::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_2 { __elems_: [MachineTypeForC_i32(), MachineTypeForC_isize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_isize_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_2 { __elems_: [MachineTypeForC_isize(), MachineTypeForC_isize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_isize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i16_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_i16(), MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i16_i16(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_i16(), MachineTypeForC_i16()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i16(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_i16()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i8_i16(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_i8(), MachineTypeForC_i16()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i8_i8_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_3 { __elems_: [MachineTypeForC_i8(), MachineTypeForC_i8(), MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_3::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i8_i8(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_i8(), MachineTypeForC_i8()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i8(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_i8()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u8_u8(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_u8(), MachineTypeForC_u8()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u8_u16(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_u8(), MachineTypeForC_u16()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u32_u32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_u32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u16_u32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_u16(), MachineTypeForC_u32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u16_u16(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_u16(), MachineTypeForC_u16()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f64()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_i32_i32_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_3 { __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_3::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_isize_97bc(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_32 {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
            ],
        };
        let param_vec = Vector_MachineType::new(
            array_MachineType_32::data(&raw mut param_machine_types),
            array_MachineType_32::size(&raw const param_machine_types),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_isize_isize_isize_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_4 {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
            ],
        };
        let param_vec = Vector_MachineType::new(
            array_MachineType_4::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_isize_isize_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_3 {
            __elems_: [MachineTypeForC_isize(), MachineTypeForC_isize(), MachineTypeForC_isize()],
        };
        let param_vec = Vector_MachineType::new(
            array_MachineType_3::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_isize_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_2 { __elems_: [MachineTypeForC_isize(), MachineTypeForC_isize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_isize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_u32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_u32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_usize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_usize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_0 { __elems_: [__empty { _empty: 0 }; 2] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_0::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i8(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_0 { __elems_: [__empty { _empty: 0 }; 2] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_0::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i8(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f64()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_u32_u32_u32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_3 { __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32(), MachineTypeForC_u32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_3::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_u32_u32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_u32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_u32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_usize_usize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_2 { __elems_: [MachineTypeForC_usize(), MachineTypeForC_usize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_usize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_usize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_0 { __elems_: [__empty { _empty: 0 }; 2] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_0::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_f64(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f64()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_f32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_f32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_isize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_isize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_usize_usize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types =
            array_MachineType_2 { __elems_: [MachineTypeForC_usize(), MachineTypeForC_usize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_usize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_usize()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_0 { __elems_: [__empty { _empty: 0 }; 2] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_0::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_void_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_1 { __elems_: [MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_1::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_void(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_void(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_0 { __elems_: [__empty { _empty: 0 }; 2] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_0::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_void(), param_vec)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f64_f64_f64_f64_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f64_f64_f64_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f64_f64_f64_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f64_f64_f64_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f64_f64_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f64_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f64_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f64_f32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f64_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f64_i32_isize_f32_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f64_i32_isize_f32_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f64_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f64_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f64_usize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f64_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f32_f32_f32_f32_f32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f32_f32_f32_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f32_f32_f32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f32_f32_f32 {
    pub base: WasmRunnerBase,
}

impl rt::Destroy for CommonWasmRunner_f32_f32_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner_f32_f32_f32) { CommonWasmRunner_f32_f32_f32::dtor(this) }
}

impl CommonWasmRunner_f32_f32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f32_f32 {
    pub base: WasmRunnerBase,
}

impl rt::Destroy for CommonWasmRunner_f32_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner_f32_f32) { CommonWasmRunner_f32_f32::dtor(this) }
}

impl CommonWasmRunner_f32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f32_i32_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f32_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f32_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f32_usize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_f32_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_f32 {
    pub base: WasmRunnerBase,
}

impl rt::Destroy for CommonWasmRunner_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner_f32) { CommonWasmRunner_f32::dtor(this) }
}

impl CommonWasmRunner_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_f64_f64_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_f64_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_f32_f32_f32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_f32_f32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_f32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_f32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i32_i32_i32_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i32_i32_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i32_i32_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i32_i32_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i32_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i32_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_isize_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i16_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i16_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i16_i16 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i16_i16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i16 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i8_i16 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i8_i16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i8_i8_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i8_i8_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i8_i8 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i8_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i8 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_u8_u8 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_u8_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_u8_u16 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_u8_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_u32_u32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_u32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_u16_u32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_u16_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_u16_u16 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_u16_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize_f32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize_i32_i32_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize_i32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize_isize_isize_isize_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize_isize_isize_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize_isize_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize_u32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize_usize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i8 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_u32_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_u32_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_u32_f32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_u32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_u32_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_u32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_u32_u32_u32_u32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_u32_u32_u32 {
    pub base: WasmRunnerBase,
}

impl rt::Destroy for CommonWasmRunner_u32_u32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner_u32_u32_u32) { CommonWasmRunner_u32_u32_u32::dtor(this) }
}

impl CommonWasmRunner_u32_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_u32_u32 {
    pub base: WasmRunnerBase,
}

impl rt::Destroy for CommonWasmRunner_u32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner_u32_u32) { CommonWasmRunner_u32_u32::dtor(this) }
}

impl CommonWasmRunner_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_u32_usize_usize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_u32_usize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_u32_usize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_u32_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_u32 {
    pub base: WasmRunnerBase,
}

impl rt::Destroy for CommonWasmRunner_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner_u32) { CommonWasmRunner_u32::dtor(this) }
}

impl CommonWasmRunner_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_usize_f64 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_usize_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_usize_f32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_usize_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_usize_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_usize_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_usize_isize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_usize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_usize_usize_usize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_usize_usize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_usize_usize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_usize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_usize {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_void_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_void_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_void {
    pub base: WasmRunnerBase,
}

impl rt::Destroy for CommonWasmRunner_void {
    #[inline(always)]
    unsafe fn destroy(this: *mut CommonWasmRunner_void) { CommonWasmRunner_void::dtor(this) }
}

impl CommonWasmRunner_void {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

impl CommonWasmRunner_f64_f64_f64_f64_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f64_f64_f64_f64_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f64_f64_f64_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f64_f64_f64_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f64_f64_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f64_f64_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f64_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f64_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f64_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f64_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f64_i32_isize_f32_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f64_i32_isize_f32_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f64_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f64_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f64_usize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f64_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f32_f32_f32_f32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f32_f32_f32_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f32_f32_f32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f32_f32_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f32_f32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f32_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f32_i32_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f32_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f32_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f32_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f32_usize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f32_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_f64_f64_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_f64_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_f64_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_f32_f32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_f32_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_f32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i32_i32_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i32_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i32_i32_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i32_i32_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i32_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i32_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_isize_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_isize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i16_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i16_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i16_i16 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i16_i16(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i16 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i16(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i8_i16 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i8_i16(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i8_i8_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i8_i8_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i8_i8 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i8_i8(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_i8 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i8(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_u8_u8 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_u8_u8(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_u8_u16 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_u8_u16(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_u32_u32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_u32_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_u32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_u16_u32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_u16_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32_u16_u16 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_u16_u16(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize_i32_i32_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize_i32_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize_isize_isize_isize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize_isize_isize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize_isize_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize_isize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize_u32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize_usize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i8 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i8(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_u32_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_u32_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_u32_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_u32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_u32_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_u32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_u32_u32_u32_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_u32_u32_u32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_u32_u32_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_u32_u32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_u32_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_u32_usize_usize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_u32_usize_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_u32_usize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_u32_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_u32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_usize_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_usize_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_usize_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_usize_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_usize_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_usize_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_usize_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_usize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_usize_usize_usize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_usize_usize_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_usize_usize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_usize_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_usize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_void_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_void_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_void {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_void(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f64_f64_f64_f64_f64 {
    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_f64_f64_f64_i32 {
    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t))
    }

    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_f64_f64_f64 {
    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_f64_f64 {
    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_f64_isize {
    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_f64_usize {
    #[inline]
    pub unsafe fn MakeParam_usize(this: *mut Self, t: usize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromUint64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_f32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t as f64))
    }
}

impl CommonWasmRunner_f32_f32_f32_i32 {
    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t as f64))
    }

    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_f32_f32_f32 {
    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t as f64))
    }
}

impl CommonWasmRunner_f32_f32 {
    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t as f64))
    }
}

impl CommonWasmRunner_f32_i32_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_f32_isize {
    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_f32_usize {
    #[inline]
    pub unsafe fn MakeParam_usize(this: *mut Self, t: usize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromUint64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_i32_f64_f64 {
    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_i32_f64 {
    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t as f64))
    }
}

impl CommonWasmRunner_i32_f32_f32 {
    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t as f64))
    }
}

impl CommonWasmRunner_i32_f32 {
    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t as f64))
    }
}

impl CommonWasmRunner_i32_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_i32_i32_i32_isize {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }

    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_i32_i32_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_i32_i32_isize {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }

    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_i32_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_i32_isize_isize {
    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_i32_isize {
    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_i32_i16_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }

    #[inline]
    pub unsafe fn MakeParam_i16(this: *mut Self, t: i16) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            t as i32,
        ))
    }
}

impl CommonWasmRunner_i32_i16_i16 {
    #[inline]
    pub unsafe fn MakeParam_i16(this: *mut Self, t: i16) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            t as i32,
        ))
    }
}

impl CommonWasmRunner_i32_i16 {
    #[inline]
    pub unsafe fn MakeParam_i16(this: *mut Self, t: i16) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            t as i32,
        ))
    }
}

impl CommonWasmRunner_i32_i8_i16 {
    #[inline]
    pub unsafe fn MakeParam_i16(this: *mut Self, t: i16) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            t as i32,
        ))
    }

    #[inline]
    pub unsafe fn MakeParam_i8(this: *mut Self, t: i8) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            t as i32,
        ))
    }
}

impl CommonWasmRunner_i32_i8_i8_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }

    #[inline]
    pub unsafe fn MakeParam_i8(this: *mut Self, t: i8) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            t as i32,
        ))
    }
}

impl CommonWasmRunner_i32_i8_i8 {
    #[inline]
    pub unsafe fn MakeParam_i8(this: *mut Self, t: i8) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            t as i32,
        ))
    }
}

impl CommonWasmRunner_i32_i8 {
    #[inline]
    pub unsafe fn MakeParam_i8(this: *mut Self, t: i8) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            factory as *mut FactoryBase_Factory,
            t as i32,
        ))
    }
}

impl CommonWasmRunner_i32_u8_u8 {
    #[inline]
    pub unsafe fn MakeParam_u8(this: *mut Self, t: u8) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t as u32,
        ))
    }
}

impl CommonWasmRunner_i32_u8_u16 {
    #[inline]
    pub unsafe fn MakeParam_u8(this: *mut Self, t: u8) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t as u32,
        ))
    }

    #[inline]
    pub unsafe fn MakeParam_u16(this: *mut Self, t: u16) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t as u32,
        ))
    }
}

impl CommonWasmRunner_i32_u32_u32 {
    #[inline]
    pub unsafe fn MakeParam_u32(this: *mut Self, t: u32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t,
        ))
    }
}

impl CommonWasmRunner_i32_u32 {
    #[inline]
    pub unsafe fn MakeParam_u32(this: *mut Self, t: u32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t,
        ))
    }
}

impl CommonWasmRunner_i32_u16_u32 {
    #[inline]
    pub unsafe fn MakeParam_u32(this: *mut Self, t: u32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t,
        ))
    }

    #[inline]
    pub unsafe fn MakeParam_u16(this: *mut Self, t: u16) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t as u32,
        ))
    }
}

impl CommonWasmRunner_i32_u16_u16 {
    #[inline]
    pub unsafe fn MakeParam_u16(this: *mut Self, t: u16) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t as u32,
        ))
    }
}

impl CommonWasmRunner_isize_f64 {
    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_isize_f32 {
    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t as f64))
    }
}

impl CommonWasmRunner_isize_i32_i32_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_isize_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_isize_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_isize_isize_isize {
    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_isize_isize {
    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_isize_u32 {
    #[inline]
    pub unsafe fn MakeParam_u32(this: *mut Self, t: u32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t,
        ))
    }
}

impl CommonWasmRunner_isize_usize {
    #[inline]
    pub unsafe fn MakeParam_usize(this: *mut Self, t: usize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromUint64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_u32_f64 {
    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_u32_f32 {
    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t as f64))
    }
}

impl CommonWasmRunner_u32_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn MakeParam_u32(this: *mut Self, t: u32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t,
        ))
    }
}

impl CommonWasmRunner_u32_u32_u32 {
    #[inline]
    pub unsafe fn MakeParam_u32(this: *mut Self, t: u32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t,
        ))
    }
}

impl CommonWasmRunner_u32_u32 {
    #[inline]
    pub unsafe fn MakeParam_u32(this: *mut Self, t: u32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            t,
        ))
    }
}

impl CommonWasmRunner_u32_usize_usize {
    #[inline]
    pub unsafe fn MakeParam_usize(this: *mut Self, t: usize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromUint64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_u32_usize {
    #[inline]
    pub unsafe fn MakeParam_usize(this: *mut Self, t: usize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromUint64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_usize_f64 {
    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_usize_f32 {
    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(factory as *mut FactoryBase_Factory, t as f64))
    }
}

impl CommonWasmRunner_usize_i32 {
    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle_Object {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(factory as *mut FactoryBase_Factory, t))
    }
}

impl CommonWasmRunner_usize_isize {
    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_usize_usize_usize {
    #[inline]
    pub unsafe fn MakeParam_usize(this: *mut Self, t: usize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromUint64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_usize_usize {
    #[inline]
    pub unsafe fn MakeParam_usize(this: *mut Self, t: usize) -> DirectHandle_Object {
        DirectHandle_Object::new_BigInt(BigInt::FromUint64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }
}

impl CommonWasmRunner_f64_f64_f64_f64_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f64, p_2: f64, p_3: f64, p_4: f64) -> f64 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_4 {
            __elems_: [
                Self::MakeParam_f64(this, p),
                Self::MakeParam_f64(this, p_2),
                Self::MakeParam_f64(this, p_3),
                Self::MakeParam_f64(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_4_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunner_f64_f64_f64_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f64, p_2: f64, p_3: i32) -> f64 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_f64(this, p), Self::MakeParam_f64(this, p_2), Self::MakeParam_i32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_3_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunner_f64_f64_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f64, p_2: f64) -> f64 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_f64(this, p), Self::MakeParam_f64(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunner_f64_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f64) -> f64 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f64(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunner_f64_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: isize) -> f64 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_isize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunner_f64_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: usize) -> f64 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_usize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunner_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> f64 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_0 { __elems_: [__empty { _empty: 0 }; 8] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunner_f32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32, p_2: f32, p_3: f32, p_4: f32) -> f32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_4 {
            __elems_: [
                Self::MakeParam_f32(this, p),
                Self::MakeParam_f32(this, p_2),
                Self::MakeParam_f32(this, p_3),
                Self::MakeParam_f32(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_4_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner_f32_f32_f32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32, p_2: f32, p_3: i32) -> f32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_f32(this, p), Self::MakeParam_f32(this, p_2), Self::MakeParam_i32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_3_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner_f32_f32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32, p_2: f32) -> f32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_f32(this, p), Self::MakeParam_f32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner_f32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32) -> f32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner_f32_i32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32, p_2: i32) -> f32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_i32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner_f32_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: isize) -> f32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_isize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner_f32_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: usize) -> f32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_usize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> f32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_0 { __elems_: [__empty { _empty: 0 }; 8] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f64, p_2: f64, p_3: f64) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_f64(this, p), Self::MakeParam_f64(this, p_2), Self::MakeParam_f64(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_3_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_f64_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f64, p_2: f64) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_f64(this, p), Self::MakeParam_f64(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f64) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f64(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32, p_2: f32, p_3: f32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_f32(this, p), Self::MakeParam_f32(this, p_2), Self::MakeParam_f32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_3_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_f32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32, p_2: f32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_f32(this, p), Self::MakeParam_f32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32, p_2: i32, p_3: i32, p_4: i32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_4 {
            __elems_: [
                Self::MakeParam_i32(this, p),
                Self::MakeParam_i32(this, p_2),
                Self::MakeParam_i32(this, p_3),
                Self::MakeParam_i32(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_4_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32, p_2: i32, p_3: i32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_i32(this, p_2), Self::MakeParam_i32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_3_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i32_i32_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32, p_2: i32, p_3: isize) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_i32(this, p_2), Self::MakeParam_isize(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_3_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32, p_2: i32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_i32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i32_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32, p_2: isize) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_isize(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_isize_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: isize, p_2: isize) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_2 {
            __elems_: [Self::MakeParam_isize(this, p), Self::MakeParam_isize(this, p_2)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: isize) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_isize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i16_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i16, p_2: i32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i16(this, p), Self::MakeParam_i32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i16_i16 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i16, p_2: i16) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i16(this, p), Self::MakeParam_i16(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i16 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i16) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i16(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i8_i16 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i8, p_2: i16) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i8(this, p), Self::MakeParam_i16(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i8_i8_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i8, p_2: i8, p_3: i32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_i8(this, p), Self::MakeParam_i8(this, p_2), Self::MakeParam_i32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_3_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i8_i8 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i8, p_2: i8) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i8(this, p), Self::MakeParam_i8(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_i8 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i8) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i8(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_u8_u8 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: u8, p_2: u8) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u8(this, p), Self::MakeParam_u8(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_u8_u16 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: u8, p_2: u16) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u8(this, p), Self::MakeParam_u16(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_u32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: u32, p_2: u32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u32(this, p), Self::MakeParam_u32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: u32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_u32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_u16_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: u16, p_2: u32) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u16(this, p), Self::MakeParam_u32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_i32_u16_u16 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: u16, p_2: u16) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u16(this, p), Self::MakeParam_u16(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner_isize_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f64) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f64(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_i32_i32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32, p_2: i32, p_3: i32) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_i32(this, p_2), Self::MakeParam_i32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_3_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: isize, p_2: isize, p_3: isize, p_4: isize) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_4 {
            __elems_: [
                Self::MakeParam_isize(this, p),
                Self::MakeParam_isize(this, p_2),
                Self::MakeParam_isize(this, p_3),
                Self::MakeParam_isize(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_4_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: isize, p_2: isize, p_3: isize) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [
                Self::MakeParam_isize(this, p),
                Self::MakeParam_isize(this, p_2),
                Self::MakeParam_isize(this, p_3),
            ],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_3_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_isize_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: isize, p_2: isize) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_2 {
            __elems_: [Self::MakeParam_isize(this, p), Self::MakeParam_isize(this, p_2)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: isize) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_isize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: u32) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_u32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: usize) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_usize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> isize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_0 { __elems_: [__empty { _empty: 0 }; 8] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_i8 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> i8 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_0 { __elems_: [__empty { _empty: 0 }; 8] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -17;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i8(value)
    }
}

impl CommonWasmRunner_u32_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f64) -> u32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f64(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl CommonWasmRunner_u32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32) -> u32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl CommonWasmRunner_u32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32) -> u32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl CommonWasmRunner_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: u32, p_2: u32, p_3: u32) -> u32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_u32(this, p), Self::MakeParam_u32(this, p_2), Self::MakeParam_u32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_3_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl CommonWasmRunner_u32_u32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: u32, p_2: u32) -> u32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u32(this, p), Self::MakeParam_u32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl CommonWasmRunner_u32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: u32) -> u32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_u32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl CommonWasmRunner_u32_usize_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: usize, p_2: usize) -> u32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_2 {
            __elems_: [Self::MakeParam_usize(this, p), Self::MakeParam_usize(this, p_2)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl CommonWasmRunner_u32_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: usize) -> u32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_usize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl CommonWasmRunner_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> u32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_0 { __elems_: [__empty { _empty: 0 }; 8] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }
}

impl CommonWasmRunner_usize_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f64) -> usize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f64(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl CommonWasmRunner_usize_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32) -> usize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl CommonWasmRunner_usize_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i32) -> usize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl CommonWasmRunner_usize_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: isize) -> usize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_isize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl CommonWasmRunner_usize_usize_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: usize, p_2: usize) -> usize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_2 {
            __elems_: [Self::MakeParam_usize(this, p), Self::MakeParam_usize(this, p_2)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_2_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl CommonWasmRunner_usize_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, p: usize) -> usize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_usize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_1_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl CommonWasmRunner_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> usize {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_0 { __elems_: [__empty { _empty: 0 }; 8] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.op_deref()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl CommonWasmRunner_void {
    #[inline]
    pub unsafe fn Call(this: *mut Self) {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_0 { __elems_: [__empty { _empty: 0 }; 8] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
    }
}

impl CommonWasmRunner_f64_f64_f64 {
    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64, p: f64, p_3: f64) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::Call(this, p, p_3);
        if isnan_f64(result) {
            rt::check!(
                IsSameNan_f64(expected, result),
                V8_Fatal,
                c"IsSameNan(static_cast<ReturnType>(expected), result)"
            );
            return;
        }
        let _cmp = CmpEQImpl_f64_f64(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl CommonWasmRunner_f32_f32_f32 {
    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64, p: f32, p_3: f32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::Call(this, p, p_3);
        if isnan(result) {
            rt::check!(
                IsSameNan(expected as f32, result),
                V8_Fatal,
                c"IsSameNan(static_cast<ReturnType>(expected), result)"
            );
            return;
        }
        let _cmp = CmpEQImpl_f64_f32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl CommonWasmRunner_i32_i32_i32 {
    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64, p: i32, p_3: i32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::Call(this, p, p_3);
        let _cmp = CmpEQImpl_f64_i32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl CommonWasmRunner_i32_i32 {
    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64, p: i32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::Call(this, p);
        let _cmp = CmpEQImpl_f64_i32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl CommonWasmRunner_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64, p: u32, p_3: u32, p_4: u32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::Call(this, p, p_3, p_4);
        let _cmp = CmpEQImpl_f64_u32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl CommonWasmRunner_u32_u32 {
    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64, p: u32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::Call(this, p);
        let _cmp = CmpEQImpl_f64_u32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl CommonWasmRunner_u32 {
    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::Call(this);
        let _cmp = CmpEQImpl_f64_u32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }

    #[inline]
    pub unsafe fn CheckCallViaJSTraps(this: *mut Self) {
        let mut param_objs = array_DirectHandle_Object_0 { __elems_: [__empty { _empty: 0 }; 8] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        rt::check!(retval.is_null(), V8_Fatal, c"retval.is_null()");
    }

    #[inline]
    pub unsafe fn SetMaxSteps(this: *mut Self, n: i32) {
        TestingModuleBuilder::set_max_steps(&raw mut (*this).base.builder_, n);
    }
}

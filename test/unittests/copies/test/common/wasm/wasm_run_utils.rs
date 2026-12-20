// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.h

use crate::lib::array::{
    Array0, Array0_2, ArrayObjectDirectHandle2, ArrayObjectDirectHandle3, ArrayObjectDirectHandle4, array,
};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::optional::optional;
use crate::lib::utility::__empty;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{Vector, vector_of, vector_of_array_ref_2};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::is_bigint;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedNumber, TaggedObject};
use crate::src::objects::union::Union;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::AddressType;
use crate::test_::common::c_signature::{
    machine_type_for_c_f32, machine_type_for_c_f64, machine_type_for_c_i16, machine_type_for_c_i32_i32,
    machine_type_for_c_i8, machine_type_for_c_isize, machine_type_for_c_u16, machine_type_for_c_u32,
    machine_type_for_c_u8, machine_type_for_c_usize, machine_type_for_c_void_void,
};
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunnerF32F32, CommonWasmRunnerF32F32F32, CommonWasmRunnerF32I32,
    CommonWasmRunnerF64F64, CommonWasmRunnerF64F64F64, CommonWasmRunnerF64I32, CommonWasmRunnerI32I32,
    CommonWasmRunnerI32I32I32, CommonWasmRunnerI8I8I32, CommonWasmRunnerIsizeIsize, CommonWasmRunnerIsizeIsizeIsize,
    CommonWasmRunnerU32U32U32, CommonWasmRunnerUsizeUsize, CommonWasmRunner_3, TestingModuleBuilder, WasmRunnerBase,
    is_same_nan_f32, is_same_nan_f64,
};
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_f64_i32, cmp_eq_impl_f64_u32};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_f32;

impl TestingModuleBuilder {
    #[inline]
    pub unsafe fn add_memory_elems_u8(this: *mut Self, count: u32, address_type: AddressType) -> *mut u8 {
        Self::add_memory(
            this,
            count.wrapping_mul(size_of::<u8>() as u32),
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            address_type,
            optional::<usize>::new_2(),
        );
        Self::raw_mem_start_u8(this)
    }

    #[inline]
    pub unsafe fn raw_mem_start_u8(this: *const Self) -> *mut u8 { (*this).mem0_start }

    #[inline]
    pub unsafe fn raw_mem_end(this: *const Self) -> *mut u8 { (*this).mem0_start.offset((*this).mem0_size as isize) }

    #[inline]
    pub unsafe fn raw_mem_at(this: *mut Self, i: i32) -> u8 {
        Self::read_memory::<u8>(this, (*this).mem0_start.offset(i as isize))
    }

    #[inline]
    pub unsafe fn raw_val_at(this: *mut Self, i: i32) -> i32 {
        Self::read_memory::<i32>(this, (*this).mem0_start.offset(i as isize) as *mut i32)
    }
}

impl WasmRunnerBase {
    #[inline]
    pub unsafe fn create_sig_f64_f64_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 4>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_f64_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_f64(), machine_type_for_c_f64(), machine_type_for_c_i32_i32()],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_f64(), machine_type_for_c_f64()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_f64_2(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_i32_i32(),
                machine_type_for_c_isize(),
                machine_type_for_c_f32(),
                machine_type_for_c_f64(),
            ],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 4>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            Array0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = Vector::<MachineType>::with_data(
            Array0::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_f32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
            ],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 4>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_f32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_f32(), machine_type_for_c_f32(), machine_type_for_c_i32_i32()],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_f32(), machine_type_for_c_f32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_f32_2(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            Array0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = Vector::<MachineType>::with_data(
            Array0::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_i32_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_f64(), machine_type_for_c_f64(), machine_type_for_c_f64()],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_i32_f64_2(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_f64(), machine_type_for_c_f64()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_i32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_f32(), machine_type_for_c_f32(), machine_type_for_c_f32()],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_i32_f32_2(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_f32(), machine_type_for_c_f32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_i32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_i32_i32(),
                machine_type_for_c_i32_i32(),
                machine_type_for_c_i32_i32(),
                machine_type_for_c_i32_i32(),
            ],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 4>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_i32_i32_2(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_i32_i32_3(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32(), machine_type_for_c_isize()],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_i32_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_isize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_i32_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_isize(), machine_type_for_c_isize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i16_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i16(), machine_type_for_c_i32_i32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i16_i16(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i16(), machine_type_for_c_i16()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i16(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i16()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i8_i16(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i8(), machine_type_for_c_i16()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i8_i8_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i8(), machine_type_for_c_i8(), machine_type_for_c_i32_i32()],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i8_i8(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i8(), machine_type_for_c_i8()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i8_2(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i8()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u8_u8(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u8(), machine_type_for_c_u8()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u8_u16(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u8(), machine_type_for_c_u16()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_i32_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u32(), machine_type_for_c_u32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_u32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u16_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u16(), machine_type_for_c_u32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u16_u16(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u16(), machine_type_for_c_u16()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_isize_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_isize_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 32> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
            ],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 32>::data(&raw mut param_machine_types),
            array::<MachineType, 32>::size_2(&raw const param_machine_types),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_isize_isize_2(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
            ],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 4>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_isize_isize_3(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_isize(), machine_type_for_c_isize(), machine_type_for_c_isize()],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_isize_isize_4(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_isize(), machine_type_for_c_isize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_u32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            Array0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = Vector::<MachineType>::with_data(
            Array0::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i8(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            Array0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = Vector::<MachineType>::with_data(
            Array0::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i8(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_u32_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_u32(), machine_type_for_c_u32(), machine_type_for_c_u32()],
        };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_u32_u32_2(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u32(), machine_type_for_c_u32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_u32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_u32_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_usize(), machine_type_for_c_usize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            Array0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = Vector::<MachineType>::with_data(
            Array0::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_usize_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_usize(), machine_type_for_c_usize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            Array0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = Vector::<MachineType>::with_data(
            Array0::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_void(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_void_void(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_void(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            Array0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = Vector::<MachineType>::with_data(
            Array0::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_void_void(), param_vec)
    }
}

impl CommonWasmRunnerF64F64F64 {
    #[inline]
    pub unsafe fn make_param(this: *mut Self, t: f64) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            t,
        ))
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, p: f64, p_2: f64, p_3: f64, p_4: f64) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle4 {
            __elems: [
                Self::make_param(this, p),
                Self::make_param(this, p_2),
                Self::make_param(this, p_3),
                Self::make_param(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of::<ArrayObjectDirectHandle4, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunnerF32F32F32 {
    #[inline]
    pub unsafe fn make_param(this: *mut Self, t: f32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            t as f64,
        ))
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, p: f32, p_2: f32, p_3: f32, p_4: f32) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle4 {
            __elems: [
                Self::make_param(this, p),
                Self::make_param(this, p_2),
                Self::make_param(this, p_3),
                Self::make_param(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of::<ArrayObjectDirectHandle4, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunnerI32I32I32 {
    #[inline]
    pub unsafe fn make_param(this: *mut Self, t: i32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            t,
        ))
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, p: i32, p_2: i32, p_3: i32, p_4: i32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle4 {
            __elems: [
                Self::make_param(this, p),
                Self::make_param(this, p_2),
                Self::make_param(this, p_3),
                Self::make_param(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of::<ArrayObjectDirectHandle4, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner<i32, i16> {
    #[inline]
    pub unsafe fn make_param_i16(this: *mut Self, t: i16) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            t as i32,
        ))
    }
}

impl CommonWasmRunnerI8I8I32 {
    #[inline]
    pub unsafe fn make_param_i8(this: *mut Self, t: i8) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            t as i32,
        ))
    }
}

impl CommonWasmRunner<i32, i8> {
    #[inline]
    pub unsafe fn make_param_i8(this: *mut Self, t: i8) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            factory as *mut FactoryBase<Factory>,
            t as i32,
        ))
    }
}

impl CommonWasmRunnerIsizeIsizeIsize {
    #[inline]
    pub unsafe fn make_param(this: *mut Self, t: isize) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_handle_bigint(BigInt::from_int64::<Isolate, Factory>(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            AllocationType::Young,
        ))
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, p: isize, p_2: isize, p_3: isize, p_4: isize) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle4 {
            __elems: [
                Self::make_param(this, p),
                Self::make_param(this, p_2),
                Self::make_param(this, p_3),
                Self::make_param(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of::<ArrayObjectDirectHandle4, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        BigInt::as_int64(
            cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(result.deref_object()).arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunnerU32U32U32 {
    #[inline]
    pub unsafe fn make_param_u32(this: *mut Self, t: u32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(factory as *mut FactoryBase<Factory>, t))
    }

    #[inline]
    pub unsafe fn call_u32(this: *mut Self, p: u32, p_2: u32, p_3: u32) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle3 {
            __elems: [Self::make_param_u32(this, p), Self::make_param_u32(this, p_2), Self::make_param_u32(this, p_3)],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of::<ArrayObjectDirectHandle3, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }

    #[inline]
    pub unsafe fn check_call_via_js(this: *mut Self, expected: f64, p: u32, p_3: u32, p_4: u32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::call_u32(this, p, p_3, p_4);
        let _cmp = cmp_eq_impl_f64_u32(expected, result);
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

impl CommonWasmRunnerF64I32 {
    #[inline]
    pub unsafe fn call_f64(this: *mut Self, p: f64, p_2: f64, p_3: i32) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle3 {
            __elems: [Self::make_param_f64(this, p), Self::make_param_f64(this, p_2), Self::make_param(this, p_3)],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of::<ArrayObjectDirectHandle3, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunnerF64F64 {
    #[inline]
    pub unsafe fn call_f64(this: *mut Self, p: f64, p_2: f64) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            ArrayObjectDirectHandle2 { __elems: [Self::make_param_f64(this, p), Self::make_param_f64(this, p_2)] };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle2, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }

    #[inline]
    pub unsafe fn check_call_via_js(this: *mut Self, expected: f64, p: f64, p_3: f64) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::call_f64(this, p, p_3);
        if isnan_f64(result) {
            check!(is_same_nan_f64(expected, result), c"IsSameNan(static_cast<ReturnType>(expected), result)");
            return;
        }
        let _cmp = cmp_eq_impl_f64(expected, result);
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

impl CommonWasmRunner_3<f64> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            Array0_2::<DirectHandle<Object>> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<Array0_2<DirectHandle<Object>>, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunnerF32I32 {
    #[inline]
    pub unsafe fn call_f32(this: *mut Self, p: f32, p_2: f32, p_3: i32) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs = ArrayObjectDirectHandle3 {
            __elems: [Self::make_param_f32(this, p), Self::make_param_f32(this, p_2), Self::make_param(this, p_3)],
        };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of::<ArrayObjectDirectHandle3, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner_3<f32> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            Array0_2::<DirectHandle<Object>> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<Array0_2<DirectHandle<Object>>, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunnerIsizeIsize {
    #[inline]
    pub unsafe fn call_isize(this: *mut Self, p: isize, p_2: isize) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            ArrayObjectDirectHandle2 { __elems: [Self::make_param(this, p), Self::make_param(this, p_2)] };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle2, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        BigInt::as_int64(
            cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(result.deref_object()).arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_3<isize> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            Array0_2::<DirectHandle<Object>> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<Array0_2<DirectHandle<Object>>, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        BigInt::as_int64(
            cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(result.deref_object()).arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_3<i8> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> i8 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            Array0_2::<DirectHandle<Object>> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<Array0_2<DirectHandle<Object>>, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return -17;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i8(value)
    }
}

impl CommonWasmRunner_3<u32> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            Array0_2::<DirectHandle<Object>> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<Array0_2<DirectHandle<Object>>, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 3735928559;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            result.deref_object(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }

    #[inline]
    pub unsafe fn check_call_via_js(this: *mut Self, expected: f64) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::call(this);
        let _cmp = cmp_eq_impl_f64_u32(expected, result);
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }

    #[inline]
    pub unsafe fn check_call_via_js_traps(this: *mut Self) {
        let mut param_objs =
            Array0_2::<DirectHandle<Object>> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<Array0_2<DirectHandle<Object>>, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        check!(retval.is_null(), c"retval.is_null()");
    }

    #[inline]
    pub unsafe fn set_max_steps(this: *mut Self, n: i32) {
        TestingModuleBuilder::set_max_steps(&raw mut (*this).base.builder, n);
    }
}

impl CommonWasmRunnerUsizeUsize {
    #[inline]
    pub unsafe fn call_usize(this: *mut Self, p: usize, p_2: usize) -> usize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            ArrayObjectDirectHandle2 { __elems: [Self::make_param_usize(this, p), Self::make_param_usize(this, p_2)] };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<ArrayObjectDirectHandle2, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        BigInt::as_int64(
            cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(result.deref_object()).arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl CommonWasmRunner_3<usize> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            Array0_2::<DirectHandle<Object>> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        let retval = WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<Array0_2<DirectHandle<Object>>, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.to_handle_checked();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        BigInt::as_int64(
            cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(result.deref_object()).arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl CommonWasmRunner_3<()> {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!((*this).base.compiled, c"compiled_");
        let mut param_objs =
            Array0_2::<DirectHandle<Object>> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        WasmRunnerBase::call_via_js(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            vector_of_array_ref_2::<Array0_2<DirectHandle<Object>>, DirectHandle<Object>>(&raw mut param_objs)
                .to_object_direct_handle_vector(),
        );
    }
}

impl CommonWasmRunnerF32F32 {
    #[inline]
    pub unsafe fn check_call_via_js(this: *mut Self, expected: f64, p: f32, p_3: f32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::call_2(this, p, p_3);
        if isnan(result) {
            check!(is_same_nan_f32(expected as f32, result), c"IsSameNan(static_cast<ReturnType>(expected), result)");
            return;
        }
        let _cmp = cmp_eq_impl_f32(expected, result);
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

impl CommonWasmRunnerI32I32 {
    #[inline]
    pub unsafe fn check_call_via_js(this: *mut Self, expected: f64, p: i32, p_3: i32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::call(this, p, p_3);
        let _cmp = cmp_eq_impl_f64_i32(expected, result);
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

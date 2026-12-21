// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.h

use std::marker::PhantomData;
use crate::lib::array::{array, array_0, array_0_2, array_2, array_3, array_4};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::utility::__empty;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::vector::{Vector, vector_of_3, vector_of_array, vector_of_object};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::AllocationType;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_bigint;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::Number;
use crate::test_::common::c_signature::{
    machine_type_for_c_f32, machine_type_for_c_f64, machine_type_for_c_i16, machine_type_for_c_i32_i32,
    machine_type_for_c_i8, machine_type_for_c_isize, machine_type_for_c_u16, machine_type_for_c_u32,
    machine_type_for_c_u8, machine_type_for_c_usize, machine_type_for_c_void_void,
};
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunner0, CommonWasmRunner2, CommonWasmRunner3, CommonWasmRunner4, TestingModuleBuilder,
    WasmRunnerBase, is_same_nan_f32, is_same_nan_f64,
};
use rt::{Place as _, Ptr, Text as _};

impl TestingModuleBuilder {
    #[inline]
    // DCHECK_NOT_NULL(mem0_start);
    pub unsafe fn raw_mem_start_u8(&self) -> Ptr<u8> { self.mem0_start }

    #[inline]
    // DCHECK_NOT_NULL(mem0_start);
    pub unsafe fn raw_mem_end(&self) -> Ptr<u8> { self.mem0_start.offset(self.mem0_size as isize) }

    #[inline]
    // DCHECK_NOT_NULL(mem0_start);
    pub unsafe fn raw_mem_at(&self, i: i32) -> u8 { self.read_memory(self.mem0_start.offset(i as isize)) }

    #[inline]
    pub unsafe fn raw_val_at(&self, i: i32) -> i32 {
        self.read_memory::<i32>(self.mem0_start.offset(i as isize).cast())
    }
}

impl WasmRunnerBase {
    #[inline]
    pub unsafe fn create_sig_f64_f64_f64(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_f64_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_f64(), machine_type_for_c_f64(), machine_type_for_c_i32_i32()],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_f64(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_f64(), machine_type_for_c_f64()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_f64_2(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_f64(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_f64(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_i32_i32(),
                machine_type_for_c_isize(),
                machine_type_for_c_f32(),
                machine_type_for_c_f64(),
            ],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_f64(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_f64(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_f32_f32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
            ],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_f32_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_f32(), machine_type_for_c_f32(), machine_type_for_c_i32_i32()],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_f32(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_f32(), machine_type_for_c_f32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_f32_2(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_f32(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_f32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_f32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_i32_f64(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_f64(), machine_type_for_c_f64(), machine_type_for_c_f64()],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_i32_f64_2(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_f64(), machine_type_for_c_f64()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_i32_f32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_f32(), machine_type_for_c_f32(), machine_type_for_c_f32()],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_i32_f32_2(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_f32(), machine_type_for_c_f32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_i32_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_i32_i32(),
                machine_type_for_c_i32_i32(),
                machine_type_for_c_i32_i32(),
                machine_type_for_c_i32_i32(),
            ],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_i32_i32_2(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_i32_i32_3(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32(), machine_type_for_c_isize()],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_i32_isize(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_isize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_i32_isize(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_isize(), machine_type_for_c_isize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i16_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i16(), machine_type_for_c_i32_i32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i16_i16(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i16(), machine_type_for_c_i16()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i16(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i16()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i8_i16(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i8(), machine_type_for_c_i16()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i8_i8_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i8(), machine_type_for_c_i8(), machine_type_for_c_i32_i32()],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i8_i8(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i8(), machine_type_for_c_i8()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i8_2(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i8()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u8_u8(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u8(), machine_type_for_c_u8()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u8_u16(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u8(), machine_type_for_c_u16()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_i32_u32(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u32(), machine_type_for_c_u32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_u32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u16_u32(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u16(), machine_type_for_c_u32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u16_u16(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u16(), machine_type_for_c_u16()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_isize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_isize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_isize_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_isize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_isize_isize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 32> {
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
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size_2());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_isize_isize_2(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
            ],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_isize_isize_3(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_isize(), machine_type_for_c_isize(), machine_type_for_c_isize()],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_isize_isize_4(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_isize(), machine_type_for_c_isize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_isize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_isize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_u32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_isize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i8(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i8(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_u32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_u32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_u32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_u32_u32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 3> {
            __elems: [machine_type_for_c_u32(), machine_type_for_c_u32(), machine_type_for_c_u32()],
        };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_u32_u32_2(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_u32(), machine_type_for_c_u32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32_u32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_u32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_u32_usize(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_usize(), machine_type_for_c_usize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_u32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_u32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f64_usize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_f32_usize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_usize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_isize_usize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_usize_usize(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_usize(), machine_type_for_c_usize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize_usize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_usize(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32_void(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_void_void(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_void(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_void_void(), param_vec)
    }
}

impl CommonWasmRunner4<f64, f64, f64, f64> {
    #[inline]
    pub unsafe fn make_param(&self, t: f64) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_young(t))
    }

    #[inline]
    pub unsafe fn call(&self, p: f64, p_2: f64, p_3: f64, p_4: f64) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_4 { __elems: [self.make_param(p), self.make_param(p_2), self.make_param(p_3), self.make_param(p_4)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_array(param_objs.p()).to_vector());
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunner4<f32, f32, f32, f32> {
    #[inline]
    pub unsafe fn make_param(&self, t: f32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_young(t as f64))
    }

    #[inline]
    pub unsafe fn call(&self, p: f32, p_2: f32, p_3: f32, p_4: f32) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_4 { __elems: [self.make_param(p), self.make_param(p_2), self.make_param(p_3), self.make_param(p_4)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_array(param_objs.p()).to_vector());
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner4<i32, i32, i32, i32> {
    #[inline]
    pub unsafe fn make_param(&self, t: i32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_int(t))
    }

    #[inline]
    pub unsafe fn call(&self, p: i32, p_2: i32, p_3: i32, p_4: i32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_4 { __elems: [self.make_param(p), self.make_param(p_2), self.make_param(p_3), self.make_param(p_4)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_array(param_objs.p()).to_vector());
        if retval.is_null() {
            return -559038737;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}

impl CommonWasmRunner<i32, i16> {
    #[inline]
    pub unsafe fn make_param(&self, t: i16) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_int(t as i32))
    }
}

impl CommonWasmRunner3<i32, i8, i32> {
    #[inline]
    pub unsafe fn make_param_i8(&self, t: i8) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_int(t as i32))
    }
}

impl CommonWasmRunner<i32, i8> {
    #[inline]
    pub unsafe fn make_param(&self, t: i8) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_int(t as i32))
    }
}

impl CommonWasmRunner4<isize, isize, isize, isize> {
    #[inline]
    pub unsafe fn make_param(&self, t: isize) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_bigint(BigInt::from_int64_isolate(self.isolate(), t, AllocationType::Young))
    }

    #[inline]
    pub unsafe fn call(&self, p: isize, p_2: isize, p_3: isize, p_4: isize) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_4 { __elems: [self.make_param(p), self.make_param(p_2), self.make_param(p_3), self.make_param(p_4)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_array(param_objs.p()).to_vector());
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        cast::<BigInt, Object, _, Tagged<BigInt>>(result.deref_object()).as_int64(Ptr::null())
    }
}

impl CommonWasmRunner3<u32, u32, u32> {
    #[inline]
    pub unsafe fn make_param_u32(&self, t: u32) -> DirectHandle<Object, Handle<Object>> {
        let factory = self.isolate().factory();
        DirectHandle::from_handle_number(factory.new_number_from_uint_young(t))
    }

    #[inline]
    pub unsafe fn call(&self, p: u32, p_2: u32, p_3: u32) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_3 { __elems: [self.make_param_u32(p), self.make_param_u32(p_2), self.make_param_u32(p_3)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_array(param_objs.p()).to_vector());
        if retval.is_null() {
            return 3735928559;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }

    #[inline]
    pub unsafe fn check_call_via_js(&self, expected: f64, p: u32, p_2: u32, p_3: u32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = self.call(p, p_2, p_3);
        let _cmp = expected == result as f64;
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

impl CommonWasmRunner3<f64, f64, i32> {
    #[inline]
    pub unsafe fn call(&self, p: f64, p_2: f64, p_3: i32) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_3 { __elems: [self.make_param_f64(p), self.make_param_f64(p_2), self.make_param(p_3)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_array(param_objs.p()).to_vector());
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunner2<f64, f64, f64> {
    #[inline]
    pub unsafe fn call(&self, p: f64, p_2: f64) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_2 { __elems: [self.make_param(p), self.make_param(p_2)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }

    #[inline]
    pub unsafe fn check_call_via_js(&self, expected: f64, p: f64, p_2: f64) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = self.call(p, p_2);
        if isnan_f64(result) {
            check!(is_same_nan_f64(expected, result), c"IsSameNan(static_cast<ReturnType>(expected), result)");
            return;
        }
        check_eq!(expected, result, c"expected == result");
    }
}

impl CommonWasmRunner0<f64> {
    #[inline]
    pub unsafe fn call(&self) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_0_2::<DirectHandle<Object, Handle<Object>>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        let retval = self.call_via_js(self.function().func_index, vector_of_3(param_objs.p()).to_vector());
        if retval.is_null() {
            return 1.6045690984833335e19;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value
    }
}

impl CommonWasmRunner3<f32, f32, i32> {
    #[inline]
    pub unsafe fn call(&self, p: f32, p_2: f32, p_3: i32) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_3 { __elems: [self.make_param_f32(p), self.make_param_f32(p_2), self.make_param(p_3)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_array(param_objs.p()).to_vector());
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner0<f32> {
    #[inline]
    pub unsafe fn call(&self) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_0_2::<DirectHandle<Object, Handle<Object>>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        let retval = self.call_via_js(self.function().func_index, vector_of_3(param_objs.p()).to_vector());
        if retval.is_null() {
            return 1.6045691e19;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        value as f32
    }
}

impl CommonWasmRunner2<isize, isize, isize> {
    #[inline]
    pub unsafe fn call(&self, p: isize, p_2: isize) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_2 { __elems: [self.make_param(p), self.make_param(p_2)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        cast::<BigInt, Object, _, Tagged<BigInt>>(result.deref_object()).as_int64(Ptr::null())
    }
}

impl CommonWasmRunner0<isize> {
    #[inline]
    pub unsafe fn call(&self) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_0_2::<DirectHandle<Object, Handle<Object>>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        let retval = self.call_via_js(self.function().func_index, vector_of_3(param_objs.p()).to_vector());
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        cast::<BigInt, Object, _, Tagged<BigInt>>(result.deref_object()).as_int64(Ptr::null())
    }
}

impl CommonWasmRunner0<i8> {
    #[inline]
    pub unsafe fn call(&self) -> i8 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_0_2::<DirectHandle<Object, Handle<Object>>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        let retval = self.call_via_js(self.function().func_index, vector_of_3(param_objs.p()).to_vector());
        if retval.is_null() {
            return -17;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i8(value)
    }
}

impl CommonWasmRunner0<u32> {
    #[inline]
    pub unsafe fn call(&self) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_0_2::<DirectHandle<Object, Handle<Object>>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        let retval = self.call_via_js(self.function().func_index, vector_of_3(param_objs.p()).to_vector());
        if retval.is_null() {
            return 3735928559;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        check!(is_number(result.deref_object()), c"IsNumber(*result)");
        let value = Object::number_value(cast::<Number, Object, _, _>(result.deref_object()));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value) as u32
    }

    #[inline]
    pub unsafe fn check_call_via_js(&self, expected: f64) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = self.call();
        let _cmp = expected == result as f64;
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }

    #[inline]
    pub unsafe fn check_call_via_js_traps(&self) {
        let mut param_objs =
            array_0_2::<DirectHandle<Object, Handle<Object>>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        let retval = self.call_via_js(self.function().func_index, vector_of_3(param_objs.p()).to_vector());
        check!(retval.is_null(), c"retval.is_null()");
    }

    #[inline]
    pub unsafe fn set_max_steps(&self, n: i32) { self.builder.set_max_steps(n); }
}

impl CommonWasmRunner2<usize, usize, usize> {
    #[inline]
    pub unsafe fn call(&self, p: usize, p_2: usize) -> usize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs = array_2 { __elems: [self.make_param(p), self.make_param(p_2)] };
        let retval = self.call_via_js(self.function().func_index, vector_of_object(param_objs.p()).to_vector());
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        cast::<BigInt, Object, _, Tagged<BigInt>>(result.deref_object()).as_int64(Ptr::null()) as usize
    }
}

impl CommonWasmRunner0<usize> {
    #[inline]
    pub unsafe fn call(&self) -> usize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_0_2::<DirectHandle<Object, Handle<Object>>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        let retval = self.call_via_js(self.function().func_index, vector_of_3(param_objs.p()).to_vector());
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.to_handle_checked_2();
        // For int64_t and uint64_t returns we will get a BigInt.
        check!(is_bigint(result.deref_object()), c"IsBigInt(*result)");
        cast::<BigInt, Object, _, Tagged<BigInt>>(result.deref_object()).as_int64(Ptr::null()) as usize
    }
}

impl CommonWasmRunner0<()> {
    #[inline]
    pub unsafe fn call(&self) {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_0_2::<DirectHandle<Object, Handle<Object>>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        self.call_via_js(self.function().func_index, vector_of_3(param_objs.p()).to_vector());
    }
}

impl CommonWasmRunner2<f32, f32, f32> {
    #[inline]
    pub unsafe fn check_call_via_js(&self, expected: f64, p: f32, p_2: f32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = self.call(p, p_2);
        if isnan(result) {
            check!(is_same_nan_f32(expected as f32, result), c"IsSameNan(static_cast<ReturnType>(expected), result)");
            return;
        }
        let _cmp = expected == result as f64;
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

impl CommonWasmRunner2<i32, i32, i32> {
    #[inline]
    pub unsafe fn check_call_via_js(&self, expected: f64, p: i32, p_2: i32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = self.call(p, p_2);
        let _cmp = expected == result as f64;
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

impl CommonWasmRunner<i32, i32> {
    #[inline]
    pub unsafe fn check_call_via_js(&self, expected: f64, p: i32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = self.call(p);
        let _cmp = expected == result as f64;
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

impl CommonWasmRunner<u32, u32> {
    #[inline]
    pub unsafe fn check_call_via_js(&self, expected: f64, p: u32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = self.call(p);
        let _cmp = expected == result as f64;
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

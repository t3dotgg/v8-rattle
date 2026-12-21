// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.h

use std::marker::PhantomData;
use crate::lib::array::{array, array_0, array_0_2};
use crate::lib::utility::__empty;
use crate::src::base::logging::check;
use crate::src::base::vector::{Vector, vector_of_3};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::cast;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::union::Number;
use crate::test_::common::c_signature::machine_type_for_c_i32_i32;
use crate::test_::common::wasm::wasm_run_utils::{CommonWasmRunner0, WasmRunnerBase};
use rt::{Place as _, Ptr, Text as _};

impl WasmRunnerBase {
    #[inline]
    pub unsafe fn create_sig_i32_i32_i32_4(&self) -> Ptr<FunctionSig> {
        let param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()] };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32(&self) -> Ptr<FunctionSig> {
        let param_machine_types = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let param_vec = Vector::with_data(param_machine_types.data_mut(), param_machine_types.size());
        self.create_sig_with_return_type(machine_type_for_c_i32_i32(), param_vec)
    }
}

impl CommonWasmRunner0<i32> {
    #[inline]
    pub unsafe fn call(&self) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        check!(self.compiled, c"compiled_");
        let mut param_objs =
            array_0_2::<DirectHandle<Object, Handle<Object>>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        let retval = self.call_via_js(self.function().func_index, vector_of_3(param_objs.p()).to_vector());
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

// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.h

use crate::lib::array::{Array0, Array0_2, array};
use crate::lib::utility::__empty;
use crate::src::base::logging::check;
use crate::src::base::vector::{Vector, vector_of_array_ref_2};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedNumber, TaggedObject};
use crate::src::objects::union::Union;
use crate::src::wasm::value_type::ValueType;
use crate::test_::common::c_signature::machine_type_for_c_i32_i32;
use crate::test_::common::wasm::wasm_run_utils::{CommonWasmRunner_3, WasmRunnerBase};

impl WasmRunnerBase {
    #[inline]
    pub unsafe fn create_sig_i32_i32_i32_4(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()] };
        let param_vec = Vector::<MachineType>::with_data(
            array::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn create_sig_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            Array0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = Vector::<MachineType>::with_data(
            Array0::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::create_sig_with_return_type(this, machine_type_for_c_i32_i32(), param_vec)
    }
}

impl CommonWasmRunner_3<i32> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> i32 {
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

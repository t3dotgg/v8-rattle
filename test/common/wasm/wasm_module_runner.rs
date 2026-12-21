// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-module-runner.cc

use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::string_view::string_view;
use crate::src::base::logging::unreachable;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::AllocationType;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{is_bigint, is_heap_number, is_js_array, is_js_function};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::JSAny;
use crate::src::wasm::value_type::ValueKind;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::{WasmExportedFunction, WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_result::ErrorThrower;
use rt::{Place as _, Ptr, Text as _};

/// Decode and compile the given module with no imports.
pub unsafe fn compile_for_testing(
    isolate: Ptr<Isolate>,
    thrower: Ptr<ErrorThrower>,
    bytes: Vector<u8>,
) -> MaybeDirectHandle<WasmModuleObject> {
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    let module: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8>);
        get_wasm_engine().sync_compile(
            isolate,
            enabled_features,
            {
                *t.p().m() = CompileTimeImports::new();
                t.live()
            },
            thrower,
            {
                unique_copy_of(t_2.p(), bytes);
                t_3.p().construct_2(t_2.live());
                t_3.live()
            },
            string_view::new(),
            MaybeDirectHandle::new(),
        )
    };
    // DCHECK_EQ(thrower->error(), module.is_null());
    module
}

/// Decode, compile, and instantiate the given module with no imports.
pub unsafe fn compile_and_instantiate_for_testing(
    isolate: Ptr<Isolate>,
    thrower: Ptr<ErrorThrower>,
    bytes: Vector<u8>,
) -> MaybeDirectHandle<WasmInstanceObject> {
    let module = compile_for_testing(isolate, thrower, bytes);
    if module.is_null() {
        return MaybeDirectHandle::new();
    }
    get_wasm_engine().sync_instantiate(
        isolate,
        thrower,
        module.to_handle_checked(),
        MaybeDirectHandle::new(),
        MaybeDirectHandle::new(),
    )
}

/// Generate an array of default arguments for the given signature, to be used
/// when calling compiled code.
pub unsafe fn make_default_arguments(
    ret: Ptr<DirectHandleVector<Object, Handle<Object>>>,
    isolate: Ptr<Isolate>,
    sig: Ptr<FunctionSig>,
) {
    let param_count = sig.parameter_count();
    *ret.m() = DirectHandleVector::new_isolate(isolate, param_count);
    let _arguments = rt::guard(ret);
    for i in 0..param_count {
        match sig.get_param(i).kind() {
            ValueKind::I32 | ValueKind::F32 | ValueKind::F64 | ValueKind::S128 => {
                // Argument here for S128 does not matter as we should error out before
                // hitting this case.
                *ret.index_mut(i).m() =
                    DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(i as i32), isolate));
            }
            ValueKind::I64 => {
                *ret.index_mut(i).m() = DirectHandle::from_handle_bigint(BigInt::from_int64_isolate(
                    isolate,
                    i as isize,
                    AllocationType::Young,
                ));
            }
            ValueKind::RefNull => {
                *ret.index_mut(i).m() = DirectHandle::from_handle_null(isolate.factory().null_value());
            }
            ValueKind::Ref => {
                *ret.index_mut(i).m() = DirectHandle::from_handle_undefined(isolate.factory().undefined_value());
            }
            ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
    }
    core::mem::forget(_arguments);
}

/// Decode, verify, and run the function labeled "main" in the
/// given encoded module. The module should have no imports.
pub unsafe fn compile_and_run_wasm_module(isolate: Ptr<Isolate>, module_start: Ptr<u8>, module_end: Ptr<u8>) -> i32 {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"CompileAndRunWasmModule".p()));
    let instance = compile_and_instantiate_for_testing(
        isolate,
        thrower.p(),
        vector_of_with_size(module_start, rt::ptr_diff(module_end, module_start) as usize),
    );
    if instance.is_null() {
        return -1;
    }
    call_wasm_function_for_testing(isolate, instance.to_handle_checked(), c"main".p(), Vector::new(), Ptr::null())
}

/// Returns a MaybeHandle to the JsToWasm wrapper of the wasm function exported
/// with the given name by the provided instance.
pub unsafe fn get_exported_function(
    isolate: Ptr<Isolate>,
    instance: DirectHandle<WasmInstanceObject>,
    name: Ptr<i8>,
) -> MaybeDirectHandle<WasmExportedFunction> {
    let exports = <DirectHandle<Name>>::from_handle_string(
        isolate.factory().internalize_utf8_string(string_view::of(c"exports")),
    );
    let exports_object = <DirectHandle<JSObject>>::from_handle(cast::<JSObject, Object, _, Handle_2<JSObject>>(
        JSReceiver::get_property(isolate, DirectHandle::from_direct_handle_wasm_instance_object(instance), exports)
            .to_handle_checked_2(),
    ));
    let main_name = <DirectHandle<Name>>::from_handle_string(
        isolate.factory().new_string_from_ascii_checked(name, AllocationType::Young),
    );
    let mut desc = PropertyDescriptor::new();
    let property_found = JSReceiver::get_own_property_descriptor_isolate(
        isolate,
        DirectHandle::from_direct_handle_js_object(exports_object),
        DirectHandle::from_direct_handle_name(main_name),
        desc.p(),
    );
    if !property_found.from_maybe(Ptr::to(&mut false)) {
        return MaybeDirectHandle::new();
    }
    if !is_js_function(desc.value().deref().base) {
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::from_handle::<WasmExportedFunction, _>(cast::<
        WasmExportedFunction,
        JSAny,
        _,
        Handle_2<WasmExportedFunction>,
    >(desc.value()))
}

/// Call an exported wasm function by name. Returns -1 if the export does not
/// exist or throws an error. Errors are cleared from the isolate before
/// returning. {exception} is set to a string representation of the exception (if
/// set and an exception occurs).
pub unsafe fn call_wasm_function_for_testing(
    isolate: Ptr<Isolate>,
    instance: DirectHandle<WasmInstanceObject>,
    name: Ptr<i8>,
    args: Vector<DirectHandle<Object, Handle<Object>>>,
    exception: Ptr<UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>>,
) -> i32 {
    // DCHECK_IMPLIES(exception != nullptr, *exception == nullptr);
    let maybe_export = get_exported_function(isolate, instance, name);
    let mut exported_function = <DirectHandle<WasmExportedFunction>>::new();
    if !maybe_export.to_handle(exported_function.p()) {
        return -1;
    }
    // Call the JS function.
    let undefined = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
    let retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_wasm_exported_function(exported_function),
        undefined,
        args,
    ));
    // The result should be a number.
    if retval.is_null() {
        rt::dcheck!(isolate.has_exception());
        if !exception.is_null() && !isolate.is_execution_terminating() {
            let exception_string =
                Object::no_side_effects_to_string(isolate, direct_handle_tagged(isolate.exception(), isolate));
            exception.assign(Ptr::to(&mut rt::scoped(exception_string.to_c_string(Ptr::null())).0));
        }
        isolate.clear_internal_exception();
        return -1;
    }
    let mut result = retval.to_handle_checked_2();
    // Multi-value returns, get the first return value (see InterpretWasmModule).
    if is_js_array(result.deref_object()) {
        let receiver = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(result);
        result = DirectHandle::<Object, Handle<Object>>::from_handle(
            JSReceiver::get_element(isolate, receiver, 0).to_handle_checked_2(),
        );
    }
    if is_smi_object(result.deref_object()) {
        return Smi::to_int(result.deref_object());
    }
    if is_heap_number(result.deref_object()) {
        return rt::f64_to_i32(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(result.deref_object()).value());
    }
    if is_bigint(result.deref_object()) {
        return cast::<BigInt, Object, _, Tagged<BigInt>>(result.deref_object()).as_int64(Ptr::null()) as i32;
    }
    -1
}

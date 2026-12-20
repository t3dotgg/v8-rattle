// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-module-runner.cc

use crate::lib::memory::UniquePtrI8ArrayConst;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::unreachable;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{ConstVector, vector_of_with_size};
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::AllocationType;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{is_bigint, is_heap_number, is_js_array, is_js_function};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::wasm::value_type::{ValueKind, ValueType};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::{WasmExportedFunction, WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_result::ErrorThrower;

/// Decode and compile the given module with no imports.
pub unsafe fn compile_for_testing(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    bytes: ConstVector<u8>,
) -> MaybeDirectHandle<WasmModuleObject> {
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    let module: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        WasmEngine::sync_compile(
            get_wasm_engine(),
            isolate,
            enabled_features,
            {
                CompileTimeImports::construct(t.p());
                t.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                    unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t_3.p(), bytes);
                    t_3.live()
                });
                t_2.live()
            },
            basic_string_view::<i8, CharTraitsI8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    module
}

/// Decode, compile, and instantiate the given module with no imports.
pub unsafe fn compile_and_instantiate_for_testing(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    bytes: ConstVector<u8>,
) -> MaybeDirectHandle<WasmInstanceObject> {
    let module = compile_for_testing(isolate, thrower, bytes);
    if module.is_null() {
        return MaybeDirectHandle::new();
    }
    WasmEngine::sync_instantiate(
        get_wasm_engine(),
        isolate,
        thrower,
        module.to_handle_checked(),
        MaybeDirectHandle::<JSReceiver>::new(),
        MaybeDirectHandle::<Map>::new(),
    )
}

/// Generate an array of default arguments for the given signature, to be used
/// when calling compiled code.
pub unsafe fn make_default_arguments(
    ret: *mut DirectHandleVector<Object>,
    isolate: *mut Isolate,
    sig: *const Signature<ValueType>,
) {
    let param_count = Signature::<ValueType>::parameter_count(sig);
    DirectHandleVector::<Object>::construct(ret, isolate, param_count);
    let _arguments = rt::guard(ret);
    for i in 0..param_count {
        match Signature::<ValueType>::get_param(sig, i).base.kind() {
            ValueKind::I32 | ValueKind::F32 | ValueKind::F64 | ValueKind::S128 => {
                // Argument here for S128 does not matter as we should error out before
                // hitting this case.
                *DirectHandleVector::<Object>::index(ret, i) = DirectHandle::<Object>::from_direct_handle_smi(
                    direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(i as i32), isolate),
                );
            }
            ValueKind::I64 => {
                *DirectHandleVector::<Object>::index(ret, i) = DirectHandle::<Object>::from_handle_bigint(
                    BigInt::from_int64::<Isolate, Factory>(isolate, i as isize, AllocationType::Young),
                );
            }
            ValueKind::RefNull => {
                *DirectHandleVector::<Object>::index(ret, i) = DirectHandle::<Object>::from_handle_null(FactoryBase::<
                    Factory,
                >::null_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            }
            ValueKind::Ref => {
                *DirectHandleVector::<Object>::index(ret, i) = DirectHandle::<Object>::from_handle_undefined(
                    FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                );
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
pub unsafe fn compile_and_run_wasm_module(
    isolate: *mut Isolate,
    module_start: *const u8,
    module_end: *const u8,
) -> i32 {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(thrower = ErrorThrower::construct(isolate, c"CompileAndRunWasmModule".as_ptr()));
    let instance = compile_and_instantiate_for_testing(
        isolate,
        thrower,
        vector_of_with_size::<*const u8, ConstVector<u8>>(
            module_start,
            rt::ptr_diff(module_end, module_start) as usize,
        ),
    );
    if instance.is_null() {
        return -1;
    }
    call_wasm_function_for_testing(
        isolate,
        instance.to_handle_checked(),
        c"main".as_ptr(),
        ConstVector::<DirectHandle<Object>>::new(),
        std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
    )
}

/// Returns a MaybeHandle to the JsToWasm wrapper of the wasm function exported
/// with the given name by the provided instance.
pub unsafe fn get_exported_function(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
    name: *const i8,
) -> MaybeDirectHandle<WasmExportedFunction> {
    let exports = DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"exports".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ));
    let exports_object =
        DirectHandle::<JSObject>::from_handle(cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(
            JSReceiver::get_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_wasm_instance_object(instance),
                exports,
            )
            .to_handle_checked(),
        ));
    let main_name = DirectHandle::<Name>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        name,
        AllocationType::Young,
    ));
    let mut desc = PropertyDescriptor::new();
    let property_found = JSReceiver::get_own_property_descriptor_isolate(
        isolate,
        DirectHandle::<JSReceiver>::from_direct_handle_js_object(exports_object),
        DirectHandle::<Object>::from_direct_handle_name(main_name),
        &raw mut desc,
    );
    if !property_found.from_maybe(&false) {
        return MaybeDirectHandle::new();
    }
    if !is_js_function(PropertyDescriptor::value(&raw const desc).deref_3().base) {
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::from_handle::<WasmExportedFunction>(cast::<
        Handle<UnionHeapNumberBigInt>,
        Handle<WasmExportedFunction>,
        WasmExportedFunction,
        UnionHeapNumberBigInt,
    >(PropertyDescriptor::value(&raw const desc)))
}

/// Call an exported wasm function by name. Returns -1 if the export does not
/// exist or throws an error. Errors are cleared from the isolate before
/// returning. {exception} is set to a string representation of the exception (if
/// set and an exception occurs).
pub unsafe fn call_wasm_function_for_testing(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
    name: *const i8,
    args: ConstVector<DirectHandle<Object>>,
    exception: *mut UniquePtrI8ArrayConst,
) -> i32 {
    let maybe_export = get_exported_function(isolate, instance, name);
    let mut exported_function = DirectHandle::<WasmExportedFunction>::new();
    if !maybe_export.to_handle(&raw mut exported_function) {
        return -1;
    }
    // Call the JS function.
    let undefined = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_wasm_exported_function(exported_function),
        undefined,
        args,
    ));
    // The result should be a number.
    if retval.is_null() {
        if !exception.is_null() && !Isolate::is_execution_terminating(isolate) {
            let exception_string = Object::no_side_effects_to_string(
                isolate,
                direct_handle_tagged::<TaggedObject, Object>(Isolate::exception(isolate), isolate),
            );
            UniquePtrI8ArrayConst::assign(
                exception,
                &mut rt::scoped(String::to_c_string(
                    exception_string.arrow().arrow().arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0,
            );
        }
        Isolate::clear_internal_exception(isolate);
        return -1;
    }
    let mut result = retval.to_handle_checked();
    // Multi-value returns, get the first return value (see InterpretWasmModule).
    if is_js_array(result.deref_object()) {
        let receiver = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(result);
        result = DirectHandle::<Object>::from_handle(JSReceiver::get_element(isolate, receiver, 0).to_handle_checked());
    }
    if is_smi_object(result.deref_object()) {
        return Smi::to_int(result.deref_object());
    }
    if is_heap_number(result.deref_object()) {
        return rt::f64_to_i32(HeapNumber::value(
            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(result.deref_object()).arrow(),
        ));
    }
    if is_bigint(result.deref_object()) {
        return BigInt::as_int64(
            cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(result.deref_object()).arrow(),
            std::ptr::null_mut::<bool>(),
        ) as i32;
    }
    -1
}

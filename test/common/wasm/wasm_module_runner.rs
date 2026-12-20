// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-module-runner.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_const_i8_array;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::unique_array::{UniqueArray, base_UniqueCopyOf_T_189_36b79};
use crate::src::base::vector::{base_VectorOf_T_usize_249_128b5, base_Vector_d161b};
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::allocation_type;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, HandleScope, direct_handle_Object, direct_handle_Smi};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{IsBigInt, IsHeapNumber, IsJSArray, IsJSFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::union::JSAny;
use crate::src::wasm::value_type::{
    ValueType, kBottom, kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef, kRefNull, kS128, kTop, kVoid,
};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::{WasmExportedFunction, WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_result::ErrorThrower;

/// Decode and compile the given module with no imports.
pub unsafe fn CompileForTesting(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    bytes: base_Vector_d161b<u8>,
) -> MaybeDirectHandle<WasmModuleObject> {
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    let module: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8, *mut u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        WasmEngine::SyncCompile(
            GetWasmEngine(),
            isolate,
            enabled_features,
            {
                CompileTimeImports::ctor(t_1.p());
                t_1.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                    base_UniqueCopyOf_T_189_36b79::<u8>(t_3.p(), bytes);
                    t_3.live()
                });
                t_2.live()
            },
            basic_string_view::<i8, char_traits_i8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    module
}

/// Decode, compile, and instantiate the given module with no imports.
pub unsafe fn CompileAndInstantiateForTesting(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    bytes: base_Vector_d161b<u8>,
) -> MaybeDirectHandle<WasmInstanceObject> {
    let module = CompileForTesting(isolate, thrower, bytes);
    if module.is_null() {
        return MaybeDirectHandle::<WasmInstanceObject>::new();
    }
    WasmEngine::SyncInstantiate(
        GetWasmEngine(),
        isolate,
        thrower,
        module.ToHandleChecked(),
        MaybeDirectHandle::<JSReceiver>::new(),
        MaybeDirectHandle::<Map>::new(),
    )
}

/// Generate an array of default arguments for the given signature, to be used
/// when calling compiled code.
pub unsafe fn MakeDefaultArguments(
    ret: *mut DirectHandleVector<Object>,
    isolate: *mut Isolate,
    sig: *const Signature<ValueType>,
) {
    let param_count = Signature::<ValueType>::parameter_count(sig);
    DirectHandleVector::<Object>::ctor_Isolate_ptr(ret, isolate, param_count);
    let _arguments = rt::guard(ret);
    for i in 0..param_count {
        match Signature::<ValueType>::GetParam(sig, i).base.kind() {
            kI32 | kF32 | kF64 | kS128 => {
                // Argument here for kS128 does not matter as we should error out before
                // hitting this case.
                *DirectHandleVector::<Object>::op_index(ret, i) =
                    DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(i as i32), isolate));
            }
            kI64 => {
                *DirectHandleVector::<Object>::op_index(ret, i) =
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<BigInt>(BigInt::FromInt64_Isolate(
                        isolate,
                        i as isize,
                        allocation_type::kYoung,
                    ));
            }
            kRefNull => {
                *DirectHandleVector::<Object>::op_index(ret, i) =
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                        FactoryBase::<Factory>::internal_null_value_df4cf(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    );
            }
            kRef => {
                *DirectHandleVector::<Object>::op_index(ret, i) =
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    );
            }
            kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
    core::mem::forget(_arguments);
}

/// Decode, verify, and run the function labeled "main" in the
/// given encoded module. The module should have no imports.
pub unsafe fn CompileAndRunWasmModule(isolate: *mut Isolate, module_start: *const u8, module_end: *const u8) -> i32 {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, isolate, c"CompileAndRunWasmModule".as_ptr());
    let _thrower = rt::guard(thrower);
    let instance = CompileAndInstantiateForTesting(
        isolate,
        thrower,
        base_VectorOf_T_usize_249_128b5::<u8>(module_start, rt::ptr_diff(module_end, module_start) as usize),
    );
    if instance.is_null() {
        return -1;
    }
    CallWasmFunctionForTesting(
        isolate,
        instance.ToHandleChecked(),
        c"main".as_ptr(),
        base_Vector_d161b::<DirectHandle<Object>>::new(),
        std::ptr::null_mut::<unique_ptr_const_i8_array>(),
    )
}

/// Returns a MaybeHandle to the JsToWasm wrapper of the wasm function exported
/// with the given name by the provided instance.
pub unsafe fn GetExportedFunction(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
    name: *const i8,
) -> MaybeDirectHandle<WasmExportedFunction> {
    let exports = DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"exports".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ));
    let exports_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(
        internal_Cast_T_SourceLocation_520_d4b93::<Object, JSObject>(
            JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<WasmInstanceObject>(instance),
                exports,
            )
            .ToHandleChecked(),
            SourceLocation::CurrentIfDebug(),
        ),
    );
    let main_name = DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            name,
            allocation_type::kYoung,
        ),
    );
    let mut desc = PropertyDescriptor::new();
    let property_found = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(exports_object),
        DirectHandle::<Object>::new_T_669::<Name>(main_name),
        &raw mut desc,
    );
    if !property_found.FromMaybe(&false) {
        return MaybeDirectHandle::<WasmExportedFunction>::new();
    }
    if !IsJSFunction(PropertyDescriptor::value(&raw const desc).internal_op_deref_const_fd519().base) {
        return MaybeDirectHandle::<WasmExportedFunction>::new();
    }
    MaybeDirectHandle::<WasmExportedFunction>::new_T_263::<WasmExportedFunction>(
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, WasmExportedFunction>(
            PropertyDescriptor::value(&raw const desc),
            SourceLocation::CurrentIfDebug(),
        ),
    )
}

/// Call an exported wasm function by name. Returns -1 if the export does not
/// exist or throws an error. Errors are cleared from the isolate before
/// returning. {exception} is set to a string representation of the exception (if
/// set and an exception occurs).
pub unsafe fn CallWasmFunctionForTesting(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
    name: *const i8,
    args: base_Vector_d161b<DirectHandle<Object>>,
    exception: *mut unique_ptr_const_i8_array,
) -> i32 {
    let maybe_export = GetExportedFunction(isolate, instance, name);
    let mut exported_function = DirectHandle::<WasmExportedFunction>::new();
    if !maybe_export.internal_ToHandle_T_const_282_87837(&raw mut exported_function) {
        return -1;
    }
    // Call the JS function.
    let undefined = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
        FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    let retval = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<WasmExportedFunction>(exported_function),
        undefined,
        args,
    ));
    // The result should be a number.
    if retval.is_null() {
        if !exception.is_null() && !Isolate::is_execution_terminating(isolate) {
            let exception_string =
                Object::NoSideEffectsToString(isolate, direct_handle_Object(Isolate::exception(isolate), isolate));
            unique_ptr_const_i8_array::op_assign_515(
                exception,
                &mut rt::scoped(String_::ToCString(
                    exception_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0,
            );
        }
        Isolate::clear_internal_exception(isolate);
        return -1;
    }
    let mut result = retval.ToHandleChecked();
    // Multi-value returns, get the first return value (see InterpretWasmModule).
    if IsJSArray(result.internal_op_deref_const_1a7e3()) {
        let receiver =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(result, SourceLocation::CurrentIfDebug());
        result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            JSReceiver::GetElement(isolate, receiver, 0).ToHandleChecked(),
        );
    }
    if IsSmi_Tagged_Object(result.internal_op_deref_const_1a7e3()) {
        return Smi::ToInt(result.internal_op_deref_const_1a7e3());
    }
    if IsHeapNumber(result.internal_op_deref_const_1a7e3()) {
        return rt::f64_to_i32(HeapNumber::value(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ));
    }
    if IsBigInt(result.internal_op_deref_const_1a7e3()) {
        return BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as i32;
    }
    -1
}

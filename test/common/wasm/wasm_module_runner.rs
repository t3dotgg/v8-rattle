// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-module-runner.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_u8, UniqueCopyOf_Vector_const_u8};
use crate::src::base::vector::{VectorOf_const_u8, Vector_const_DirectHandle_Object, Vector_const_u8};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::allocation_type;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_const_i8_array;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandleVector_Object, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_WasmExportedFunction, DirectHandle_WasmInstanceObject, HandleScope, direct_handle_Object,
    direct_handle_Smi,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Map, MaybeDirectHandle_Object,
    MaybeDirectHandle_WasmInstanceObject, MaybeDirectHandle_WasmModuleObject,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_BigInt_Object_Tagged, Cast_HeapNumber_Object_Tagged, Cast_JSObject_Object_Handle,
    Cast_JSReceiver_Object_DirectHandle,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{IsBigInt, IsHeapNumber, IsJSArray, IsJSFunction};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::wasm::value_type::{kBottom, kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef, kRefNull, kS128, kTop, kVoid};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::common::copies::src::handles::maybe_handles::MaybeDirectHandle_WasmExportedFunction;
use crate::test_::common::copies::src::objects::casting::Cast_c53b;

pub unsafe fn CompileForTesting(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    bytes: Vector_const_u8,
) -> MaybeDirectHandle_WasmModuleObject {
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    let module: MaybeDirectHandle_WasmModuleObject = {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_3, UniqueArray_u8);
        rt::temp!(t_2, UniqueArray_const_u8);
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
                UniqueArray_const_u8::ctor_u8(t_2.p(), {
                    UniqueCopyOf_Vector_const_u8(t_3.p(), bytes);
                    t_3.live()
                });
                t_2.live()
            },
            string_view::__Cr_new_41bb1(),
            MaybeDirectHandle_Map::new(),
        )
    };
    module
}

pub unsafe fn CompileAndInstantiateForTesting(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    bytes: Vector_const_u8,
) -> MaybeDirectHandle_WasmInstanceObject {
    let module = CompileForTesting(isolate, thrower, bytes);
    if module.is_null() {
        return MaybeDirectHandle_WasmInstanceObject::new();
    }
    WasmEngine::SyncInstantiate(
        GetWasmEngine(),
        isolate,
        thrower,
        module.ToHandleChecked(),
        MaybeDirectHandle_JSReceiver::new(),
        MaybeDirectHandle_Map::new(),
    )
}

pub unsafe fn MakeDefaultArguments(
    ret: *mut DirectHandleVector_Object,
    isolate: *mut Isolate,
    sig: *const FunctionSig,
) {
    let param_count = FunctionSig::parameter_count(sig);
    DirectHandleVector_Object::ctor_Isolate(ret, isolate, param_count);
    let _arguments = rt::guard(ret);
    for i in 0..param_count {
        match FunctionSig::GetParam(sig, i).base.kind() {
            kI32 | kF32 | kF64 | kS128 => {
                // Argument here for kS128 does not matter as we should error out before
                // hitting this case.
                *DirectHandleVector_Object::op_index(ret, i) =
                    DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(i as i32), isolate));
            }
            kI64 => {
                *DirectHandleVector_Object::op_index(ret, i) = DirectHandle_Object::new_BigInt(
                    BigInt::FromInt64_Isolate(isolate, i as isize, allocation_type::kYoung),
                );
            }
            kRefNull => {
                *DirectHandleVector_Object::op_index(ret, i) = DirectHandle_Object::new_Null(
                    FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                );
            }
            kRef => {
                *DirectHandleVector_Object::op_index(ret, i) = DirectHandle_Object::new_Undefined(
                    FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                );
            }
            kI8 | kI16 | kF16 | kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
    _arguments.forget();
}

pub unsafe fn CompileAndRunWasmModule(isolate: *mut Isolate, module_start: *const u8, module_end: *const u8) -> i32 {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, isolate, c"CompileAndRunWasmModule".as_ptr());
    let _thrower = rt::guard(thrower);
    let instance = CompileAndInstantiateForTesting(
        isolate,
        thrower,
        VectorOf_const_u8(module_start, rt::ptr_diff(module_end, module_start) as usize),
    );
    if instance.is_null() {
        return -1;
    }
    CallWasmFunctionForTesting(
        isolate,
        instance.ToHandleChecked(),
        c"main".as_ptr(),
        Vector_const_DirectHandle_Object::new(),
        std::ptr::null_mut::<unique_ptr_const_i8_array>(),
    )
}

pub unsafe fn GetExportedFunction(
    isolate: *mut Isolate,
    instance: DirectHandle_WasmInstanceObject,
    name: *const i8,
) -> MaybeDirectHandle_WasmExportedFunction {
    let mut exports_object = DirectHandle_JSObject::new();
    let exports = DirectHandle_Name::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"exports".as_ptr(), __size_: 7 },
    ));
    exports_object = DirectHandle_JSObject::new_JSObject(Cast_JSObject_Object_Handle(
        JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            DirectHandle_JSReceiver::new_WasmInstanceObject(instance),
            exports,
        )
        .ToHandleChecked(),
        SourceLocation::CurrentIfDebug(),
    ));
    let main_name = DirectHandle_Name::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        name,
        allocation_type::kYoung,
    ));
    let mut desc = PropertyDescriptor::new();
    let property_found = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(exports_object),
        DirectHandle_Object::new_Name_DirectHandle_Name(main_name),
        &raw mut desc,
    );
    if !property_found.FromMaybe(&false) {
        return MaybeDirectHandle_WasmExportedFunction::new();
    }
    if !IsJSFunction(PropertyDescriptor::value(&raw const desc).op_deref().base) {
        return MaybeDirectHandle_WasmExportedFunction::new();
    }
    MaybeDirectHandle_WasmExportedFunction::new_WasmExportedFunction(Cast_c53b(
        PropertyDescriptor::value(&raw const desc),
        SourceLocation::CurrentIfDebug(),
    ))
}

pub unsafe fn CallWasmFunctionForTesting(
    isolate: *mut Isolate,
    instance: DirectHandle_WasmInstanceObject,
    name: *const i8,
    args: Vector_const_DirectHandle_Object,
    exception: *mut unique_ptr_const_i8_array,
) -> i32 {
    let maybe_export = GetExportedFunction(isolate, instance, name);
    let mut exported_function = DirectHandle_WasmExportedFunction::new();
    if !maybe_export.ToHandle_WasmExportedFunction(&raw mut exported_function) {
        return -1;
    }
    // Call the JS function.
    let undefined = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ));
    let retval = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Execution::Call(
        isolate,
        DirectHandle_Object::new_WasmExportedFunction(exported_function),
        undefined,
        args,
    ));
    // The result should be a number.
    if retval.is_null() {
        if !exception.is_null() && !Isolate::is_execution_terminating(isolate) {
            let exception_string =
                Object::NoSideEffectsToString(isolate, direct_handle_Object(Isolate::exception(isolate), isolate));
            unique_ptr_const_i8_array::op_assign_i8_array_2faf(
                exception,
                &mut rt::scoped(String_::ToCString(
                    exception_string.op_arrow().op_arrow().op_arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0,
            );
        }
        Isolate::clear_internal_exception(isolate);
        return -1;
    }
    let mut result: DirectHandle_Object = retval.ToHandleChecked();
    // Multi-value returns, get the first return value (see InterpretWasmModule).
    if IsJSArray(result.op_deref()) {
        let receiver = Cast_JSReceiver_Object_DirectHandle(result, SourceLocation::CurrentIfDebug());
        result = DirectHandle_Object::new_Object(JSReceiver::GetElement(isolate, receiver, 0).ToHandleChecked());
    }
    if IsSmi_Tagged_Object(result.op_deref()) {
        return Smi::ToInt(result.op_deref());
    }
    if IsHeapNumber(result.op_deref()) {
        return rt::f64_to_i32(HeapNumber::value(
            Cast_HeapNumber_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        ));
    }
    if IsBigInt(result.op_deref()) {
        return BigInt::AsInt64(
            Cast_BigInt_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as i32;
    }
    -1
}

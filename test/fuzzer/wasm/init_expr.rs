// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/init-expr.cc

use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_local_handle::HandleScope;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage,
};
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_u8, UniqueCopyOf_Vector_const_u8};
use crate::src::base::vector::{Vector_const_DirectHandle_Object, Vector_const_u8};
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::logging::{CmpEQImpl_isize_isize, CmpEQImpl_usize_u32};
use crate::src::copies::lib::__math::traits::{signbit_void, signbit_void_f64};
use crate::src::copies::lib::__vector::vector::vector_WasmGlobal;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_WasmInstanceObject, DirectHandle_WasmModuleObject,
    direct_handle_WasmInternalFunction_Tagged_WasmInternalFunction,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Map, MaybeDirectHandle_WasmModuleObject,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_BigInt_Object_Tagged, Cast_HeapNumber_Object_Tagged, Cast_JSObject_Object_Handle,
    Cast_WasmFuncRef_Object_Tagged, Cast_WasmGlobalObject_256b,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{IsBigInt, IsHeapNumber, IsWasmFuncRef};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManaged_NativeModule_Ptr;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::oddball_predicates::{IsNull, IsUndefined, IsWasmNull};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::fuzzing::random_module_generation::GenerateWasmModuleForInitExpressions;
use crate::src::wasm::value_type::{kF32, kF64, kI32, kI64, kRef, kRefNull, kWasmFuncRef};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::ModuleWireBytes;
use crate::src::wasm::wasm_objects::{
    WasmExportedFunction, WasmFuncRef, WasmGlobalObject, WasmInstanceObject, WasmInternalFunction, WasmModuleObject,
    WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_subtyping::IsSubtypeOf_ValueType_ValueType_WasmModule_ptr;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::logging::{CmpEQImpl_f32_f32, CmpEQImpl_f64_f64};
use crate::test_::common::copies::src::objects::casting::Cast_976b;
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::common::wasm::fuzzer_common::{
    CompileTimeImportsForFuzzing, EnableExperimentalWasmFeatures, GenerateTestCase, PrintValue, ResetTypeCanonicalizer,
    ValuesEquivalent,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

pub unsafe fn IsNullOrWasmNull(obj: Tagged_Object) -> bool { IsNull(obj) || IsWasmNull(obj) }

pub unsafe fn GetExport(
    isolate: *mut Isolate,
    instance: DirectHandle_WasmInstanceObject,
    name: *const i8,
) -> DirectHandle_Object {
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
    rt::check!(property_found.FromMaybe(&false), V8_Fatal, c"property_found.FromMaybe(false)");
    DirectHandle_Object::new_JSAny(PropertyDescriptor::value(&raw const desc))
}

pub unsafe fn FuzzIt(data: Vector_const_u8) {
    let support = FuzzerSupport::Get();
    let isolate = FuzzerSupport::GetIsolate(support);
    let i_isolate = isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"FuzzIt".as_ptr());
    let _zone = rt::guard(zone);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, FuzzerSupport::GetContext(support));
    let _context_scope = rt::guard(context_scope);
    // Disable the optimizing compiler. The init expressions can be huge and might
    // produce long compilation times. The function is only used as a reference
    // and only run once, so use liftoff only as it allows much faster fuzzing.
    FlagValue_bool::Set(&raw mut (*v8_flags.p()).liftoff_only, true);
    // We explicitly enable staged WebAssembly features here to increase fuzzer
    // coverage. For libfuzzer fuzzers it is not possible that the fuzzer enables
    // the flag by itself.
    EnableExperimentalWasmFeatures(isolate);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(i_isolate));
    // Clear recursive groups: The fuzzer creates random types in every run. These
    // are saved as recursive groups as part of the type canonicalizer, but types
    // from previous runs just waste memory.
    ResetTypeCanonicalizer(isolate);
    let mut expression_count: usize = 0;
    let bytes: Vector_const_u8 =
        GenerateWasmModuleForInitExpressions(zone, data, &raw mut expression_count).to_Vector_const_u8_u8();
    let wire_bytes = ModuleWireBytes::new_u8_ptr(bytes.begin(), bytes.end());
    let enabled_features = WasmEnabledFeatures::FromIsolate(i_isolate);
    let valid: bool = {
        rt::temp!(t_1, CompileTimeImports);
        WasmEngine::SyncValidate(
            GetWasmEngine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImportsForFuzzing(t_1.p());
                t_1.live()
            },
            wire_bytes.module_bytes(),
        )
    };
    if (*v8_flags.p()).wasm_fuzzer_gen_test.to_bool() {
        GenerateTestCase(i_isolate, wire_bytes, valid);
    }
    rt::check!(valid, V8_Fatal, c"valid");
    rt::local!(eager_compile, FlagScope_bool);
    FlagScope_bool::ctor(eager_compile, &raw mut (*v8_flags.p()).wasm_lazy_compilation, false);
    let _eager_compile = rt::guard(eager_compile);
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, i_isolate, c"WasmFuzzerSyncCompile".as_ptr());
    let _thrower = rt::guard(thrower);
    let compiled_module: MaybeDirectHandle_WasmModuleObject = {
        rt::temp!(t_2, CompileTimeImports);
        rt::temp!(t_4, UniqueArray_u8);
        rt::temp!(t_3, UniqueArray_const_u8);
        WasmEngine::SyncCompile(
            GetWasmEngine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImportsForFuzzing(t_2.p());
                t_2.live()
            },
            thrower,
            {
                UniqueArray_const_u8::ctor_u8(t_3.p(), {
                    UniqueCopyOf_Vector_const_u8(t_4.p(), bytes);
                    t_4.live()
                });
                t_3.live()
            },
            string_view::__Cr_new_41bb1(),
            MaybeDirectHandle_Map::new(),
        )
    };
    rt::check!(!compiled_module.is_null(), V8_Fatal, c"!compiled_module.is_null()");
    rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
    ErrorThrower::Reset(thrower);
    rt::check!(!Isolate::has_exception(i_isolate), V8_Fatal, c"!i_isolate->has_exception()");
    let module_object: DirectHandle_WasmModuleObject = compiled_module.ToHandleChecked();
    let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
    let _native_module = rt::guard(&raw mut native_module);
    let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
    let instance: DirectHandle_WasmInstanceObject = WasmEngine::SyncInstantiate(
        GetWasmEngine(),
        i_isolate,
        thrower,
        module_object,
        MaybeDirectHandle_JSReceiver::new(),
        MaybeDirectHandle_Map::new(),
    )
    .ToHandleChecked();
    let _cmp = CmpEQImpl_usize_u32(expression_count, (*module).num_declared_functions);
    rt::check!(_cmp, V8_Fatal, c"expression_count == module->num_declared_functions");
    let mut i: usize = 0;
    while i < expression_count {
        {
            rt::local!(buffer, [i8; 22]);
            rt::snprintf(buffer as *mut i8, size_of::<[i8; 22]>(), c"f%zu".as_ptr(), rt::va!(i));
            // Execute corresponding function.
            let function =
                Cast_976b(GetExport(i_isolate, instance, buffer as *const i8), SourceLocation::CurrentIfDebug());
            let undefined = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                i_isolate,
            )
                as *mut FactoryBase_Factory));
            let function_result = DirectHandle_Object::new_Object(
                Execution::Call(
                    i_isolate,
                    DirectHandle_Object::new_WasmExportedFunction(function),
                    undefined,
                    Vector_const_DirectHandle_Object::new(),
                )
                .ToHandleChecked(),
            );
            // Get global value.
            rt::snprintf(buffer as *mut i8, size_of::<[i8; 22]>(), c"g%zu".as_ptr(), rt::va!(i));
            let global = Cast_WasmGlobalObject_256b(
                GetExport(i_isolate, instance, buffer as *const i8),
                SourceLocation::CurrentIfDebug(),
            );
            match WasmGlobalObject::unsafe_type(global.op_arrow().op_arrow().op_arrow()).base.kind() {
                kF32 => {
                    let global_val = WasmGlobalObject::GetF32(global.op_arrow().op_arrow().op_arrow());
                    let mut func_val = 0.0f32;
                    if IsSmi_Tagged_Object(function_result.op_deref()) {
                        func_val = Smi::ToInt(function_result.op_deref()) as f32;
                    } else {
                        rt::check!(
                            IsHeapNumber(function_result.op_deref()),
                            V8_Fatal,
                            c"IsHeapNumber(*function_result)"
                        );
                        func_val = HeapNumber::value(
                            Cast_HeapNumber_Object_Tagged(function_result.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                        ) as f32;
                    }
                    if isnan(func_val) {
                        rt::check!(isnan(global_val), V8_Fatal, c"std::isnan(global_val)");
                    } else {
                        let _cmp = CmpEQImpl_f32_f32(func_val, global_val);
                        rt::check!(_cmp, V8_Fatal, c"func_val == global_val");
                        let _cmp = CmpEQImpl_bool_bool(signbit_void(func_val), signbit_void(global_val));
                        rt::check!(_cmp, V8_Fatal, c"std::signbit(func_val) == std::signbit(global_val)");
                    }
                }
                kF64 => {
                    let global_val = WasmGlobalObject::GetF64(global.op_arrow().op_arrow().op_arrow());
                    let mut func_val = 0.0f64;
                    if IsSmi_Tagged_Object(function_result.op_deref()) {
                        func_val = Smi::ToInt(function_result.op_deref()) as f64;
                    } else {
                        rt::check!(
                            IsHeapNumber(function_result.op_deref()),
                            V8_Fatal,
                            c"IsHeapNumber(*function_result)"
                        );
                        func_val = HeapNumber::value(
                            Cast_HeapNumber_Object_Tagged(function_result.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                        );
                    }
                    if isnan_f64(func_val) {
                        rt::check!(isnan_f64(global_val), V8_Fatal, c"std::isnan(global_val)");
                    } else {
                        let _cmp = CmpEQImpl_f64_f64(func_val, global_val);
                        rt::check!(_cmp, V8_Fatal, c"func_val == global_val");
                        let _cmp = CmpEQImpl_bool_bool(signbit_void_f64(func_val), signbit_void_f64(global_val));
                        rt::check!(_cmp, V8_Fatal, c"std::signbit(func_val) == std::signbit(global_val)");
                    }
                }
                kI32 => {
                    let global_val = WasmGlobalObject::GetI32(global.op_arrow().op_arrow().op_arrow());
                    let mut func_val: i32 = 0;
                    if IsSmi_Tagged_Object(function_result.op_deref()) {
                        func_val = Smi::ToInt(function_result.op_deref());
                    } else {
                        rt::check!(
                            IsHeapNumber(function_result.op_deref()),
                            V8_Fatal,
                            c"IsHeapNumber(*function_result)"
                        );
                        func_val = rt::f64_to_i32(HeapNumber::value(
                            Cast_HeapNumber_Object_Tagged(function_result.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                        ));
                    }
                    let _cmp = CmpEQImpl_i32_i32(func_val, global_val);
                    rt::check!(_cmp, V8_Fatal, c"func_val == global_val");
                }
                kI64 => {
                    let global_val = WasmGlobalObject::GetI64(global.op_arrow().op_arrow().op_arrow());
                    let mut func_val: isize = 0;
                    if IsSmi_Tagged_Object(function_result.op_deref()) {
                        func_val = Smi::ToInt(function_result.op_deref()) as isize;
                    } else {
                        rt::check!(IsBigInt(function_result.op_deref()), V8_Fatal, c"IsBigInt(*function_result)");
                        let mut lossless = false;
                        func_val = BigInt::AsInt64(
                            Cast_BigInt_Object_Tagged(function_result.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            &raw mut lossless,
                        );
                        rt::check!(lossless, V8_Fatal, c"lossless");
                    }
                    let _cmp = CmpEQImpl_isize_isize(func_val, global_val);
                    rt::check!(_cmp, V8_Fatal, c"func_val == global_val");
                }
                kRef | kRefNull => {
                    // For reference types the expectations are more limited.
                    // Any struct.new would create a new object, so reference equality
                    // comparisons will not work.
                    let global_val = WasmGlobalObject::GetRef(global.op_arrow().op_arrow().op_arrow());
                    let _cmp = CmpEQImpl_bool_bool(
                        IsUndefined(global_val.op_deref()),
                        IsUndefined(function_result.op_deref()),
                    );
                    rt::check!(_cmp, V8_Fatal, c"IsUndefined(*global_val) == IsUndefined(*function_result)");
                    let _cmp = CmpEQImpl_bool_bool(
                        IsNullOrWasmNull(global_val.op_deref()),
                        IsNullOrWasmNull(function_result.op_deref()),
                    );
                    rt::check!(_cmp, V8_Fatal, c"IsNullOrWasmNull(*global_val) == IsNullOrWasmNull(*function_result)");
                    if !IsNullOrWasmNull(global_val.op_deref()) {
                        if IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                            WasmGlobalObject::unsafe_type(global.op_arrow().op_arrow().op_arrow()),
                            kWasmFuncRef.base.to_ValueType(),
                            module,
                        ) {
                            rt::check!(IsWasmFuncRef(global_val.op_deref()), V8_Fatal, c"IsWasmFuncRef(*global_val)");
                            rt::check!(
                                WasmExportedFunction::IsWasmExportedFunction(function_result.op_deref()),
                                V8_Fatal,
                                c"WasmExportedFunction::IsWasmExportedFunction(*function_result)"
                            );
                            rt::check!(WasmInternalFunction::GetOrCreateExternal(direct_handle_WasmInternalFunction_Tagged_WasmInternalFunction(WasmFuncRef::internal(Cast_WasmFuncRef_Object_Tagged(global_val.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(), IsolateForSandbox::new_Isolate(i_isolate)), i_isolate)).op_deref().base.base.op_eq_1_usize(function_result.op_deref().base), V8_Fatal, c"*WasmInternalFunction::GetOrCreateExternal(direct_handle( Cast<WasmFuncRef>(*global_val)->internal(i_isolate), i_isolate)) == *function_result");
                        } else {
                            // On arrays and structs, perform a deep comparison.
                            let trusted_instance_data = WasmInstanceObject::trusted_data(
                                instance.op_arrow().op_arrow().op_arrow(),
                                IsolateForSandbox::new_Isolate(i_isolate),
                            );
                            let global_value = WasmTrustedInstanceData::GetGlobalValue(
                                trusted_instance_data.op_arrow(),
                                i_isolate,
                                vector_WasmGlobal::op_index_const(
                                    &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.op_arrow()))
                                        .globals,
                                    i,
                                ),
                            );
                            rt::local!(func_value, WasmValue);
                            WasmValue::ctor_DirectHandle_Object(
                                func_value,
                                function_result,
                                WasmValue::type_(&raw const global_value),
                            );
                            if !ValuesEquivalent(&raw const global_value, func_value, i_isolate) {
                                rt::local!(str_, stringstream);
                                stringstream::ctor(str_);
                                let _str = rt::guard(str_);
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (str_ as *mut u8).add(16) as *mut ostream,
                                            c"Equality check failed for global #".as_ptr(),
                                        ),
                                        i,
                                    ),
                                    c". Global value: ".as_ptr(),
                                );
                                PrintValue((str_ as *mut u8).add(16) as *mut ostream, &raw const global_value);
                                op_shl_char_traits_i8_i8_ptr(
                                    (str_ as *mut u8).add(16) as *mut ostream,
                                    c", Function value:   ".as_ptr(),
                                );
                                PrintValue((str_ as *mut u8).add(16) as *mut ostream, func_value);
                                {
                                    rt::temp!(t_5, string);
                                    V8_Fatal(
                                        c"%s\n".as_ptr(),
                                        rt::va!(string::c_str({
                                            stringstream::str__const(t_5.p(), str_);
                                            t_5.live()
                                        })),
                                    )
                                }
                            }
                        }
                    }
                }
                _ => {
                    FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    // Libfuzzer allows to specify a limit on the input size, which is set to 500
    // bytes. Centipede ignores this though, so check explicitly against a
    // slightly larger limit.
    // Returning -1 tells the fuzzer to drop this input.
    if size > 512 {
        return -1;
    }
    FuzzIt(Vector_const_u8::new_u8_ptr(data, size));
    0
}

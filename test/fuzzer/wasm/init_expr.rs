// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/init-expr.cc

use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorWasmGlobal;
use crate::src::base::logging::{check, check_eq, check_eq_4, cmp_eq_impl_bool, fatal_2, unimplemented, v8_fatal};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::AllocationType;
use crate::src::copies::base::logging::{cmp_eq_impl_isize_isize, cmp_eq_impl_u32};
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{is_bigint, is_heap_number, is_wasm_func_ref};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{is_null_object, is_undefined_object, is_wasm_null};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::fuzzing::random_module_generation::generate_wasm_module_for_init_expressions;
use crate::src::wasm::value_type::{ValueKind, WASM_FUNC_REF};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::ModuleWireBytes;
use crate::src::wasm::wasm_objects::{
    WasmExportedFunction, WasmFuncRef, WasmGlobalObject, WasmInstanceObject, WasmInternalFunction, WasmModuleObject,
    WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_subtyping::is_subtype_of_value_type;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::logging::{cmp_eq_impl_f32, cmp_eq_impl_f64};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common::{
    compile_time_imports_for_fuzzing, enable_experimental_wasm_features, generate_test_case, print_value,
    reset_type_canonicalizer, values_equivalent,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::offset_of;

pub unsafe fn is_null_or_wasm_null(obj: TaggedObject) -> bool { is_null_object(obj) || is_wasm_null(obj) }

pub unsafe fn get_export(
    isolate: *mut Isolate,
    instance: DirectHandle<WasmInstanceObject>,
    name: *const i8,
) -> DirectHandle<Object> {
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
    check!(property_found.from_maybe(&false), c"property_found.FromMaybe(false)");
    DirectHandle::from_handle_js_any(PropertyDescriptor::value(&raw const desc))
}

pub unsafe fn fuzz_it(data: ConstVector<u8>) {
    let support = FuzzerSupport::get();
    let isolate = FuzzerSupport::get_isolate(support);
    let i_isolate = isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"FuzzIt".as_ptr()));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(FuzzerSupport::get_context(support)));
    // Disable the optimizing compiler. The init expressions can be huge and might
    // produce long compilation times. The function is only used as a reference
    // and only run once, so use liftoff only as it allows much faster fuzzing.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).liftoff_only, true);
    // We explicitly enable staged WebAssembly features here to increase fuzzer
    // coverage. For libfuzzer fuzzers it is not possible that the fuzzer enables
    // the flag by itself.
    enable_experimental_wasm_features(isolate);
    rt::object!(try_catch = TryCatch::construct(isolate));
    let _scope = rt::scoped(handles::HandleScope::new(i_isolate));
    // Clear recursive groups: The fuzzer creates random types in every run. These
    // are saved as recursive groups as part of the type canonicalizer, but types
    // from previous runs just waste memory.
    reset_type_canonicalizer(isolate);
    let mut expression_count: usize = 0;
    let bytes = generate_wasm_module_for_init_expressions(zone, data, &raw mut expression_count).to_u8_vector();
    let wire_bytes = ModuleWireBytes::with_start(bytes.begin(), bytes.end());
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let valid: bool = {
        rt::temp!(t, CompileTimeImports);
        WasmEngine::sync_validate(
            get_wasm_engine(),
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            wire_bytes.module_bytes(),
        )
    };
    if (*V8_FLAGS.p()).wasm_fuzzer_gen_test.to_bool() {
        generate_test_case(i_isolate, wire_bytes, valid);
    }
    check!(valid, c"valid");
    rt::object!(eager_compile = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false));
    rt::object!(thrower = ErrorThrower::construct(i_isolate, c"WasmFuzzerSyncCompile".as_ptr()));
    let compiled_module: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        WasmEngine::sync_compile(
            get_wasm_engine(),
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::construct_2(t_3.p(), {
                    unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t_2.p(), bytes);
                    t_2.live()
                });
                t_3.live()
            },
            basic_string_view::<i8, CharTraitsI8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    check!(!compiled_module.is_null(), c"!compiled_module.is_null()");
    check!(!ErrorThrower::error(thrower), c"!thrower.error()");
    ErrorThrower::reset(thrower);
    check!(!Isolate::has_exception(i_isolate), c"!i_isolate->has_exception()");
    let module_object = compiled_module.to_handle_checked();
    rt::scoped!(
        CppGCManagedPtr<NativeModule>,
        native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
    );
    let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
    let instance = WasmEngine::sync_instantiate(
        get_wasm_engine(),
        i_isolate,
        thrower,
        module_object,
        MaybeDirectHandle::<JSReceiver>::new(),
        MaybeDirectHandle::<Map>::new(),
    )
    .to_handle_checked();
    {
        let _cmp = cmp_eq_impl_u32(expression_count, (*module).num_declared_functions);
        rt::check!(_cmp, v8_fatal, c"expression_count == module->num_declared_functions");
    }
    let mut i: usize = 0;
    while i < expression_count {
        {
            rt::local!(buffer, [i8; 22]);
            rt::snprintf(buffer as *mut i8, size_of::<[i8; 22]>(), c"f%zu".as_ptr(), rt::va!(i));
            // Execute corresponding function.
            let function = cast::<DirectHandle<Object>, DirectHandle<WasmExportedFunction>, WasmExportedFunction, Object>(
                get_export(i_isolate, instance, buffer as *const i8),
            );
            let undefined = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            ));
            let function_result = DirectHandle::<Object>::from_handle(
                Execution::call(
                    i_isolate,
                    DirectHandle::<Object>::from_direct_handle_wasm_exported_function(function),
                    undefined,
                    ConstVector::<DirectHandle<Object>>::new(),
                )
                .to_handle_checked(),
            );
            // Get global value.
            rt::snprintf(buffer as *mut i8, size_of::<[i8; 22]>(), c"g%zu".as_ptr(), rt::va!(i));
            let global = cast::<DirectHandle<Object>, DirectHandle<WasmGlobalObject>, WasmGlobalObject, Object>(
                get_export(i_isolate, instance, buffer as *const i8),
            );
            match WasmGlobalObject::unsafe_type(global.arrow().arrow().arrow()).base.kind() {
                ValueKind::F32 => {
                    let global_val = WasmGlobalObject::get_f32(global.arrow().arrow().arrow());
                    let mut func_val: f32 = if is_smi_object(function_result.deref_object()) {
                        Smi::to_int(function_result.deref_object()) as f32
                    } else {
                        check!(is_heap_number(function_result.deref_object()), c"IsHeapNumber(*function_result)");
                        HeapNumber::value(
                            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(
                                function_result.deref_object(),
                            )
                            .arrow(),
                        ) as f32
                    };
                    if isnan(func_val) {
                        rt::check!(isnan(global_val), v8_fatal, c"std::isnan(global_val)");
                    } else {
                        let _cmp = cmp_eq_impl_f32(func_val, global_val);
                        rt::check!(_cmp, v8_fatal, c"func_val == global_val");
                        let _cmp = cmp_eq_impl_bool(signbit(func_val), signbit(global_val));
                        rt::check!(_cmp, v8_fatal, c"std::signbit(func_val) == std::signbit(global_val)");
                    }
                }
                ValueKind::F64 => {
                    let global_val = WasmGlobalObject::get_f64(global.arrow().arrow().arrow());
                    let mut func_val: f64 = if is_smi_object(function_result.deref_object()) {
                        Smi::to_int(function_result.deref_object()) as f64
                    } else {
                        check!(is_heap_number(function_result.deref_object()), c"IsHeapNumber(*function_result)");
                        HeapNumber::value(
                            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(
                                function_result.deref_object(),
                            )
                            .arrow(),
                        )
                    };
                    if isnan_f64(func_val) {
                        rt::check!(isnan_f64(global_val), v8_fatal, c"std::isnan(global_val)");
                    } else {
                        let _cmp = cmp_eq_impl_f64(func_val, global_val);
                        rt::check!(_cmp, v8_fatal, c"func_val == global_val");
                        let _cmp = cmp_eq_impl_bool(signbit_f64(func_val), signbit_f64(global_val));
                        rt::check!(_cmp, v8_fatal, c"std::signbit(func_val) == std::signbit(global_val)");
                    }
                }
                ValueKind::I32 => {
                    let global_val = WasmGlobalObject::get_i32(global.arrow().arrow().arrow());
                    let mut func_val: i32 = if is_smi_object(function_result.deref_object()) {
                        Smi::to_int(function_result.deref_object())
                    } else {
                        check!(is_heap_number(function_result.deref_object()), c"IsHeapNumber(*function_result)");
                        rt::f64_to_i32(HeapNumber::value(
                            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(
                                function_result.deref_object(),
                            )
                            .arrow(),
                        ))
                    };
                    check_eq!(func_val, global_val, c"func_val == global_val");
                }
                ValueKind::I64 => {
                    let global_val = WasmGlobalObject::get_i64(global.arrow().arrow().arrow());
                    let func_val: isize;
                    if is_smi_object(function_result.deref_object()) {
                        func_val = Smi::to_int(function_result.deref_object()) as isize;
                    } else {
                        check!(is_bigint(function_result.deref_object()), c"IsBigInt(*function_result)");
                        let mut lossless = false;
                        func_val = BigInt::as_int64(
                            cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(function_result.deref_object())
                                .arrow(),
                            &raw mut lossless,
                        );
                        check!(lossless, c"lossless");
                    }
                    let _cmp = cmp_eq_impl_isize_isize(func_val, global_val);
                    rt::check!(_cmp, v8_fatal, c"func_val == global_val");
                }
                ValueKind::Ref | ValueKind::RefNull => {
                    // For reference types the expectations are more limited.
                    // Any struct.new would create a new object, so reference equality
                    // comparisons will not work.
                    let global_val = WasmGlobalObject::get_ref(global.arrow().arrow().arrow());
                    check_eq_4!(
                        is_undefined_object(global_val.deref_object()),
                        is_undefined_object(function_result.deref_object()),
                        c"IsUndefined(*global_val) == IsUndefined(*function_result)"
                    );
                    {
                        let _cmp = cmp_eq_impl_bool(
                            is_null_or_wasm_null(global_val.deref_object()),
                            is_null_or_wasm_null(function_result.deref_object()),
                        );
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"IsNullOrWasmNull(*global_val) == IsNullOrWasmNull(*function_result)"
                        );
                    }
                    if !is_null_or_wasm_null(global_val.deref_object()) {
                        if is_subtype_of_value_type(
                            WasmGlobalObject::unsafe_type(global.arrow().arrow().arrow()),
                            WASM_FUNC_REF.base.to_value_type(),
                            module,
                        ) {
                            // For any function the global should be an internal function
                            // whose external function equals the call result. (The call goes
                            // through JS conversions while the global is accessed directly.)
                            check!(is_wasm_func_ref(global_val.deref_object()), c"IsWasmFuncRef(*global_val)");
                            check!(
                                WasmExportedFunction::is_wasm_exported_function(function_result.deref_object()),
                                c"WasmExportedFunction::IsWasmExportedFunction(*function_result)"
                            );
                            check!(WasmInternalFunction::get_or_create_external(direct_handle_tagged::<Tagged<WasmInternalFunction>, WasmInternalFunction>(WasmFuncRef::internal(cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(global_val.deref_object()).arrow(), IsolateForSandbox::new::<Isolate>(i_isolate)), i_isolate)).deref().base.base.eq(function_result.deref_object().base), c"*WasmInternalFunction::GetOrCreateExternal(direct_handle( Cast<WasmFuncRef>(*global_val)->internal(i_isolate), i_isolate)) == *function_result");
                        } else {
                            // On arrays and structs, perform a deep comparison.
                            let trusted_instance_data = WasmInstanceObject::trusted_data(
                                instance.arrow().arrow().arrow(),
                                IsolateForSandbox::new::<Isolate>(i_isolate),
                            );
                            let global_value = WasmTrustedInstanceData::get_global_value(
                                trusted_instance_data.arrow(),
                                i_isolate,
                                VectorWasmGlobal::index_const(
                                    &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.arrow()))
                                        .globals,
                                    i,
                                ),
                            );
                            rt::local!(
                                func_value = WasmValue::construct_with_ref(
                                    function_result,
                                    WasmValue::type_(&raw const global_value)
                                )
                            );
                            if !values_equivalent(&raw const global_value, func_value, i_isolate) {
                                rt::object!(str_ = basic_stringstream::construct());
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(
                                            (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            c"Equality check failed for global #".as_ptr(),
                                        ),
                                        i,
                                    ),
                                    c". Global value: ".as_ptr(),
                                );
                                print_value(
                                    (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    &raw const global_value,
                                );
                                print_str(
                                    (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c", Function value:   ".as_ptr(),
                                );
                                print_value(
                                    (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    func_value,
                                );
                                fatal_2!(
                                    t,
                                    c"%s\n".as_ptr(),
                                    <basic_string<i8>>::c_str({
                                        basic_stringstream::str(t.p(), str_);
                                        t.live()
                                    })
                                );
                            }
                        }
                    }
                }
                _ => {
                    unimplemented!();
                }
            }
        }
        i += 1;
    }
}

#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    // Libfuzzer allows to specify a limit on the input size, which is set to 500
    // bytes. Centipede ignores this though, so check explicitly against a
    // slightly larger limit.
    // Returning -1 tells the fuzzer to drop this input.
    if size > 512 {
        return -1;
    }
    fuzz_it(ConstVector::<u8>::with_data(data, size));
    0
}

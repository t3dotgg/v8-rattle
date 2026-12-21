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
use crate::lib::ostream::print_str;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check, check_eq, unimplemented, v8_fatal};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::Vector;
use crate::src::common::globals::AllocationType;
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{is_bigint, is_heap_number, is_wasm_func_ref};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManagedPtr;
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
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::ModuleWireBytes;
use crate::src::wasm::wasm_objects::{
    WasmExportedFunction, WasmFuncRef, WasmGlobalObject, WasmInstanceObject, WasmInternalFunction, WasmModuleObject,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_subtyping::is_subtype_of_value_type;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common::{
    compile_time_imports_for_fuzzing, enable_experimental_wasm_features, generate_test_case, print_value,
    reset_type_canonicalizer, values_equivalent,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn is_null_or_wasm_null(obj: TaggedObject) -> bool { is_null_object(obj) || is_wasm_null(obj) }

pub unsafe fn get_export(
    isolate: Ptr<Isolate>,
    instance: DirectHandle<WasmInstanceObject>,
    name: Ptr<i8>,
) -> DirectHandle<Object, Handle<Object>> {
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
    check!(property_found.from_maybe(Ptr::to(&mut false)), c"property_found.FromMaybe(false)");
    DirectHandle::from_handle_js_any(desc.value())
}

pub unsafe fn fuzz_it(data: Vector<u8>) {
    let support = FuzzerSupport::get();
    let isolate = support.get_isolate();
    let i_isolate = isolate.cast::<Isolate>();
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"FuzzIt".p()));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(support.get_context()));
    // Disable the optimizing compiler. The init expressions can be huge and might
    // produce long compilation times. The function is only used as a reference
    // and only run once, so use liftoff only as it allows much faster fuzzing.
    V8_FLAGS.liftoff_only.set(true);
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
    let bytes = generate_wasm_module_for_init_expressions(zone, data, expression_count.p()).to_vector();
    let wire_bytes = ModuleWireBytes::with_start(bytes.begin(), bytes.end());
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let valid: bool = {
        rt::temp!(t, CompileTimeImports);
        get_wasm_engine().sync_validate(
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            wire_bytes.module_bytes(),
        )
    };
    if V8_FLAGS.wasm_fuzzer_gen_test.to_value() {
        generate_test_case(i_isolate, wire_bytes, valid);
    }
    check!(valid, c"valid");
    rt::object!(eager_compile = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), false));
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"WasmFuzzerSyncCompile".p()));
    let compiled_module: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8>);
        get_wasm_engine().sync_compile(
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            thrower.p(),
            {
                unique_copy_of(t_2.p(), bytes);
                t_3.p().construct_2(t_2.live());
                t_3.live()
            },
            string_view::new(),
            MaybeDirectHandle::new(),
        )
    };
    check!(!compiled_module.is_null(), c"!compiled_module.is_null()");
    check!(!thrower.error(), c"!thrower.error()");
    thrower.reset();
    check!(!i_isolate.has_exception(), c"!i_isolate->has_exception()");
    let module_object = compiled_module.to_handle_checked();
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
    let module = native_module.arrow_mut().module();
    let instance = get_wasm_engine()
        .sync_instantiate(i_isolate, thrower.p(), module_object, MaybeDirectHandle::new(), MaybeDirectHandle::new())
        .to_handle_checked();
    {
        let _cmp = expression_count == module.num_declared_functions as usize;
        rt::check!(_cmp, v8_fatal, c"expression_count == module->num_declared_functions");
    }
    let mut i: usize = 0;
    while i < expression_count {
        {
            rt::local!(buffer, [i8; 22]);
            rt::snprintf(buffer.cast::<i8>(), rt::len(buffer), c"f%zu".p(), rt::va!(i));
            // Execute corresponding function.
            let function = cast::<WasmExportedFunction, Object, _, DirectHandle<WasmExportedFunction>>(get_export(
                i_isolate,
                instance,
                buffer.cast(),
            ));
            let undefined =
                DirectHandle::<Object, Handle<Object>>::from_handle_undefined(i_isolate.factory().undefined_value());
            let function_result = DirectHandle::<Object, Handle<Object>>::from_handle(
                Execution::call(
                    i_isolate,
                    DirectHandle::from_direct_handle_wasm_exported_function(function),
                    undefined,
                    Vector::new(),
                )
                .to_handle_checked_2(),
            );
            // Get global value.
            rt::snprintf(buffer.cast::<i8>(), rt::len(buffer), c"g%zu".p(), rt::va!(i));
            let global = cast::<WasmGlobalObject, Object, _, DirectHandle<WasmGlobalObject>>(get_export(
                i_isolate,
                instance,
                buffer.cast(),
            ));
            match global.unsafe_type().kind() {
                ValueKind::F32 => {
                    let global_val = global.get_f32();
                    let mut func_val: f32 = if is_smi_object(function_result.deref_object()) {
                        Smi::to_int(function_result.deref_object()) as f32
                    } else {
                        check!(is_heap_number(function_result.deref_object()), c"IsHeapNumber(*function_result)");
                        cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(function_result.deref_object()).value() as f32
                    };
                    if isnan(func_val) {
                        rt::check!(isnan(global_val), v8_fatal, c"std::isnan(global_val)");
                    } else {
                        let _cmp = func_val == global_val;
                        rt::check!(_cmp, v8_fatal, c"func_val == global_val");
                        let _cmp = signbit(func_val) == signbit(global_val);
                        rt::check!(_cmp, v8_fatal, c"std::signbit(func_val) == std::signbit(global_val)");
                    }
                }
                ValueKind::F64 => {
                    let global_val = global.get_f64();
                    let mut func_val: f64 = if is_smi_object(function_result.deref_object()) {
                        Smi::to_int(function_result.deref_object()) as f64
                    } else {
                        check!(is_heap_number(function_result.deref_object()), c"IsHeapNumber(*function_result)");
                        cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(function_result.deref_object()).value()
                    };
                    if isnan_f64(func_val) {
                        rt::check!(isnan_f64(global_val), v8_fatal, c"std::isnan(global_val)");
                    } else {
                        let _cmp = func_val == global_val;
                        rt::check!(_cmp, v8_fatal, c"func_val == global_val");
                        let _cmp = signbit_f64(func_val) == signbit_f64(global_val);
                        rt::check!(_cmp, v8_fatal, c"std::signbit(func_val) == std::signbit(global_val)");
                    }
                }
                ValueKind::I32 => {
                    let global_val = global.get_i32();
                    let mut func_val: i32 = if is_smi_object(function_result.deref_object()) {
                        Smi::to_int(function_result.deref_object())
                    } else {
                        check!(is_heap_number(function_result.deref_object()), c"IsHeapNumber(*function_result)");
                        rt::f64_to_i32(
                            cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(function_result.deref_object()).value(),
                        )
                    };
                    check_eq!(func_val, global_val, c"func_val == global_val");
                }
                ValueKind::I64 => {
                    let global_val = global.get_i64();
                    let func_val: isize;
                    if is_smi_object(function_result.deref_object()) {
                        func_val = Smi::to_int(function_result.deref_object()) as isize;
                    } else {
                        check!(is_bigint(function_result.deref_object()), c"IsBigInt(*function_result)");
                        let mut lossless = false;
                        func_val = cast::<BigInt, Object, _, Tagged<BigInt>>(function_result.deref_object())
                            .as_int64(lossless.p());
                        check!(lossless, c"lossless");
                    }
                    check_eq!(func_val, global_val, c"func_val == global_val");
                }
                ValueKind::Ref | ValueKind::RefNull => {
                    // For reference types the expectations are more limited.
                    // Any struct.new would create a new object, so reference equality
                    // comparisons will not work.
                    let global_val = global.get_ref();
                    check_eq!(
                        is_undefined_object(global_val.deref_object()),
                        is_undefined_object(function_result.deref_object()),
                        c"IsUndefined(*global_val) == IsUndefined(*function_result)"
                    );
                    {
                        let _cmp = is_null_or_wasm_null(global_val.deref_object())
                            == is_null_or_wasm_null(function_result.deref_object());
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"IsNullOrWasmNull(*global_val) == IsNullOrWasmNull(*function_result)"
                        );
                    }
                    if !is_null_or_wasm_null(global_val.deref_object()) {
                        if is_subtype_of_value_type(global.unsafe_type(), WASM_FUNC_REF.to_value_type(), module) {
                            // For any function the global should be an internal function
                            // whose external function equals the call result. (The call goes
                            // through JS conversions while the global is accessed directly.)
                            check!(is_wasm_func_ref(global_val.deref_object()), c"IsWasmFuncRef(*global_val)");
                            check!(
                                WasmExportedFunction::is_wasm_exported_function(function_result.deref_object()),
                                c"WasmExportedFunction::IsWasmExportedFunction(*function_result)"
                            );
                            check!(WasmInternalFunction::get_or_create_external(direct_handle_tagged(cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(global_val.deref_object()).internal(IsolateForSandbox::from_isolate(i_isolate)), i_isolate)).deref().base.base.eq(function_result.deref_object().base), c"*WasmInternalFunction::GetOrCreateExternal(direct_handle( Cast<WasmFuncRef>(*global_val)->internal(i_isolate), i_isolate)) == *function_result");
                        } else {
                            // On arrays and structs, perform a deep comparison.
                            let trusted_instance_data =
                                instance.trusted_data(IsolateForSandbox::from_isolate(i_isolate));
                            let global_value = trusted_instance_data
                                .get_global_value(i_isolate, trusted_instance_data.module().globals.index(i));
                            rt::local!(
                                func_value = WasmValue::construct_with_ref(function_result, global_value.type_())
                            );
                            if !values_equivalent(global_value.p(), func_value, i_isolate) {
                                rt::object!(str_ = stringstream::construct());
                                print_str(
                                    print_str(
                                        str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"Equality check failed for global #".p(),
                                    )
                                    .shl_usize(i),
                                    c". Global value: ".p(),
                                );
                                print_value(
                                    str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    global_value.p(),
                                );
                                print_str(
                                    str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c", Function value:   ".p(),
                                );
                                print_value(
                                    str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    func_value,
                                );
                                {
                                    rt::temp!(t, string);
                                    str_.str(t.p());
                                    v8_fatal(c"%s\n".p(), rt::va!(t.live().c_str()))
                                }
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
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 {
    // Libfuzzer allows to specify a limit on the input size, which is set to 500
    // bytes. Centipede ignores this though, so check explicitly against a
    // slightly larger limit.
    // Returning -1 tells the fuzzer to drop this input.
    if size > 512 {
        return -1;
    }
    fuzz_it(Vector::with_data(data, size));
    0
}

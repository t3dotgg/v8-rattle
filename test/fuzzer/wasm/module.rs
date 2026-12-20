// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/module.cc

use crate::include::v8_isolate;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::{Use, use_2};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::ConstVector;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::map::Map;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::ModuleWireBytes;
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::common::wasm::fuzzer_common::{
    DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS, compile_time_imports_for_fuzzing, enable_experimental_wasm_features,
    execute_against_reference, generate_test_case,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    let support = FuzzerSupport::get();
    let isolate = FuzzerSupport::get_isolate(support);
    // We reduce the maximum memory size and table size of WebAssembly instances
    // to avoid OOMs in the fuzzer.
    FlagValue::<u32>::set(&raw mut (*V8_FLAGS.p()).wasm_max_mem_pages, 32);
    FlagValue::<u32>::set(&raw mut (*V8_FLAGS.p()).wasm_max_table_size, 100);
    // Disable lazy compilation to find compiler bugs easier.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false);
    // Choose one of Liftoff or TurboFan, depending on the size of the input (we
    // can't use a dedicated byte from the input, because we want to be able to
    // pass Wasm modules unmodified to this fuzzer).
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).liftoff, (size & 1) != 0);
    // Disable wasm deoptimizations. Deoptimizations only make sense with both
    // Liftoff and Turbofan enabled while this fuzzer only tests for either one of
    // them,
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_deopt, false);
    let i_isolate = isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    // Clear any exceptions from a prior run.
    if Isolate::has_exception(i_isolate) {
        Isolate::clear_exception(i_isolate);
    }
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(FuzzerSupport::get_context(support)));
    // We explicitly enable staged/experimental WebAssembly features here to
    // increase fuzzer coverage. For libfuzzer fuzzers it is not possible that the
    // fuzzer enables the flag by itself.
    enable_experimental_wasm_features(isolate);
    rt::object!(try_catch = TryCatch::construct(isolate));
    let wire_bytes = ModuleWireBytes::with_start(data, data.add(size));
    let _scope = rt::scoped(handles::HandleScope::new(i_isolate));
    rt::object!(thrower = ErrorThrower::construct(i_isolate, c"wasm fuzzer".as_ptr()));
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let compiles: bool = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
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
                UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                    unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t_3.p(), wire_bytes.module_bytes());
                    t_3.live()
                });
                t_2.live()
            },
            basic_string_view::<i8, CharTraitsI8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle(&raw mut module_object)
    };
    if (*V8_FLAGS.p()).wasm_fuzzer_gen_test.to_bool() {
        generate_test_case(i_isolate, wire_bytes, compiles);
    }
    if compiles {
        use_2!(Use::new::<i32>(&mut execute_against_reference(
            i_isolate,
            module_object,
            DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS
        )));
    }
    // Pump the message loop and run micro tasks, e.g. GC finalization tasks.
    FuzzerSupport::pump_message_loop(support, MessageLoopBehavior::DoNotWait);
    v8_isolate::Isolate::perform_microtask_checkpoint(isolate);
    // Differently to fuzzers generating "always valid" wasm modules, also mark
    // invalid modules as interesting to have coverage-guidance for invalid cases.
    0
}

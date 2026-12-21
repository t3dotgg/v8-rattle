// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/module.cc

use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::string_view::string_view;
use crate::src::base::macros::{Use, use_};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::ModuleWireBytes;
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::common::wasm::fuzzer_common::{
    DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS, compile_time_imports_for_fuzzing, enable_experimental_wasm_features,
    execute_against_reference, generate_test_case,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::{Place as _, Ptr, Text as _};

#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 {
    let support = FuzzerSupport::get();
    let isolate = support.get_isolate();
    // We reduce the maximum memory size and table size of WebAssembly instances
    // to avoid OOMs in the fuzzer.
    V8_FLAGS.wasm_max_mem_pages.set(32);
    V8_FLAGS.wasm_max_table_size.set(100);
    // Disable lazy compilation to find compiler bugs easier.
    V8_FLAGS.wasm_lazy_compilation.set(false);
    // Choose one of Liftoff or TurboFan, depending on the size of the input (we
    // can't use a dedicated byte from the input, because we want to be able to
    // pass Wasm modules unmodified to this fuzzer).
    V8_FLAGS.liftoff.set((size & 1) != 0);
    // Disable wasm deoptimizations. Deoptimizations only make sense with both
    // Liftoff and Turbofan enabled while this fuzzer only tests for either one of
    // them,
    V8_FLAGS.wasm_deopt.set(false);
    let i_isolate = isolate.cast::<Isolate>();
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    // Clear any exceptions from a prior run.
    if i_isolate.has_exception() {
        i_isolate.clear_exception();
    }
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(support.get_context()));
    // We explicitly enable staged/experimental WebAssembly features here to
    // increase fuzzer coverage. For libfuzzer fuzzers it is not possible that the
    // fuzzer enables the flag by itself.
    enable_experimental_wasm_features(isolate);
    rt::object!(try_catch = TryCatch::construct(isolate));
    let wire_bytes = ModuleWireBytes::with_start(data, data.add(size));
    let _scope = rt::scoped(handles::HandleScope::new(i_isolate));
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"wasm fuzzer".p()));
    let mut module_object = <DirectHandle<WasmModuleObject>>::new();
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let compiles: bool = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8>);
        rt::temp!(t_2, UniqueArray<u8>);
        get_wasm_engine()
            .sync_compile(
                i_isolate,
                enabled_features,
                {
                    compile_time_imports_for_fuzzing(t.p());
                    t.live()
                },
                thrower.p(),
                {
                    unique_copy_of(t_3.p(), wire_bytes.module_bytes());
                    t_2.p().construct_2(t_3.live());
                    t_2.live()
                },
                string_view::new(),
                MaybeDirectHandle::new(),
            )
            .to_handle(module_object.p())
    };
    if V8_FLAGS.wasm_fuzzer_gen_test.to_value() {
        generate_test_case(i_isolate, wire_bytes, compiles);
    }
    if compiles {
        use_!(Use::new(Ptr::to(&mut execute_against_reference(
            i_isolate,
            module_object,
            DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS
        ))));
    }
    // Pump the message loop and run micro tasks, e.g. GC finalization tasks.
    support.pump_message_loop(MessageLoopBehavior::DoNotWait);
    isolate.perform_microtask_checkpoint();
    // Differently to fuzzers generating "always valid" wasm modules, also mark
    // invalid modules as interesting to have coverage-guidance for invalid cases.
    0
}

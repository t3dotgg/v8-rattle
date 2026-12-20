// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/module.cc

use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::Use;
use crate::src::base::unique_array::{UniqueArray, base_UniqueCopyOf_T_189_36b79};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::map::Map;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::ModuleWireBytes;
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::common::wasm::fuzzer_common::{
    CompileTimeImportsForFuzzing, EnableExperimentalWasmFeatures, ExecuteAgainstReference, GenerateTestCase,
    kDefaultMaxFuzzerExecutedInstructions,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    let support = FuzzerSupport::Get();
    let isolate = FuzzerSupport::GetIsolate(support);
    // We reduce the maximum memory size and table size of WebAssembly instances
    // to avoid OOMs in the fuzzer.
    FlagValue::<u32>::Set_u32(&raw mut (*v8_flags.p()).wasm_max_mem_pages, 32);
    FlagValue::<u32>::Set_u32(&raw mut (*v8_flags.p()).wasm_max_table_size, 100);
    // Disable lazy compilation to find compiler bugs easier.
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_lazy_compilation, false);
    // Choose one of Liftoff or TurboFan, depending on the size of the input (we
    // can't use a dedicated byte from the input, because we want to be able to
    // pass Wasm modules unmodified to this fuzzer).
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).liftoff, (size & 1) != 0);
    // Disable wasm deoptimizations. Deoptimizations only make sense with both
    // Liftoff and Turbofan enabled while this fuzzer only tests for either one of
    // them,
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_deopt, false);
    let i_isolate = isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    // Clear any exceptions from a prior run.
    if Isolate::has_exception(i_isolate) {
        Isolate::clear_exception(i_isolate);
    }
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, FuzzerSupport::GetContext(support));
    let _context_scope = rt::guard(context_scope);
    // We explicitly enable staged/experimental WebAssembly features here to
    // increase fuzzer coverage. For libfuzzer fuzzers it is not possible that the
    // fuzzer enables the flag by itself.
    EnableExperimentalWasmFeatures(isolate);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    let wire_bytes = ModuleWireBytes::new_u8_ptr(data, data.add(size));
    let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(i_isolate));
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, i_isolate, c"wasm fuzzer".as_ptr());
    let _thrower = rt::guard(thrower);
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    let enabled_features = WasmEnabledFeatures::FromIsolate(i_isolate);
    let compiles: bool = {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8, *mut u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        WasmEngine::SyncCompile(
            GetWasmEngine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImportsForFuzzing(t_1.p());
                t_1.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                    base_UniqueCopyOf_T_189_36b79::<u8>(t_3.p(), wire_bytes.module_bytes());
                    t_3.live()
                });
                t_2.live()
            },
            basic_string_view::<i8, char_traits_i8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .internal_ToHandle_T_const_282_87837(&raw mut module_object)
    };
    if (*v8_flags.p()).wasm_fuzzer_gen_test.to_bool() {
        GenerateTestCase(i_isolate, wire_bytes, compiles);
    }
    if compiles {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<i32>(&mut ExecuteAgainstReference(
            i_isolate,
            module_object,
            kDefaultMaxFuzzerExecutedInstructions,
        ))];
    }
    // Pump the message loop and run micro tasks, e.g. GC finalization tasks.
    FuzzerSupport::PumpMessageLoop(support, message_loop_behavior::kDoNotWait);
    crate::include::v8_isolate::Isolate::PerformMicrotaskCheckpoint(isolate);
    // Differently to fuzzers generating "always valid" wasm modules, also mark
    // invalid modules as interesting to have coverage-guidance for invalid cases.
    0
}

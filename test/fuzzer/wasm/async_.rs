// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/async.cc

use crate::include::v8_isolate;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::HandleScope;
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{make_shared_0_2, shared_ptr};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_with_size};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, New};
use crate::src::objects::union::JSAny;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::test_::common::wasm::fuzzer_common::{
    DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS, compile_time_imports_for_fuzzing, enable_experimental_wasm_features,
    execute_against_reference,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFuzzerResolver {
    pub base: CompilationResultResolver,
    pub isolate: *mut Isolate,
    pub done: *mut bool,
    pub fuzzing_return_value: i32,
}

impl AsyncFuzzerResolver {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const AsyncFuzzerResolverVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }
}

rt::forward!(AsyncFuzzerResolver as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl AsyncFuzzerResolver {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, done: *mut bool) -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), isolate, done, fuzzing_return_value: -1 };
        this.base.vptr = rt::table!(ASYNC_FUZZER_RESOLVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        *(*this).done = true;
        (*this).fuzzing_return_value =
            execute_against_reference((*this).isolate, module, DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS);
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        *(*this).done = true;
        // Keep {fuzzing_return_value} at -1; while failed compilation is also
        // somewhat interesting, we get this often enough via mutation, so no need
        // to add this to the corpus.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFuzzerResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut AsyncFuzzerResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut AsyncFuzzerResolver, usize),
    pub destroy: unsafe fn(*mut AsyncFuzzerResolver),
    pub delete: unsafe fn(*mut AsyncFuzzerResolver),
}

pub static ASYNC_FUZZER_RESOLVER_VTABLE: rt::Const<(rt::VTable<AsyncFuzzerResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncFuzzerResolverVtable {
            on_compilation_succeeded: |p0, p1| unsafe {
                AsyncFuzzerResolver::on_compilation_succeeded(p0, rt::same_bytes(p1))
            },
            on_compilation_failed: |p0, p1| unsafe {
                AsyncFuzzerResolver::on_compilation_failed(p0, rt::same_bytes(p1))
            },
            destroy: AsyncFuzzerResolver::destroy,
            delete: |p0| unsafe {
                AsyncFuzzerResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

rt::forward!(AsyncFuzzerResolver as New<*mut Isolate, *mut bool>: new(isolate: *mut Isolate, done: *mut bool) -> Self = Self::new);

#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    let support = FuzzerSupport::get();
    let isolate = FuzzerSupport::get_isolate(support);
    // Set some more flags.
    FlagValue::<u32>::set(&raw mut (*V8_FLAGS.p()).wasm_max_mem_pages, 32);
    FlagValue::<u32>::set(&raw mut (*V8_FLAGS.p()).wasm_max_table_size, 100);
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
    let mut done = false;
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let api_method_name: *const i8 = c"WasmAsyncFuzzer.compile".as_ptr();
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    {
        rt::temp!(t, UniqueArray<u8>);
        unique_copy_of_with_size::<u8>(t.p(), data, size);
        UniqueArray::<u8, *const u8>::construct_2(bytes, t.live());
    }
    let _bytes = rt::guard(bytes);
    rt::scoped!(
        shared_ptr<AsyncFuzzerResolver>,
        resolver = make_shared_0_2::<*mut Isolate, *mut bool, AsyncFuzzerResolver, *mut *mut Isolate, *mut bool>(
            i_isolate,
            &raw mut done
        )
    );
    {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        WasmEngine::async_compile(
            get_wasm_engine(),
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            <shared_ptr<CompilationResultResolver>>::from_shared_ptr_copy::<AsyncFuzzerResolver>(resolver),
            {
                UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                t_2.live()
            },
            api_method_name,
        );
    }
    // Wait for the promise to resolve.
    while !done {
        FuzzerSupport::pump_message_loop(support, MessageLoopBehavior::WaitForWork);
        v8_isolate::Isolate::perform_microtask_checkpoint(isolate);
    }
    // Differently to fuzzers generating "always valid" wasm modules, also mark
    // invalid modules as interesting to have coverage-guidance for invalid cases.
    0
}

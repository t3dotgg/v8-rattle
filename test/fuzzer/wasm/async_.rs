// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/async.cc

use std::ptr;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::memory::{make_shared_with_2_args, shared_ptr};
use crate::src::base::small_vector::NewWithObject;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_with_size};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::union::JSAny;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::test_::common::wasm::fuzzer_common::{
    DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS, compile_time_imports_for_fuzzing, enable_experimental_wasm_features,
    execute_against_reference,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFuzzerResolver {
    pub base: CompilationResultResolver,
    pub isolate: Ptr<Isolate>,
    pub done: Ptr<bool>,
    pub fuzzing_return_value: i32,
}

rt::derives!(AsyncFuzzerResolver, base: CompilationResultResolver);

impl AsyncFuzzerResolver {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<AsyncFuzzerResolverVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CompilationResultResolver::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, done: Ptr<bool>) -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), isolate, done, fuzzing_return_value: -1 };
        this.vptr = Ptr::new(rt::table!(ASYNC_FUZZER_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, module: DirectHandle<WasmModuleObject>) {
        *self.done.m() = true;
        self.m().fuzzing_return_value =
            execute_against_reference(self.isolate, module, DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS);
    }

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        *self.done.m() = true;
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
        type_info: ptr::null(),
        slots: AsyncFuzzerResolverVtable {
            on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
            on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(AsyncFuzzerResolver as NewWithObject<Ptr<Isolate>, Ptr<bool>>: new(isolate: Ptr<Isolate>, done: Ptr<bool>) -> Self = Self::new);

#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 {
    let support = FuzzerSupport::get();
    let isolate = support.get_isolate();
    // Set some more flags.
    V8_FLAGS.wasm_max_mem_pages.set(32);
    V8_FLAGS.wasm_max_table_size.set(100);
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
    let mut done = false;
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let api_method_name = c"WasmAsyncFuzzer.compile".p();
    rt::local!(bytes, UniqueArray<u8>);
    {
        rt::object!(UniqueArray<u8>, t = unique_copy_of_with_size::<u8>(data, size));
        bytes.construct_2(t);
    }
    let _bytes = rt::guard(bytes);
    rt::scoped!(
        shared_ptr<AsyncFuzzerResolver>,
        resolver = make_shared_with_2_args::<AsyncFuzzerResolver, _, _, _, _>(i_isolate, done.p())
    );
    {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        get_wasm_engine().async_compile(
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            shared_ptr::from_shared_ptr_copy(resolver),
            {
                t_2.p().construct(bytes);
                t_2.live()
            },
            api_method_name,
        );
    }
    // Wait for the promise to resolve.
    while !done {
        support.pump_message_loop(MessageLoopBehavior::WaitForWork);
        isolate.perform_microtask_checkpoint();
    }
    // Differently to fuzzers generating "always valid" wasm modules, also mark
    // invalid modules as interesting to have coverage-guidance for invalid cases.
    0
}

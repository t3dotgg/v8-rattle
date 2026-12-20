// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/async.cc

use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::src::base::unique_array::{UniqueArray, UniqueCopyOf_usize};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::union::JSAny;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::test_::common::wasm::fuzzer_common::{
    CompileTimeImportsForFuzzing, EnableExperimentalWasmFeatures, ExecuteAgainstReference,
    kDefaultMaxFuzzerExecutedInstructions,
};
use crate::test_::fuzzer::copies::lib::__memory::shared_ptr::make_shared_0845;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFuzzerResolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut AsyncFuzzerResolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut AsyncFuzzerResolver, usize),
    pub destroy: unsafe fn(*mut AsyncFuzzerResolver),
    pub delete: unsafe fn(*mut AsyncFuzzerResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFuzzerResolver {
    pub base: CompilationResultResolver,
    pub isolate_: *mut Isolate,
    pub done_: *mut bool,
    pub fuzzing_return_value_: i32,
}

pub static AsyncFuzzerResolver_VTABLE: rt::Const<(rt::VTable<AsyncFuzzerResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncFuzzerResolver_vtable {
            OnCompilationSucceeded: |p0, p1| unsafe {
                AsyncFuzzerResolver::OnCompilationSucceeded(p0, rt::same_bytes(p1))
            },
            OnCompilationFailed: |p0, p1| unsafe { AsyncFuzzerResolver::OnCompilationFailed(p0, rt::same_bytes(p1)) },
            destroy: AsyncFuzzerResolver::dtor,
            delete: |p0| unsafe {
                AsyncFuzzerResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl AsyncFuzzerResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompilationResultResolver::dtor(this as *mut CompilationResultResolver); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, done: *mut bool) -> Self {
        let mut this =
            Self { base: CompilationResultResolver::new(), isolate_: isolate, done_: done, fuzzing_return_value_: -1 };
        this.base.vptr = &raw const AsyncFuzzerResolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        *(*this).done_ = true;
        (*this).fuzzing_return_value_ =
            ExecuteAgainstReference((*this).isolate_, module, kDefaultMaxFuzzerExecutedInstructions);
    }

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        *(*this).done_ = true;
        // Keep {fuzzing_return_value_} at -1; while failed compilation is also
        // somewhat interesting, we get this often enough via mutation, so no need
        // to add this to the corpus.
    }
}

#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    let support = FuzzerSupport::Get();
    let isolate = FuzzerSupport::GetIsolate(support);
    // Set some more flags.
    FlagValue::<u32>::Set_u32(&raw mut (*v8_flags.p()).wasm_max_mem_pages, 32);
    FlagValue::<u32>::Set_u32(&raw mut (*v8_flags.p()).wasm_max_table_size, 100);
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
    let mut done = false;
    let enabled_features = WasmEnabledFeatures::FromIsolate(i_isolate);
    let kAPIMethodName: *const i8 = c"WasmAsyncFuzzer.compile".as_ptr();
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    {
        rt::temp!(t_1, UniqueArray<u8, *mut u8>);
        UniqueCopyOf_usize::<u8>(t_1.p(), data, size);
        UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(bytes, t_1.live());
    }
    let _bytes = rt::guard(bytes);
    let mut resolver = make_shared_0845(i_isolate, &raw mut done);
    let _resolver = rt::guard(&raw mut resolver);
    {
        rt::temp!(t_2, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        WasmEngine::AsyncCompile(
            GetWasmEngine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImportsForFuzzing(t_2.p());
                t_2.live()
            },
            shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_407_d4e4d::<
                AsyncFuzzerResolver,
            >(resolver),
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_3.p(), bytes);
                t_3.live()
            },
            kAPIMethodName,
        );
    }
    // Wait for the promise to resolve.
    while !done {
        FuzzerSupport::PumpMessageLoop(support, message_loop_behavior::kWaitForWork);
        crate::include::v8_isolate::Isolate::PerformMicrotaskCheckpoint(isolate);
    }
    // Differently to fuzzers generating "always valid" wasm modules, also mark
    // invalid modules as interesting to have coverage-guidance for invalid cases.
    0
}

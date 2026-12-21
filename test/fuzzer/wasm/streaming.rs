// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/streaming.cc

use std::ptr;
use crate::include::v8_local_handle;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_context::ContextScope;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::{GarbageCollectionType, IsolateScope};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{allocator, make_shared_with_arg, shared_ptr, weak_ptr};
use crate::lib::string::{eq, string};
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check_eq, v8_fatal};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::Vector;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::Object;
use crate::src::objects::union::JSAny;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::common::wasm::fuzzer_common::enable_experimental_wasm_features;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::{Place as _, Ptr, Text as _};

/// Some properties of the compilation result to check. Extend if needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationResult {
    pub failed: bool,
    pub error_message: string,
    /// If successful:
    pub imported_functions: u32,
    pub declared_functions: u32,
}

impl CompilationResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { failed: false, error_message: string::new(), imported_functions: 0, declared_functions: 0 }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            failed: other.failed,
            error_message: string::new_move(other.error_message.p()),
            imported_functions: other.imported_functions,
            declared_functions: other.declared_functions,
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().failed = other.failed;
        self.error_message.assign_move(other.error_message.p());
        self.m().imported_functions = other.imported_functions;
        self.m().declared_functions = other.declared_functions;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.error_message.destroy(); }

    #[inline]
    pub unsafe fn for_failure(ret: Ptr<Self>, error_message: Ptr<string>) {
        // DCHECK(!error_message.empty());
        *ret.m() = Self {
            failed: true,
            error_message: string::new_move(error_message),
            imported_functions: 0,
            declared_functions: 0,
        };
    }

    #[inline]
    pub unsafe fn for_success(ret: Ptr<Self>, module: Ptr<WasmModule>) {
        *ret.m() = Self {
            failed: false,
            error_message: string::new(),
            imported_functions: module.num_imported_functions,
            declared_functions: module.num_declared_functions,
        };
    }
}

impl rt::Destroy for CompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationResult) { CompilationResult::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolver {
    pub base: CompilationResultResolver,
    pub isolate: Ptr<Isolate>,
    pub done: bool,
    pub failed: bool,
    pub error_message: string,
    pub native_module: CppGCManagedPtr<NativeModule>,
}

rt::derives!(TestResolver, base: CompilationResultResolver);

impl TestResolver {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<TestResolverVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_RESOLVER_VTABLE));
        self.native_module.destroy();
        self.error_message.destroy();
        CompilationResultResolver::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self {
            base: CompilationResultResolver::new(),
            isolate,
            done: false,
            failed: false,
            error_message: string::new(),
            native_module: CppGCManagedPtr::new(),
        };
        this.vptr = Ptr::new(rt::table!(TEST_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, module: DirectHandle<WasmModuleObject>) {
        self.m().done = true;
        self.native_module.assign_move(Ptr::to(&mut rt::scoped(module.native_module()).0));
    }

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        self.m().done = true;
        self.m().failed = true;
        let str_ = Object::to_string_js_any_direct_handle(self.isolate, error_reason).to_handle_checked();
        self.error_message.assign_str(rt::scoped(str_.to_c_string(Ptr::null())).0.get());
    }

    #[inline]
    pub unsafe fn done(&self) -> bool { self.done }

    #[inline]
    pub unsafe fn failed(&self) -> bool { self.failed }

    #[inline]
    pub unsafe fn native_module(&self) -> Ptr<NativeModule> { self.native_module.raw() }

    #[inline]
    pub unsafe fn shared_native_module(&self) -> shared_ptr<NativeModule> { self.native_module.as_shared_ptr() }

    #[inline]
    pub unsafe fn error_message(&self) -> Ptr<string> { self.error_message.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut TestResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut TestResolver, usize),
    pub destroy: unsafe fn(*mut TestResolver),
    pub delete: unsafe fn(*mut TestResolver),
}

pub static TEST_RESOLVER_VTABLE: rt::Const<(rt::VTable<TestResolverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(TestResolver as NewWithZone<Ptr<Isolate>, false, (), (), (), false>: new(isolate: Ptr<Isolate>) -> Self = Self::new);

pub unsafe fn compile_streaming(
    ret: Ptr<CompilationResult>,
    support: Ptr<FuzzerSupport>,
    enabled_features: WasmEnabledFeatures,
    data: Vector<u8>,
    config: u8,
) {
    let isolate = support.get_isolate();
    let i_isolate = isolate.cast::<Isolate>();
    rt::scoped!(CompilationResult, result = CompilationResult::new());
    rt::scoped!(weak_ptr<NativeModule>, weak_native_module = weak_ptr::<NativeModule>::new());
    {
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        rt::scoped!(shared_ptr<TestResolver>, resolver = make_shared_with_arg::<TestResolver, _, _>(i_isolate));
        rt::scoped!(
            shared_ptr<StreamingDecoder>,
            stream = get_wasm_engine().start_streaming_compilation(
                enabled_features,
                Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
                c"wasm-streaming-fuzzer".p(),
                shared_ptr::from_shared_ptr_copy(resolver)
            )
        );
        stream.initialize_isolate_specific_info(i_isolate);
        if data.size() > 0 {
            let split: usize = rt::rem(config as usize, data.size());
            stream.on_bytes_received(data.sub_vector(0, split));
            stream.on_bytes_received(data.sub_vector_from(split));
        }
        stream.finish(
            Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0),
            false,
        );
        // Wait for the promise to resolve or reject.
        while !resolver.done() {
            support.pump_message_loop(MessageLoopBehavior::WaitForWork);
            isolate.perform_microtask_checkpoint();
        }
        if resolver.failed() {
            CompilationResult::for_failure(ret, Ptr::to(&mut rt::scoped(string::new_copy(resolver.error_message())).0));
            return;
        }
        {
            rt::object!(t = CompilationResult::for_success(resolver.native_module().module()));
            result.assign_move(t);
        }
        weak_native_module.assign(rt::scoped(resolver.shared_native_module()).0);
    }
    // Collect garbage until the native module is collected. This ensures that we
    // recompile the module for sync compilation instead of taking it from the
    // cache.
    // If this turns out to be too slow, we could try to explicitly clear the
    // cache, but we have to be careful not to break other internal assumptions
    // then (because we have several identical modules / scripts).
    while rt::scoped(weak_native_module.lock()).0.to_bool() {
        // We need to invoke GC without stack, otherwise the native module may
        // survive.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
        );
        isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
    }
    *ret.m() = CompilationResult::new_move(result.p());
}

pub unsafe fn compile_sync(
    ret: Ptr<CompilationResult>,
    isolate: Ptr<Isolate>,
    enabled_features: WasmEnabledFeatures,
    data: Vector<u8>,
) {
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"wasm-streaming-fuzzer".p()));
    let mut module_object = <DirectHandle<WasmModuleObject>>::new();
    let _result = rt::scoped(CompilationResult::new());
    if {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8>);
        !get_wasm_engine()
            .sync_compile(
                isolate,
                enabled_features,
                {
                    *t.p().m() = CompileTimeImports::new();
                    t.live()
                },
                thrower.p(),
                {
                    unique_copy_of(t_2.p(), data);
                    t_3.p().construct_2(t_2.live());
                    t_3.live()
                },
                string_view::new(),
                MaybeDirectHandle::new(),
            )
            .to_handle(module_object.p())
    } {
        let error = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(thrower.reify());
        let error_msg = Object::to_string_object_direct_handle(isolate, error).to_handle_checked();
        CompilationResult::for_failure(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    rt::scoped(error_msg.to_c_string(Ptr::null())).0.get(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        return;
    }
    CompilationResult::for_success(ret, Ptr::to(&mut rt::scoped(module_object.native_module()).0).arrow_mut().module());
}

#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 {
    if size < 1 {
        return 0;
    }
    let support = FuzzerSupport::get();
    let isolate = support.get_isolate();
    let i_isolate = isolate.cast::<Isolate>();
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(support.get_context()));
    // We explicitly enable staged/experimental WebAssembly features here to
    // increase fuzzer coverage. For libfuzzer fuzzers it is not possible that the
    // fuzzer enables the flag by itself.
    enable_experimental_wasm_features(isolate);
    // Limit the maximum module size to avoid OOM.
    V8_FLAGS.wasm_max_module_size.set((256 * KB) as usize);
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let data_vec = Vector::with_data(data, size - 1);
    let config = *data.add(size - 1);
    rt::object!(CompilationResult, streaming_result = compile_streaming(support, enabled_features, data_vec, config));
    rt::object!(CompilationResult, sync_result = compile_sync(i_isolate, enabled_features, data_vec));
    if streaming_result.failed != sync_result.failed {
        let error_msg: Ptr<i8> = if streaming_result.failed {
            streaming_result.error_message.c_str()
        } else {
            sync_result.error_message.c_str()
        };
        v8_fatal(
            c"Streaming compilation did%s fail, sync compilation did%s. Error message: %s\n".p(),
            rt::va!(
                if streaming_result.failed { Ptr::new(rt::EMPTY.as_ptr()) } else { c" not".p() },
                if sync_result.failed { Ptr::new(rt::EMPTY.as_ptr()) } else { c" not".p() },
                error_msg
            ),
        );
    }
    if !eq(streaming_result.error_message.p(), sync_result.error_message.p()) {
        v8_fatal(
            c"Error messages differ:\nstreaming: %s\n     sync: %s".p(),
            rt::va!(streaming_result.error_message.c_str(), sync_result.error_message.c_str()),
        );
    }
    check_eq!(
        streaming_result.imported_functions,
        sync_result.imported_functions,
        c"streaming_result.imported_functions == sync_result.imported_functions"
    );
    check_eq!(
        streaming_result.declared_functions,
        sync_result.declared_functions,
        c"streaming_result.declared_functions == sync_result.declared_functions"
    );
    // We should not leave exceptions behind.
    rt::dcheck!(!i_isolate.has_exception());
    0
}

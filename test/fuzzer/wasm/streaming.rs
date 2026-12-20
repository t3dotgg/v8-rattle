// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/streaming.cc

use crate::include::{v8_isolate, v8_local_handle};
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_context::ContextScope;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::{GarbageCollectionType, IsolateScope};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{allocator, make_shared, shared_ptr, weak_ptr};
use crate::lib::string::{eq, string};
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check_eq_2, v8_fatal};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::ConstVector;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::union::JSAny;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::common::wasm::fuzzer_common::enable_experimental_wasm_features;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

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
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            failed: (*other).failed,
            error_message: string::new_move(&raw mut (*other).error_message),
            imported_functions: (*other).imported_functions,
            declared_functions: (*other).declared_functions,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).failed = (*other).failed;
        string::assign_move(&raw mut (*this).error_message, &raw mut (*other).error_message);
        (*this).imported_functions = (*other).imported_functions;
        (*this).declared_functions = (*other).declared_functions;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).error_message); }

    #[inline]
    pub unsafe fn for_failure(ret: *mut Self, error_message: *mut string) {
        *ret = Self {
            failed: true,
            error_message: string::new_move(error_message),
            imported_functions: 0,
            declared_functions: 0,
        };
    }

    #[inline]
    pub unsafe fn for_success(ret: *mut Self, module: *const WasmModule) {
        *ret = Self {
            failed: false,
            error_message: string::new(),
            imported_functions: (*module).num_imported_functions,
            declared_functions: (*module).num_declared_functions,
        };
    }
}

impl rt::Destroy for CompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationResult) { CompilationResult::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolver {
    pub base: CompilationResultResolver,
    pub isolate: *mut Isolate,
    pub done: bool,
    pub failed: bool,
    pub error_message: string,
    pub native_module: CppGCManagedPtr<NativeModule>,
}

impl TestResolver {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const TestResolverVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TEST_RESOLVER_VTABLE);
        CppGCManagedPtr::<NativeModule>::destroy(&raw mut (*this).native_module);
        string::destroy(&raw mut (*this).error_message);
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }
}

rt::forward!(TestResolver as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl TestResolver {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: CompilationResultResolver::new(),
            isolate,
            done: false,
            failed: false,
            error_message: string::new(),
            native_module: CppGCManagedPtr::<NativeModule>::new(),
        };
        this.base.vptr = rt::table!(TEST_RESOLVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        (*this).done = true;
        CppGCManagedPtr::<NativeModule>::assign_move(
            &raw mut (*this).native_module,
            &mut rt::scoped(WasmModuleObject::native_module(module.arrow().arrow().arrow())).0,
        );
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        (*this).done = true;
        (*this).failed = true;
        let str_ = Object::to_string_js_any_direct_handle((*this).isolate, error_reason).to_handle_checked();
        string::assign_str(
            &raw mut (*this).error_message,
            rt::scoped(String::to_c_string(str_.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get(),
        );
    }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).done }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { (*this).failed }

    #[inline]
    pub unsafe fn native_module(this: *mut Self) -> *mut NativeModule {
        CppGCManagedPtr::<NativeModule>::raw(&raw mut (*this).native_module)
    }

    #[inline]
    pub unsafe fn shared_native_module(this: *mut Self) -> shared_ptr<NativeModule> {
        CppGCManagedPtr::<NativeModule>::as_shared_ptr(&raw mut (*this).native_module)
    }

    #[inline]
    pub unsafe fn error_message(this: *const Self) -> *const string { &raw const (*this).error_message }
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
    type_info: std::ptr::null(),
    slots: TestResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { TestResolver::on_compilation_succeeded(p0, rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { TestResolver::on_compilation_failed(p0, rt::same_bytes(p1)) },
        destroy: TestResolver::destroy,
        delete: |p0| unsafe {
            TestResolver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(TestResolver as NewWithZone<*mut Isolate, (), false, (), (), false>: new(isolate: *mut Isolate) -> Self = Self::new);

pub unsafe fn compile_streaming(
    ret: *mut CompilationResult,
    support: *mut FuzzerSupport,
    enabled_features: WasmEnabledFeatures,
    data: ConstVector<u8>,
    config: u8,
) {
    let isolate = FuzzerSupport::get_isolate(support);
    let i_isolate = isolate as *mut Isolate;
    rt::scoped!(CompilationResult, result = CompilationResult::new());
    rt::scoped!(weak_ptr<NativeModule>, weak_native_module = weak_ptr::<NativeModule>::new());
    {
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        rt::scoped!(
            shared_ptr<TestResolver>,
            resolver = make_shared::<*mut Isolate, TestResolver, *mut *mut Isolate>(i_isolate)
        );
        rt::scoped!(
            shared_ptr<StreamingDecoder>,
            stream = WasmEngine::start_streaming_compilation(
                get_wasm_engine(),
                enabled_features,
                &mut rt::scoped(CompileTimeImports::new()).0,
                c"wasm-streaming-fuzzer".as_ptr(),
                <shared_ptr<CompilationResultResolver>>::from_shared_ptr_copy::<TestResolver>(resolver)
            )
        );
        StreamingDecoder::initialize_isolate_specific_info(stream.arrow(), i_isolate);
        if data.size() > 0 {
            let split: usize = rt::rem(config as usize, data.size());
            StreamingDecoder::on_bytes_received(stream.arrow(), data.sub_vector(0, split));
            StreamingDecoder::on_bytes_received(stream.arrow(), data.sub_vector_from(split));
        }
        StreamingDecoder::finish(
            stream.arrow(),
            &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
            false,
        );
        // Wait for the promise to resolve or reject.
        while !TestResolver::done(resolver.arrow()) {
            FuzzerSupport::pump_message_loop(support, MessageLoopBehavior::WaitForWork);
            v8_isolate::Isolate::perform_microtask_checkpoint(isolate);
        }
        if TestResolver::failed(resolver.arrow()) {
            CompilationResult::for_failure(
                ret,
                &mut rt::scoped(string::new_copy(TestResolver::error_message(resolver.arrow()))).0,
            );
            return;
        }
        {
            rt::temp!(t, CompilationResult);
            CompilationResult::for_success(t.p(), NativeModule::module(TestResolver::native_module(resolver.arrow())));
            CompilationResult::assign_move(&raw mut result, t.live());
        }
        weak_ptr::<NativeModule>::assign(
            &raw mut weak_native_module,
            rt::scoped(TestResolver::shared_native_module(resolver.arrow())).0,
        );
    }
    // Collect garbage until the native module is collected. This ensures that we
    // recompile the module for sync compilation instead of taking it from the
    // cache.
    // If this turns out to be too slow, we could try to explicitly clear the
    // cache, but we have to be careful not to break other internal assumptions
    // then (because we have several identical modules / scripts).
    while rt::scoped(weak_ptr::<NativeModule>::lock(&raw const weak_native_module)).0.to_bool() {
        // We need to invoke GC without stack, otherwise the native module may
        // survive.
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap_mut(i_isolate))
        );
        v8_isolate::Isolate::request_garbage_collection_for_testing(
            isolate,
            GarbageCollectionType::FullGarbageCollection,
        );
    }
    *ret = CompilationResult::new_move(&raw mut result);
}

pub unsafe fn compile_sync(
    ret: *mut CompilationResult,
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    data: ConstVector<u8>,
) {
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"wasm-streaming-fuzzer".as_ptr()));
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    let _result = rt::scoped(CompilationResult::new());
    if {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        !WasmEngine::sync_compile(
            get_wasm_engine(),
            isolate,
            enabled_features,
            {
                *t.p() = CompileTimeImports::new();
                t.live()
            },
            &raw mut thrower,
            {
                UniqueArray::<u8, *const u8>::construct_2(t_3.p(), {
                    unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t_2.p(), data);
                    t_2.live()
                });
                t_3.live()
            },
            string_view::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle(&raw mut module_object)
    } {
        let error = DirectHandle::<Object>::from_direct_handle_js_object(ErrorThrower::reify(&raw mut thrower));
        let error_msg = Object::to_string_object_direct_handle(isolate, error).to_handle_checked();
        CompilationResult::for_failure(
            ret,
            &mut rt::scoped(string::with_s(
                rt::scoped(String::to_c_string(error_msg.arrow().arrow().arrow(), std::ptr::null_mut::<usize>()))
                    .0
                    .get(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
        return;
    }
    CompilationResult::for_success(
        ret,
        NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(
            &mut rt::scoped(WasmModuleObject::native_module(module_object.arrow().arrow().arrow())).0,
        )),
    );
}

#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    if size < 1 {
        return 0;
    }
    let support = FuzzerSupport::get();
    let isolate = FuzzerSupport::get_isolate(support);
    let i_isolate = isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(FuzzerSupport::get_context(support)));
    // We explicitly enable staged/experimental WebAssembly features here to
    // increase fuzzer coverage. For libfuzzer fuzzers it is not possible that the
    // fuzzer enables the flag by itself.
    enable_experimental_wasm_features(isolate);
    // Limit the maximum module size to avoid OOM.
    FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).wasm_max_module_size, (256 * KB) as usize);
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let data_vec = ConstVector::<u8>::with_data(data, size - 1);
    let config = *data.add(size - 1);
    rt::object!(CompilationResult, streaming_result = compile_streaming(support, enabled_features, data_vec, config));
    rt::object!(CompilationResult, sync_result = compile_sync(i_isolate, enabled_features, data_vec));
    if (*streaming_result).failed != (*sync_result).failed {
        let error_msg: *const i8 = if (*streaming_result).failed {
            string::c_str(&raw const (*streaming_result).error_message)
        } else {
            string::c_str(&raw const (*sync_result).error_message)
        };
        v8_fatal(
            c"Streaming compilation did%s fail, sync compilation did%s. Error message: %s\n".as_ptr(),
            rt::va!(
                if (*streaming_result).failed { rt::EMPTY.as_ptr() } else { c" not".as_ptr() },
                if (*sync_result).failed { rt::EMPTY.as_ptr() } else { c" not".as_ptr() },
                error_msg
            ),
        );
    }
    if !eq(&raw const (*streaming_result).error_message, &raw const (*sync_result).error_message) {
        v8_fatal(
            c"Error messages differ:\nstreaming: %s\n     sync: %s".as_ptr(),
            rt::va!(
                string::c_str(&raw const (*streaming_result).error_message),
                string::c_str(&raw const (*sync_result).error_message)
            ),
        );
    }
    check_eq_2!(
        (*streaming_result).imported_functions,
        (*sync_result).imported_functions,
        c"streaming_result.imported_functions == sync_result.imported_functions"
    );
    check_eq_2!(
        (*streaming_result).declared_functions,
        (*sync_result).declared_functions,
        c"streaming_result.declared_functions == sync_result.declared_functions"
    );
    // We should not leave exceptions behind.
    0
}

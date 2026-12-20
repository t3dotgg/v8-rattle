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
use crate::include::v8_locker::Construct;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{UniquePtrI8Array, allocator, make_shared, shared_ptr, weak_ptr};
use crate::lib::string::{CharTraitsI8, basic_string, eq};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{check_eq_2, fatal, v8_fatal};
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
use crate::src::objects::union::UnionHeapNumberBigInt;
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
    pub error_message: basic_string<i8>,
    /// If successful:
    pub imported_functions: u32,
    pub declared_functions: u32,
}

impl CompilationResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).failed = false;
        <basic_string<i8>>::construct(&raw mut (*this).error_message);
        (*this).imported_functions = 0;
        (*this).declared_functions = 0;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).failed = (*p1).failed;
        <basic_string<i8>>::construct_move(&raw mut (*this).error_message, &raw mut (*p1).error_message);
        (*this).imported_functions = (*p1).imported_functions;
        (*this).declared_functions = (*p1).declared_functions;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).failed = (*p1).failed;
        <basic_string<i8>>::assign_move(&raw mut (*this).error_message, &raw mut (*p1).error_message);
        (*this).imported_functions = (*p1).imported_functions;
        (*this).declared_functions = (*p1).declared_functions;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).error_message); }

    #[inline]
    pub unsafe fn for_failure(ret: *mut Self, error_message: *mut basic_string<i8>) {
        (*ret).failed = true;
        <basic_string<i8>>::construct_move(&raw mut (*ret).error_message, error_message);
        (*ret).imported_functions = 0;
        (*ret).declared_functions = 0;
    }

    #[inline]
    pub unsafe fn for_success(ret: *mut Self, module: *const WasmModule) {
        (*ret).failed = false;
        <basic_string<i8>>::construct(&raw mut (*ret).error_message);
        (*ret).imported_functions = (*module).num_imported_functions;
        (*ret).declared_functions = (*module).num_declared_functions;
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
    pub error_message: basic_string<i8>,
    pub native_module: CppGCManagedPtr<NativeModule>,
}

impl TestResolver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEST_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        CppGCManagedPtr::<NativeModule>::destroy(&raw mut (*this).native_module);
        <basic_string<i8>>::destroy(&raw mut (*this).error_message);
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut CompilationResultResolver) = CompilationResultResolver::new();
        (*this).base.vptr = &raw const TEST_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).done = false;
        (*this).failed = false;
        <basic_string<i8>>::construct(&raw mut (*this).error_message);
        (*this).native_module = CppGCManagedPtr::<NativeModule>::new();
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
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<UnionHeapNumberBigInt>) {
        (*this).done = true;
        (*this).failed = true;
        let str_ = Object::to_string_js_any_direct_handle((*this).isolate, error_reason).to_handle_checked();
        <basic_string<i8>>::assign_str(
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
    pub unsafe fn error_message(this: *const Self) -> *const basic_string<i8> { &raw const (*this).error_message }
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

impl Construct<Isolate> for TestResolver {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) { TestResolver::construct(this, isolate) }
}

pub unsafe fn compile_streaming(
    ret: *mut CompilationResult,
    support: *mut FuzzerSupport,
    enabled_features: WasmEnabledFeatures,
    data: ConstVector<u8>,
    config: u8,
) {
    let isolate = FuzzerSupport::get_isolate(support);
    let i_isolate = isolate as *mut Isolate;
    rt::object!(result = CompilationResult::construct());
    rt::scoped!(weak_ptr<NativeModule>, weak_native_module = weak_ptr::<NativeModule>::new());
    {
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        rt::scoped!(
            shared_ptr<TestResolver>,
            resolver = make_shared::<*mut Isolate, TestResolver, *mut *mut Isolate>(i_isolate)
        );
        rt::scoped!(
            shared_ptr<StreamingDecoder>,
            stream = {
                rt::temp!(t, CompileTimeImports);
                WasmEngine::start_streaming_compilation(
                    get_wasm_engine(),
                    enabled_features,
                    {
                        CompileTimeImports::construct(t.p());
                        t.live()
                    },
                    c"wasm-streaming-fuzzer".as_ptr(),
                    <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<TestResolver>(resolver),
                )
            }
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
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_copy(t.p(), TestResolver::error_message(resolver.arrow()));
                CompilationResult::for_failure(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, CompilationResult);
            CompilationResult::for_success(t.p(), NativeModule::module(TestResolver::native_module(resolver.arrow())));
            CompilationResult::assign_move(result, t.live());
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
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(i_isolate))
        );
        v8_isolate::Isolate::request_garbage_collection_for_testing(
            isolate,
            GarbageCollectionType::FullGarbageCollection,
        );
    }
    CompilationResult::construct_move(ret, result);
}

pub unsafe fn compile_sync(
    ret: *mut CompilationResult,
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    data: ConstVector<u8>,
) {
    rt::object!(thrower = ErrorThrower::construct(isolate, c"wasm-streaming-fuzzer".as_ptr()));
    let mut module_object = DirectHandle::<WasmModuleObject>::new();
    rt::object!(result = CompilationResult::construct());
    if {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        !WasmEngine::sync_compile(
            get_wasm_engine(),
            isolate,
            enabled_features,
            {
                CompileTimeImports::construct(t.p());
                t.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                    unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t_3.p(), data);
                    t_3.live()
                });
                t_2.live()
            },
            basic_string_view::<i8, CharTraitsI8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle(&raw mut module_object)
    } {
        let error = DirectHandle::<Object>::from_direct_handle_js_object(ErrorThrower::reify(thrower));
        let error_msg = Object::to_string_object_direct_handle(isolate, error).to_handle_checked();
        {
            rt::temp!(t, UniquePtrI8Array);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t_2.p(),
                (*{
                    *t.p() = String::to_c_string(error_msg.arrow().arrow().arrow(), std::ptr::null_mut::<usize>());
                    t.live()
                })
                .get(),
                rt::zeroed!(allocator<i8>),
            );
            CompilationResult::for_failure(ret, t_2.live());
        }
        return;
    }
    CompilationResult::for_success(
        ret,
        NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(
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
            <basic_string<i8>>::c_str(&raw const (*streaming_result).error_message)
        } else {
            <basic_string<i8>>::c_str(&raw const (*sync_result).error_message)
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
        fatal!(
            c"Error messages differ:\nstreaming: %s\n     sync: %s".as_ptr(),
            <basic_string<i8>>::c_str(&raw const (*streaming_result).error_message),
            <basic_string<i8>>::c_str(&raw const (*sync_result).error_message)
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

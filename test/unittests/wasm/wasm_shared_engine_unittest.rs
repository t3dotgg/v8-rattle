// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-shared-engine-unittest.cc

use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{__list_iterator, list, ne};
use crate::lib::memory::{
    Delete, NewMove, UniquePtrArray_2, UniquePtrWasmSharedEngineTestRunImportedTest,
    UniquePtrWasmSharedEngineTestRunSeparatedTest, UniquePtrWasmSharedEngineTestRunThreadedBuildingAsyncTest,
    UniquePtrWasmSharedEngineTestRunThreadedBuildingSyncTest, UniquePtrWasmSharedEngineTestRunThreadedExecutionTest,
    UniquePtrWasmSharedEngineTestRunThreadedTierUpTest, allocator, default_delete, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithArgs;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq, unreachable};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_2};
use crate::src::base::vector::{ConstVector, Vector, vector_of_ref};
use crate::src::execution::{isolate, microtask_queue};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_wasm_instance_object};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::JSAny;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, InstantiationResultResolver, WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmFunction;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_I32_CONST};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_module_runner::{call_wasm_function_for_testing, compile_and_instantiate_for_testing};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin;
use crate::test_::unittests::wasm::wasm_runner::WasmUninitializedTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// Create a new Isolate and a context and enter both.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewIsolateScope {
    pub isolate: *mut Isolate,
    pub array_buffer_allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub zone: unique_ptr<Zone, default_delete<Zone>>,
}

impl NewIsolateScope {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            isolate: Isolate::allocate(),
            array_buffer_allocator: unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(
                ArrayBufferAllocator::new_default_allocator(),
            ),
            zone: unique_ptr::<Zone, default_delete<Zone>>::new(),
        };
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = this.array_buffer_allocator.get();
        Isolate::initialize(this.isolate, create_params);
        Isolate::enter(Self::v8_isolate(&raw mut this));
        let _handle_scope = rt::scoped(HandleScope::new(Self::v8_isolate(&raw mut this)));
        Context::enter(Local::<Context>::arrow(&Context::make(
            Self::v8_isolate(&raw mut this),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        )));
        let p = rt::operator_new(size_of::<Zone>()) as *mut Zone;
        Zone::construct(p, isolate::Isolate::allocator(Self::isolate(&raw mut this)), c"NewIsolateScope".as_ptr());
        unique_ptr::<Zone, default_delete<Zone>>::reset::<()>(&raw mut this.zone, p);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Zone, default_delete<Zone>>::reset::<()>(&raw mut (*this).zone, std::ptr::null_mut::<Zone>());
        Isolate::exit(Self::v8_isolate(this));
        Isolate::dispose((*this).isolate);
        unique_ptr::<Zone, default_delete<Zone>>::destroy_2::<()>(&raw mut (*this).zone);
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::destroy::<(), (), ()>(
            &raw mut (*this).array_buffer_allocator,
        );
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone.get() }

    #[inline]
    pub unsafe fn v8_isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut isolate::Isolate { (*this).isolate as *mut isolate::Isolate }

    #[inline]
    pub unsafe fn compile_and_instantiate(
        this: *mut Self,
        buffer: *mut ZoneBuffer,
    ) -> DirectHandle<WasmInstanceObject> {
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(Self::isolate(this), c"CompileAndInstantiate".as_ptr()));
        let instance = compile_and_instantiate_for_testing(
            Self::isolate(this),
            &raw mut thrower,
            vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(buffer).to_u8_vector(),
        );
        instance.to_handle_checked()
    }

    #[inline]
    pub unsafe fn import_instance(
        this: *mut Self,
        mut shared_module: shared_ptr<NativeModule>,
    ) -> DirectHandle<WasmInstanceObject> {
        let _shared_module = rt::guard(&raw mut shared_module);
        let module_object = WasmEngine::import_native_module(
            get_wasm_engine(),
            Self::isolate(this),
            <shared_ptr<NativeModule>>::new_copy(shared_module),
            string_view::new(),
        );
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(Self::isolate(this), c"ImportInstance".as_ptr()));
        let instance = WasmEngine::sync_instantiate(
            get_wasm_engine(),
            Self::isolate(this),
            &raw mut thrower,
            module_object,
            MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        );
        instance.to_handle_checked()
    }

    #[inline]
    pub unsafe fn export_instance(
        this: *mut Self,
        instance: DirectHandle<WasmInstanceObject>,
    ) -> shared_ptr<NativeModule> {
        CppGCManagedPtr::<NativeModule>::as_shared_ptr_move(
            &mut rt::scoped(WasmModuleObject::native_module(
                WasmInstanceObject::module_object(instance.arrow().arrow().arrow()).arrow(),
            ))
            .0,
        )
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, instance: DirectHandle<WasmInstanceObject>) -> i32 {
        call_wasm_function_for_testing(
            Self::isolate(this),
            instance,
            c"main".as_ptr(),
            ConstVector::<DirectHandle<Object>>::new(),
            std::ptr::null_mut::<UniquePtrArray_2<[i8; 0], *const i8>>(),
        )
    }
}

impl rt::Destroy for NewIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NewIsolateScope) { NewIsolateScope::destroy(this) }
}

/// A thread that executes a callback in a new isolate and context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithNewIsolate {
    pub base: SandboxableThread,
    pub callback: function<*const __policy_storage, *mut NewIsolateScope>,
}

impl ThreadWithNewIsolate {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) {
        ((**(this as *const *const ThreadWithNewIsolateVtable)).destroy)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(THREAD_WITH_NEW_ISOLATE_VTABLE);
        function::<*const __policy_storage, *mut NewIsolateScope>::destroy(&raw mut (*this).callback);
        SandboxableThread::destroy(this as *mut SandboxableThread);
    }
}

rt::forward!(ThreadWithNewIsolate as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl ThreadWithNewIsolate {
    #[inline]
    pub unsafe fn construct(this: *mut Self, callback: *mut function<*const __policy_storage, *mut NewIsolateScope>) {
        SandboxableThread::construct(
            this as *mut SandboxableThread,
            &ThreadOptions::with_name(c"ThreadWithNewIsolate".as_ptr(), 0),
        );
        (*this).base.base.vptr = rt::table!(THREAD_WITH_NEW_ISOLATE_VTABLE);
        (*this).callback = function::<*const __policy_storage, *mut NewIsolateScope>::new_copy(callback);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
        function::<*const __policy_storage, *mut NewIsolateScope>::call_2(
            &raw const (*this).callback,
            &raw mut isolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithNewIsolateVtable {
    pub destroy: unsafe fn(*mut ThreadWithNewIsolate),
    pub delete: unsafe fn(*mut ThreadWithNewIsolate),
    pub run: unsafe fn(*mut ThreadWithNewIsolate),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadWithNewIsolate),
    pub dispatch: unsafe fn(*mut ThreadWithNewIsolate),
}

impl rt::Destroy for ThreadWithNewIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadWithNewIsolate) { ThreadWithNewIsolate::destroy(this) }
}

pub static THREAD_WITH_NEW_ISOLATE_VTABLE: rt::Const<(rt::VTable<ThreadWithNewIsolateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadWithNewIsolateVtable {
            destroy: ThreadWithNewIsolate::destroy,
            delete: |p0| unsafe {
                ThreadWithNewIsolate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ThreadWithNewIsolate::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        },
    },));

pub unsafe fn build_return_constant_module(zone: *mut Zone, constant: i32) -> *mut ZoneBuffer {
    let sigs = rt::room!(TestSignatures);
    let buffer = Zone::make::<ZoneBuffer>(zone, ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE));
    let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
    let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
    WasmModuleBuilder::add_export(WasmFunctionBuilder::builder(f), string_view::of(c"main"), f);
    WasmFunctionBuilder::emit_code(
        f,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            ((constant & ((1 << 7) - 1)) | 0x80) as u8,
            ((constant >> 7) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ]),
    );
    WasmModuleBuilder::write_to(builder, buffer);
    buffer
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockInstantiationResolver {
    pub base: InstantiationResultResolver,
    pub out_instance: *mut Handle<Object>,
}

impl MockInstantiationResolver {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MockInstantiationResolverVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InstantiationResultResolver::destroy(this as *mut InstantiationResultResolver);
    }
}

rt::forward!(MockInstantiationResolver as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl MockInstantiationResolver {
    #[inline]
    pub unsafe fn new(out_instance: *mut Handle<Object>) -> Self {
        let mut this = Self { base: InstantiationResultResolver::new(), out_instance };
        this.base.vptr = rt::table!(MOCK_INSTANTIATION_RESOLVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn on_instantiation_succeeded(this: *mut Self, result: DirectHandle<WasmInstanceObject>) {
        *(*(*this).out_instance).base.location() = HeapObject::ptr(result.arrow().arrow().arrow() as *const HeapObject);
    }

    #[inline]
    pub unsafe fn on_instantiation_failed(this: *mut Self, error_reason: DirectHandle<JSAny>) { unreachable!() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockInstantiationResolverVtable {
    pub on_instantiation_succeeded: unsafe fn(*mut MockInstantiationResolver, usize),
    pub on_instantiation_failed: unsafe fn(*mut MockInstantiationResolver, usize),
    pub destroy: unsafe fn(*mut MockInstantiationResolver),
    pub delete: unsafe fn(*mut MockInstantiationResolver),
}

pub static MOCK_INSTANTIATION_RESOLVER_VTABLE: rt::Const<(rt::VTable<MockInstantiationResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockInstantiationResolverVtable {
            on_instantiation_succeeded: |p0, p1| unsafe {
                MockInstantiationResolver::on_instantiation_succeeded(p0, rt::same_bytes(p1))
            },
            on_instantiation_failed: |p0, p1| unsafe {
                MockInstantiationResolver::on_instantiation_failed(p0, rt::same_bytes(p1))
            },
            destroy: MockInstantiationResolver::destroy,
            delete: |p0| unsafe {
                MockInstantiationResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockCompilationResolver {
    pub base: CompilationResultResolver,
    pub isolate: *mut NewIsolateScope,
    pub out_instance: *mut Handle<Object>,
}

impl MockCompilationResolver {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MockCompilationResolverVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }
}

rt::forward!(MockCompilationResolver as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl MockCompilationResolver {
    #[inline]
    pub unsafe fn new(isolate: *mut NewIsolateScope, out_instance: *mut Handle<Object>) -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), isolate, out_instance };
        this.base.vptr = rt::table!(MOCK_COMPILATION_RESOLVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, result: DirectHandle<WasmModuleObject>) {
        WasmEngine::async_instantiate(
            get_wasm_engine(),
            NewIsolateScope::isolate((*this).isolate),
            unique_ptr::<InstantiationResultResolver, default_delete<InstantiationResultResolver>>::from_unique_ptr::<
                unique_ptr<MockInstantiationResolver, default_delete<MockInstantiationResolver>>,
                MockInstantiationResolver,
            >(
                &mut rt::scoped(make_unique::<
                    MockInstantiationResolver,
                    unique_ptr<MockInstantiationResolver, default_delete<MockInstantiationResolver>>,
                >(MockInstantiationResolver::new((*this).out_instance)))
                .0,
            ),
            result,
            MaybeDirectHandle::<JSReceiver>::new(),
        );
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<JSAny>) { unreachable!() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockCompilationResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut MockCompilationResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut MockCompilationResolver, usize),
    pub destroy: unsafe fn(*mut MockCompilationResolver),
    pub delete: unsafe fn(*mut MockCompilationResolver),
}

pub static MOCK_COMPILATION_RESOLVER_VTABLE: rt::Const<(rt::VTable<MockCompilationResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockCompilationResolverVtable {
            on_compilation_succeeded: |p0, p1| unsafe {
                MockCompilationResolver::on_compilation_succeeded(p0, rt::same_bytes(p1))
            },
            on_compilation_failed: |p0, p1| unsafe {
                MockCompilationResolver::on_compilation_failed(p0, rt::same_bytes(p1))
            },
            destroy: MockCompilationResolver::destroy,
            delete: |p0| unsafe {
                MockCompilationResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

pub unsafe fn pump_message_loop(isolate: *mut NewIsolateScope) {
    default_platform::pump_message_loop(
        V8::get_current_platform(),
        NewIsolateScope::v8_isolate(isolate),
        MessageLoopBehavior::WaitForWork,
    );
    microtask_queue::MicrotaskQueue::run_microtasks(
        isolate::Isolate::default_microtask_queue(NewIsolateScope::isolate(isolate)),
        NewIsolateScope::isolate(isolate),
    );
}

pub unsafe fn compile_and_instantiate_async(
    isolate: *mut NewIsolateScope,
    buffer: *mut ZoneBuffer,
) -> DirectHandle<WasmInstanceObject> {
    let mut maybe_instance = Handle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::zero().base),
        NewIsolateScope::isolate(isolate),
    );
    let enabled_features = WasmEnabledFeatures::from_isolate(NewIsolateScope::isolate(isolate));
    let api_method_name: *const i8 = c"Test.CompileAndInstantiateAsync".as_ptr();
    {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_3, unique_ptr<MockCompilationResolver, default_delete<MockCompilationResolver>>);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_4, UniqueArray<u8, *const u8>);
        WasmEngine::async_compile(
            get_wasm_engine(),
            NewIsolateScope::isolate(isolate),
            enabled_features,
            {
                *t.p() = CompileTimeImports::new();
                t.live()
            },
            <shared_ptr<CompilationResultResolver>>::from_unique_ptr_2::<MockCompilationResolver>({
                *t_3.p() = make_unique::<
                    MockCompilationResolver,
                    unique_ptr<MockCompilationResolver, default_delete<MockCompilationResolver>>,
                >(MockCompilationResolver::new(isolate, &raw mut maybe_instance));
                t_3.live()
            }),
            {
                UniqueArray::<u8, *const u8>::construct_2(t_4.p(), {
                    unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t_2.p(), buffer);
                    t_2.live()
                });
                t_4.live()
            },
            api_method_name,
        );
    }
    while !is_wasm_instance_object(maybe_instance.deref_object()) {
        pump_message_loop(isolate);
    }
    let instance = DirectHandle::<WasmInstanceObject>::from_handle(cast::<
        Handle<Object>,
        Handle<WasmInstanceObject>,
        WasmInstanceObject,
        Object,
    >(maybe_instance));
    instance
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunSeparatedTest {
    pub base: WasmUninitializedTestBase,
}

impl WasmSharedEngineTestRunSeparatedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
            let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let buffer = build_return_constant_module(NewIsolateScope::zone(&raw const isolate), 23);
            let instance = NewIsolateScope::compile_and_instantiate(&raw mut isolate, buffer);
            check_eq!(23, NewIsolateScope::run(&raw mut isolate, instance), c"23 == isolate.Run(instance)");
        }
        {
            rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
            let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let buffer = build_return_constant_module(NewIsolateScope::zone(&raw const isolate), 42);
            let instance = NewIsolateScope::compile_and_instantiate(&raw mut isolate, buffer);
            check_eq!(42, NewIsolateScope::run(&raw mut isolate, instance), c"42 == isolate.Run(instance)");
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunSeparated".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 179)).0, get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 179), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 179), UniquePtrWasmSharedEngineTestRunSeparatedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmSharedEngineTestRunSeparatedTest>, UniquePtrWasmSharedEngineTestRunSeparatedTest>(TestFactoryImpl::<WasmSharedEngineTestRunSeparatedTest>::new_wasm_shared_engine_test_run_separated_test())).0) as *mut TestFactoryBase)
    };
}

impl WasmSharedEngineTestRunSeparatedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUninitializedTestBase::construct(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) = rt::table!(WASM_SHARED_ENGINE_TEST_RUN_SEPARATED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmUninitializedTestBase::destroy(this as *mut WasmUninitializedTestBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunSeparatedTestVtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTestRunSeparatedTest),
    pub delete: unsafe fn(*mut WasmSharedEngineTestRunSeparatedTest),
    pub set_up: unsafe fn(*mut WasmSharedEngineTestRunSeparatedTest),
    pub tear_down: unsafe fn(*mut WasmSharedEngineTestRunSeparatedTest),
    pub test_body: unsafe fn(*mut WasmSharedEngineTestRunSeparatedTest),
    pub setup: unsafe fn(*mut WasmSharedEngineTestRunSeparatedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SHARED_ENGINE_TEST_RUN_SEPARATED_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTestRunSeparatedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTestRunSeparatedTestVtable {
        destroy: WasmSharedEngineTestRunSeparatedTest::destroy,
        delete: |p0| unsafe {
            WasmSharedEngineTestRunSeparatedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSharedEngineTestRunSeparatedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunImportedTest {
    pub base: WasmUninitializedTestBase,
}

impl WasmSharedEngineTestRunImportedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(shared_ptr<NativeModule>, module = <shared_ptr<NativeModule>>::new());
        {
            rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
            let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let buffer = build_return_constant_module(NewIsolateScope::zone(&raw const isolate), 23);
            let instance = NewIsolateScope::compile_and_instantiate(&raw mut isolate, buffer);
            <shared_ptr<NativeModule>>::assign_move(
                &raw mut module,
                &mut rt::scoped(NewIsolateScope::export_instance(&raw mut isolate, instance)).0,
            );
            check_eq!(23, NewIsolateScope::run(&raw mut isolate, instance), c"23 == isolate.Run(instance)");
        }
        {
            rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
            let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let instance =
                NewIsolateScope::import_instance(&raw mut isolate, <shared_ptr<NativeModule>>::new_copy(module));
            check_eq!(23, NewIsolateScope::run(&raw mut isolate, instance), c"23 == isolate.Run(instance)");
        }
    }
}

pub static WASM_SHARED_ENGINE_TEST_RUN_IMPORTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_shared_engine_test_run_imported_test_test_info() {
    *WASM_SHARED_ENGINE_TEST_RUN_IMPORTED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunImported".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 198)).0, get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 198), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 198), UniquePtrWasmSharedEngineTestRunImportedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmSharedEngineTestRunImportedTest>, UniquePtrWasmSharedEngineTestRunImportedTest>(TestFactoryImpl::<WasmSharedEngineTestRunImportedTest>::new_wasm_shared_engine_test_run_imported_test())).0) as *mut TestFactoryBase)
    };
}

impl WasmSharedEngineTestRunImportedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUninitializedTestBase::construct(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) = rt::table!(WASM_SHARED_ENGINE_TEST_RUN_IMPORTED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmUninitializedTestBase::destroy(this as *mut WasmUninitializedTestBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunImportedTestVtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTestRunImportedTest),
    pub delete: unsafe fn(*mut WasmSharedEngineTestRunImportedTest),
    pub set_up: unsafe fn(*mut WasmSharedEngineTestRunImportedTest),
    pub tear_down: unsafe fn(*mut WasmSharedEngineTestRunImportedTest),
    pub test_body: unsafe fn(*mut WasmSharedEngineTestRunImportedTest),
    pub setup: unsafe fn(*mut WasmSharedEngineTestRunImportedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SHARED_ENGINE_TEST_RUN_IMPORTED_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTestRunImportedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTestRunImportedTestVtable {
        destroy: WasmSharedEngineTestRunImportedTest::destroy,
        delete: |p0| unsafe {
            WasmSharedEngineTestRunImportedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSharedEngineTestRunImportedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedBuildingSyncTest {
    pub base: WasmUninitializedTestBase,
}

impl WasmSharedEngineTestRunThreadedBuildingSyncTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(thread1, ThreadWithNewIsolate);
        {
            rt::temp!(t, function<*const __policy_storage, *mut NewIsolateScope>);
            function::<*const __policy_storage, *mut NewIsolateScope>::construct::<
                WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure,
            >(t.p(), WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure { _empty: 0 });
            ThreadWithNewIsolate::construct(thread1, t.live());
        }
        let _thread1 = rt::guard(thread1);
        rt::local!(thread2, ThreadWithNewIsolate);
        {
            rt::temp!(t, function<*const __policy_storage, *mut NewIsolateScope>);
            function::<*const __policy_storage, *mut NewIsolateScope>::construct::<
                WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2,
            >(t.p(), WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2 { _empty: 0 });
            ThreadWithNewIsolate::construct(thread2, t.live());
        }
        let _thread2 = rt::guard(thread2);
        check!(Thread::start(thread1 as *mut Thread), c"thread1.Start()");
        check!(Thread::start(thread2 as *mut Thread), c"thread2.Start()");
        Thread::join(thread1 as *mut Thread);
        Thread::join(thread2 as *mut Thread);
    }
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_SYNC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_shared_engine_test_run_threaded_building_sync_test_test_info() {
    *WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_SYNC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunThreadedBuildingSync".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 217)).0, get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 217), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 217), UniquePtrWasmSharedEngineTestRunThreadedBuildingSyncTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmSharedEngineTestRunThreadedBuildingSyncTest>, UniquePtrWasmSharedEngineTestRunThreadedBuildingSyncTest>(TestFactoryImpl::<WasmSharedEngineTestRunThreadedBuildingSyncTest>::new_wasm_shared_engine_test_run_threaded_building_sync_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let buffer = build_return_constant_module(NewIsolateScope::zone(isolate), 23);
        let instance = NewIsolateScope::compile_and_instantiate(isolate, buffer);
        check_eq!(23, NewIsolateScope::run(isolate, instance), c"23 == isolate->Run(instance)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let buffer = build_return_constant_module(NewIsolateScope::zone(isolate), 42);
        let instance = NewIsolateScope::compile_and_instantiate(isolate, buffer);
        check_eq!(42, NewIsolateScope::run(isolate, instance), c"42 == isolate->Run(instance)");
    }
}

impl WasmSharedEngineTestRunThreadedBuildingSyncTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUninitializedTestBase::construct(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) = rt::table!(WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_SYNC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmUninitializedTestBase::destroy(this as *mut WasmUninitializedTestBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedBuildingSyncTestVtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingSyncTest),
    pub delete: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingSyncTest),
    pub set_up: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingSyncTest),
    pub tear_down: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingSyncTest),
    pub test_body: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingSyncTest),
    pub setup: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingSyncTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_SYNC_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTestRunThreadedBuildingSyncTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTestRunThreadedBuildingSyncTestVtable {
        destroy: WasmSharedEngineTestRunThreadedBuildingSyncTest::destroy,
        delete: |p0| unsafe {
            WasmSharedEngineTestRunThreadedBuildingSyncTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSharedEngineTestRunThreadedBuildingSyncTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure as CallWithArgs<*mut NewIsolateScope, ()>: call(this: *const Self, isolate: *mut NewIsolateScope) = Self::call);
rt::forward!(WasmSharedEngineTestRunThreadedBuildingSyncTestTestBodyClosure_2 as CallWithArgs<*mut NewIsolateScope, ()>: call(this: *const Self, isolate: *mut NewIsolateScope) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedBuildingAsyncTest {
    pub base: WasmUninitializedTestBase,
}

impl WasmSharedEngineTestRunThreadedBuildingAsyncTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(thread1, ThreadWithNewIsolate);
        {
            rt::temp!(t, function<*const __policy_storage, *mut NewIsolateScope>);
            function::<*const __policy_storage, *mut NewIsolateScope>::construct::<
                WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure,
            >(t.p(), WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure { _empty: 0 });
            ThreadWithNewIsolate::construct(thread1, t.live());
        }
        let _thread1 = rt::guard(thread1);
        rt::local!(thread2, ThreadWithNewIsolate);
        {
            rt::temp!(t, function<*const __policy_storage, *mut NewIsolateScope>);
            function::<*const __policy_storage, *mut NewIsolateScope>::construct::<
                WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2,
            >(t.p(), WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2 { _empty: 0 });
            ThreadWithNewIsolate::construct(thread2, t.live());
        }
        let _thread2 = rt::guard(thread2);
        check!(Thread::start(thread1 as *mut Thread), c"thread1.Start()");
        check!(Thread::start(thread2 as *mut Thread), c"thread2.Start()");
        Thread::join(thread1 as *mut Thread);
        Thread::join(thread2 as *mut Thread);
    }
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_ASYNC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_shared_engine_test_run_threaded_building_async_test_test_info() {
    *WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_ASYNC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunThreadedBuildingAsync".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 238)).0, get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 238), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 238), UniquePtrWasmSharedEngineTestRunThreadedBuildingAsyncTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmSharedEngineTestRunThreadedBuildingAsyncTest>, UniquePtrWasmSharedEngineTestRunThreadedBuildingAsyncTest>(TestFactoryImpl::<WasmSharedEngineTestRunThreadedBuildingAsyncTest>::new_wasm_shared_engine_test_run_threaded_building_async_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let buffer = build_return_constant_module(NewIsolateScope::zone(isolate), 23);
        let instance = compile_and_instantiate_async(isolate, buffer);
        check_eq!(23, NewIsolateScope::run(isolate, instance), c"23 == isolate->Run(instance)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let buffer = build_return_constant_module(NewIsolateScope::zone(isolate), 42);
        let instance = compile_and_instantiate_async(isolate, buffer);
        check_eq!(42, NewIsolateScope::run(isolate, instance), c"42 == isolate->Run(instance)");
    }
}

impl WasmSharedEngineTestRunThreadedBuildingAsyncTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUninitializedTestBase::construct(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) = rt::table!(WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_ASYNC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmUninitializedTestBase::destroy(this as *mut WasmUninitializedTestBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedBuildingAsyncTestVtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingAsyncTest),
    pub delete: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingAsyncTest),
    pub set_up: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingAsyncTest),
    pub tear_down: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingAsyncTest),
    pub test_body: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingAsyncTest),
    pub setup: unsafe fn(*mut WasmSharedEngineTestRunThreadedBuildingAsyncTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_ASYNC_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTestRunThreadedBuildingAsyncTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTestRunThreadedBuildingAsyncTestVtable {
        destroy: WasmSharedEngineTestRunThreadedBuildingAsyncTest::destroy,
        delete: |p0| unsafe {
            WasmSharedEngineTestRunThreadedBuildingAsyncTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSharedEngineTestRunThreadedBuildingAsyncTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure as CallWithArgs<*mut NewIsolateScope, ()>: call(this: *const Self, isolate: *mut NewIsolateScope) = Self::call);
rt::forward!(WasmSharedEngineTestRunThreadedBuildingAsyncTestTestBodyClosure_2 as CallWithArgs<*mut NewIsolateScope, ()>: call(this: *const Self, isolate: *mut NewIsolateScope) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedExecutionTest {
    pub base: WasmUninitializedTestBase,
}

impl WasmSharedEngineTestRunThreadedExecutionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(shared_ptr<NativeModule>, module = <shared_ptr<NativeModule>>::new());
        {
            rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
            let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let buffer = build_return_constant_module(NewIsolateScope::zone(&raw const isolate), 23);
            let instance = NewIsolateScope::compile_and_instantiate(&raw mut isolate, buffer);
            <shared_ptr<NativeModule>>::assign_move(
                &raw mut module,
                &mut rt::scoped(NewIsolateScope::export_instance(&raw mut isolate, instance)).0,
            );
        }
        rt::local!(thread1, ThreadWithNewIsolate);
        {
            rt::temp!(t, function<*const __policy_storage, *mut NewIsolateScope>);
            function::<*const __policy_storage, *mut NewIsolateScope>::construct_from_test_body_closure::<
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
            >(
                t.p(),
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure {
                    module: <shared_ptr<NativeModule>>::new_copy(module),
                },
            );
            ThreadWithNewIsolate::construct(thread1, t.live());
        }
        let _thread1 = rt::guard(thread1);
        rt::local!(thread2, ThreadWithNewIsolate);
        {
            rt::temp!(t, function<*const __policy_storage, *mut NewIsolateScope>);
            function::<*const __policy_storage, *mut NewIsolateScope>::construct_from_test_body_closure::<
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
            >(
                t.p(),
                WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 {
                    module: <shared_ptr<NativeModule>>::new_copy(module),
                },
            );
            ThreadWithNewIsolate::construct(thread2, t.live());
        }
        let _thread2 = rt::guard(thread2);
        check!(Thread::start(thread1 as *mut Thread), c"thread1.Start()");
        check!(Thread::start(thread2 as *mut Thread), c"thread2.Start()");
        Thread::join(thread1 as *mut Thread);
        Thread::join(thread2 as *mut Thread);
    }
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_EXECUTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_shared_engine_test_run_threaded_execution_test_test_info() {
    *WASM_SHARED_ENGINE_TEST_RUN_THREADED_EXECUTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunThreadedExecution".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 259)).0, get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 259), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 259), UniquePtrWasmSharedEngineTestRunThreadedExecutionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmSharedEngineTestRunThreadedExecutionTest>, UniquePtrWasmSharedEngineTestRunThreadedExecutionTest>(TestFactoryImpl::<WasmSharedEngineTestRunThreadedExecutionTest>::new_wasm_shared_engine_test_run_threaded_execution_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure {
    pub module: shared_ptr<NativeModule>,
}

impl WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { module: <shared_ptr<NativeModule>>::new_copy((*other).module) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { module: <shared_ptr<NativeModule>>::new_move(&raw mut (*other).module) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let instance = NewIsolateScope::import_instance(isolate, <shared_ptr<NativeModule>>::new_copy((*this).module));
        check_eq!(23, NewIsolateScope::run(isolate, instance), c"23 == isolate->Run(instance)");
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<NativeModule>>::destroy(&raw mut (*this).module); }
}

impl rt::Destroy for WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure) {
        WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 {
    pub module: shared_ptr<NativeModule>,
}

impl WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { module: <shared_ptr<NativeModule>>::new_copy((*other).module) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { module: <shared_ptr<NativeModule>>::new_move(&raw mut (*other).module) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let instance = NewIsolateScope::import_instance(isolate, <shared_ptr<NativeModule>>::new_copy((*this).module));
        check_eq!(23, NewIsolateScope::run(isolate, instance), c"23 == isolate->Run(instance)");
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<NativeModule>>::destroy(&raw mut (*this).module); }
}

impl rt::Destroy for WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2) {
        WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2::destroy(this)
    }
}

impl WasmSharedEngineTestRunThreadedExecutionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUninitializedTestBase::construct(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) = rt::table!(WASM_SHARED_ENGINE_TEST_RUN_THREADED_EXECUTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmUninitializedTestBase::destroy(this as *mut WasmUninitializedTestBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedExecutionTestVtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTestRunThreadedExecutionTest),
    pub delete: unsafe fn(*mut WasmSharedEngineTestRunThreadedExecutionTest),
    pub set_up: unsafe fn(*mut WasmSharedEngineTestRunThreadedExecutionTest),
    pub tear_down: unsafe fn(*mut WasmSharedEngineTestRunThreadedExecutionTest),
    pub test_body: unsafe fn(*mut WasmSharedEngineTestRunThreadedExecutionTest),
    pub setup: unsafe fn(*mut WasmSharedEngineTestRunThreadedExecutionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_EXECUTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTestRunThreadedExecutionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTestRunThreadedExecutionTestVtable {
        destroy: WasmSharedEngineTestRunThreadedExecutionTest::destroy,
        delete: |p0| unsafe {
            WasmSharedEngineTestRunThreadedExecutionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSharedEngineTestRunThreadedExecutionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure as NewWithZone<*const WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure as CallWithArgs<*mut NewIsolateScope, ()>: call(this: *const Self, isolate: *mut NewIsolateScope) = Self::call);
rt::forward!(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 as NewWithZone<*const WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 as CallWithArgs<*mut NewIsolateScope, ()>: call(this: *const Self, isolate: *mut NewIsolateScope) = Self::call);
rt::forward!(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedTierUpTest {
    pub base: WasmUninitializedTestBase,
}

impl WasmSharedEngineTestRunThreadedTierUpTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(shared_ptr<NativeModule>, module = <shared_ptr<NativeModule>>::new());
        {
            rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
            let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let buffer = build_return_constant_module(NewIsolateScope::zone(&raw const isolate), 23);
            let instance = NewIsolateScope::compile_and_instantiate(&raw mut isolate, buffer);
            <shared_ptr<NativeModule>>::assign_move(
                &raw mut module,
                &mut rt::scoped(NewIsolateScope::export_instance(&raw mut isolate, instance)).0,
            );
        }
        let number_of_threads: i32 = 5;
        rt::object!(threads = list::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::construct());
        for _ in 0..number_of_threads {
            list::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::emplace_back_test_body_closure::<
                WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
            >(
                threads,
                &mut rt::scoped(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure {
                    module: <shared_ptr<NativeModule>>::new_copy(module),
                })
                .0,
            );
        }
        list::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::emplace_back_test_body_closure::<
            WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
        >(
            threads,
            &mut rt::scoped(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 {
                module: <shared_ptr<NativeModule>>::new_copy(module),
            })
            .0,
        );
        let mut begin = list::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::begin_mut(threads);
        let end = list::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::end_mut(threads);
        while ne::<ThreadWithNewIsolate>(begin, end) {
            let thread = begin.deref();
            check!(Thread::start(thread as *mut Thread), c"thread.Start()");
            __list_iterator::<ThreadWithNewIsolate>::inc(&raw mut begin);
        }
        let mut begin_2 = list::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::begin_mut(threads);
        let end_2 = list::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::end_mut(threads);
        while ne::<ThreadWithNewIsolate>(begin_2, end_2) {
            let thread = begin_2.deref();
            Thread::join(thread as *mut Thread);
            __list_iterator::<ThreadWithNewIsolate>::inc(&raw mut begin_2);
        }
    }
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_TIER_UP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_shared_engine_test_run_threaded_tier_up_test_test_info() {
    *WASM_SHARED_ENGINE_TEST_RUN_THREADED_TIER_UP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunThreadedTierUp".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 285)).0, get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 285), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(), 285), UniquePtrWasmSharedEngineTestRunThreadedTierUpTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmSharedEngineTestRunThreadedTierUpTest>, UniquePtrWasmSharedEngineTestRunThreadedTierUpTest>(TestFactoryImpl::<WasmSharedEngineTestRunThreadedTierUpTest>::new_wasm_shared_engine_test_run_threaded_tier_up_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure {
    pub module: shared_ptr<NativeModule>,
}

impl WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { module: <shared_ptr<NativeModule>>::new_copy((*other).module) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { module: <shared_ptr<NativeModule>>::new_move(&raw mut (*other).module) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let number_of_iterations: i32 = 100;
        let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let instance = NewIsolateScope::import_instance(isolate, <shared_ptr<NativeModule>>::new_copy((*this).module));
        for _ in 0..number_of_iterations {
            check_eq!(23, NewIsolateScope::run(isolate, instance), c"23 == isolate->Run(instance)");
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<NativeModule>>::destroy(&raw mut (*this).module); }
}

impl rt::Destroy for WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure) {
        WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 {
    pub module: shared_ptr<NativeModule>,
}

impl WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { module: <shared_ptr<NativeModule>>::new_copy((*other).module) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { module: <shared_ptr<NativeModule>>::new_move(&raw mut (*other).module) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let instance = NewIsolateScope::import_instance(isolate, <shared_ptr<NativeModule>>::new_copy((*this).module));
        let mut detected = WasmDetectedFeatures::new();
        WasmCompilationUnit::compile_wasm_function(
            (*this).module.get(),
            &raw mut detected,
            vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*NativeModule::module((*this).module.arrow())).functions,
                0,
            ),
            ExecutionTier::Turbofan,
        );
        check_eq!(23, NewIsolateScope::run(isolate, instance), c"23 == isolate->Run(instance)");
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<NativeModule>>::destroy(&raw mut (*this).module); }
}

impl rt::Destroy for WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2) {
        WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2::destroy(this)
    }
}

impl WasmSharedEngineTestRunThreadedTierUpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUninitializedTestBase::construct(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) = rt::table!(WASM_SHARED_ENGINE_TEST_RUN_THREADED_TIER_UP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmUninitializedTestBase::destroy(this as *mut WasmUninitializedTestBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedTierUpTestVtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTestRunThreadedTierUpTest),
    pub delete: unsafe fn(*mut WasmSharedEngineTestRunThreadedTierUpTest),
    pub set_up: unsafe fn(*mut WasmSharedEngineTestRunThreadedTierUpTest),
    pub tear_down: unsafe fn(*mut WasmSharedEngineTestRunThreadedTierUpTest),
    pub test_body: unsafe fn(*mut WasmSharedEngineTestRunThreadedTierUpTest),
    pub setup: unsafe fn(*mut WasmSharedEngineTestRunThreadedTierUpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_TIER_UP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTestRunThreadedTierUpTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTestRunThreadedTierUpTestVtable {
        destroy: WasmSharedEngineTestRunThreadedTierUpTest::destroy,
        delete: |p0| unsafe {
            WasmSharedEngineTestRunThreadedTierUpTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSharedEngineTestRunThreadedTierUpTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure as NewWithZone<*const WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure as NewMove: new_move(other: *mut Self) -> Self = Self::new_move);
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure as CallWithArgs<*mut NewIsolateScope, ()>: call(this: *const Self, isolate: *mut NewIsolateScope) = Self::call);
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 as NewWithZone<*const WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 as NewMove: new_move(other: *mut Self) -> Self = Self::new_move);
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 as CallWithArgs<*mut NewIsolateScope, ()>: call(this: *const Self, isolate: *mut NewIsolateScope) = Self::call);
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

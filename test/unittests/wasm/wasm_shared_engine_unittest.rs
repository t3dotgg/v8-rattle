// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-shared-engine-unittest.cc

use std::ptr;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{list, ne};
use crate::lib::memory::{
    NewMove, UniquePtrWasmSharedEngineTestRunImportedTest, UniquePtrWasmSharedEngineTestRunSeparatedTest,
    UniquePtrWasmSharedEngineTestRunThreadedBuildingAsyncTest,
    UniquePtrWasmSharedEngineTestRunThreadedBuildingSyncTest, UniquePtrWasmSharedEngineTestRunThreadedExecutionTest,
    UniquePtrWasmSharedEngineTestRunThreadedTierUpTest, allocator, default_delete, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check, check_eq, unreachable};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_zone_buffer};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::execution::isolate;
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_wasm_instance_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::JSAny;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, InstantiationResultResolver, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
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
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Create a new Isolate and a context and enter both.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewIsolateScope {
    pub isolate: Ptr<Isolate>,
    pub array_buffer_allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub zone: unique_ptr<Zone, default_delete<Zone>>,
}

impl NewIsolateScope {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            isolate: Isolate::allocate(),
            array_buffer_allocator: unique_ptr::with_ptr(ArrayBufferAllocator::new_default_allocator()),
            zone: unique_ptr::new(),
        };
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = this.array_buffer_allocator.get();
        Isolate::initialize(this.isolate, create_params);
        this.v8_isolate().enter();
        let _handle_scope = rt::scoped(HandleScope::new(this.v8_isolate()));
        Context::make(
            this.v8_isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        )
        .enter();
        this.zone.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<Zone>()).cast::<Zone>();
            p.construct(this.isolate().allocator(), c"NewIsolateScope".p());
            p
        });
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.zone.reset::<(), (), (), ()>(Ptr::null());
        self.v8_isolate().exit();
        self.isolate.dispose();
        self.zone.destroy::<(), (), (), ()>();
        self.array_buffer_allocator.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone.get() }

    #[inline]
    pub unsafe fn v8_isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<isolate::Isolate> { self.isolate.cast() }

    #[inline]
    pub unsafe fn compile_and_instantiate(&self, buffer: Ptr<ZoneBuffer>) -> DirectHandle<WasmInstanceObject> {
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(self.isolate(), c"CompileAndInstantiate".p()));
        let instance = compile_and_instantiate_for_testing(self.isolate(), thrower.p(), vector_of(buffer).to_vector());
        instance.to_handle_checked()
    }

    #[inline]
    pub unsafe fn import_instance(
        &self,
        mut shared_module: shared_ptr<NativeModule>,
    ) -> DirectHandle<WasmInstanceObject> {
        let _shared_module = rt::guard(shared_module.p());
        let module_object = get_wasm_engine().import_native_module(
            self.isolate(),
            shared_ptr::new_copy(shared_module),
            string_view::new(),
        );
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(self.isolate(), c"ImportInstance".p()));
        let instance = get_wasm_engine().sync_instantiate(
            self.isolate(),
            thrower.p(),
            module_object,
            MaybeDirectHandle::new(),
            MaybeDirectHandle::new(),
        );
        instance.to_handle_checked()
    }

    #[inline]
    pub unsafe fn export_instance(&self, instance: DirectHandle<WasmInstanceObject>) -> shared_ptr<NativeModule> {
        Ptr::to(&mut rt::scoped(instance.module_object().native_module()).0).as_shared_ptr_move()
    }

    #[inline]
    pub unsafe fn run(&self, instance: DirectHandle<WasmInstanceObject>) -> i32 {
        call_wasm_function_for_testing(self.isolate(), instance, c"main".p(), Vector::new(), Ptr::null())
    }
}

impl rt::Destroy for NewIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NewIsolateScope) { NewIsolateScope::destroy(&*this) }
}

/// A thread that executes a callback in a new isolate and context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithNewIsolate {
    pub base: SandboxableThread,
    pub callback: function<*const __policy_storage, *mut NewIsolateScope>,
}

rt::derives!(ThreadWithNewIsolate, base: SandboxableThread);

impl ThreadWithNewIsolate {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<ThreadWithNewIsolateVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(THREAD_WITH_NEW_ISOLATE_VTABLE));
        self.callback.destroy();
        SandboxableThread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, callback: Ptr<function<*const __policy_storage, *mut NewIsolateScope>>) {
        SandboxableThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithNewIsolate".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(THREAD_WITH_NEW_ISOLATE_VTABLE));
        self.m().callback = function::new_copy(callback);
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
        self.callback.call(isolate.p());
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
    unsafe fn destroy(this: *mut ThreadWithNewIsolate) { ThreadWithNewIsolate::destroy(&*this) }
}

pub static THREAD_WITH_NEW_ISOLATE_VTABLE: rt::Const<(rt::VTable<ThreadWithNewIsolateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ThreadWithNewIsolateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
        },
    },));

pub unsafe fn build_return_constant_module(zone: Ptr<Zone>, constant: i32) -> Ptr<ZoneBuffer> {
    let sigs = rt::room!(TestSignatures);
    let buffer = zone.make(ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE));
    let builder = zone.make_wasm_module_builder(zone);
    let f = builder.add_function(TestSignatures::i_v());
    f.builder().add_export(string_view::of(c"main"), f);
    f.emit_code(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        ((constant & ((1 << 7) - 1)) | 0x80) as u8,
        ((constant >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_END as u8,
    ]));
    builder.write_to(buffer);
    buffer
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockInstantiationResolver {
    pub base: InstantiationResultResolver,
    pub out_instance: Ptr<Handle<Object>>,
}

rt::derives!(MockInstantiationResolver, base: InstantiationResultResolver);

impl MockInstantiationResolver {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MockInstantiationResolverVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { InstantiationResultResolver::destroy(self); }

    #[inline]
    pub unsafe fn new(out_instance: Ptr<Handle<Object>>) -> Self {
        let mut this = Self { base: InstantiationResultResolver::new(), out_instance };
        this.vptr = Ptr::new(rt::table!(MOCK_INSTANTIATION_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn on_instantiation_succeeded(&self, result: DirectHandle<WasmInstanceObject>) {
        *self.out_instance.location().m() = result.ptr();
    }

    #[inline]
    pub unsafe fn on_instantiation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) { unreachable!() }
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
        type_info: ptr::null(),
        slots: MockInstantiationResolverVtable {
            on_instantiation_succeeded: |p0, p1| unsafe { (*p0).on_instantiation_succeeded(rt::same_bytes(p1)) },
            on_instantiation_failed: |p0, p1| unsafe { (*p0).on_instantiation_failed(rt::same_bytes(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockCompilationResolver {
    pub base: CompilationResultResolver,
    pub isolate: Ptr<NewIsolateScope>,
    pub out_instance: Ptr<Handle<Object>>,
}

rt::derives!(MockCompilationResolver, base: CompilationResultResolver);

impl MockCompilationResolver {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MockCompilationResolverVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CompilationResultResolver::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<NewIsolateScope>, out_instance: Ptr<Handle<Object>>) -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), isolate, out_instance };
        this.vptr = Ptr::new(rt::table!(MOCK_COMPILATION_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, result: DirectHandle<WasmModuleObject>) {
        get_wasm_engine().async_instantiate(
            self.isolate.isolate(),
            unique_ptr::<InstantiationResultResolver, default_delete<InstantiationResultResolver>>::from_unique_ptr(
                Ptr::to(
                    &mut rt::scoped(make_unique::<
                        _,
                        unique_ptr<MockInstantiationResolver, default_delete<MockInstantiationResolver>>,
                    >(MockInstantiationResolver::new(self.out_instance)))
                    .0,
                ),
            ),
            result,
            MaybeDirectHandle::new(),
        );
    }

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) { unreachable!() }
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
        type_info: ptr::null(),
        slots: MockCompilationResolverVtable {
            on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
            on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

pub unsafe fn pump_message_loop(isolate: Ptr<NewIsolateScope>) {
    default_platform::pump_message_loop(
        V8::get_current_platform(),
        isolate.v8_isolate(),
        MessageLoopBehavior::WaitForWork,
    );
    isolate.isolate().default_microtask_queue().run_microtasks(isolate.isolate());
}

pub unsafe fn compile_and_instantiate_async(
    isolate: Ptr<NewIsolateScope>,
    buffer: Ptr<ZoneBuffer>,
) -> DirectHandle<WasmInstanceObject> {
    let mut maybe_instance =
        Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::zero().base), isolate.isolate());
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate.isolate());
    let api_method_name = c"Test.CompileAndInstantiateAsync".p();
    {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_3, unique_ptr<MockCompilationResolver, default_delete<MockCompilationResolver>>);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_4, UniqueArray<u8>);
        get_wasm_engine().async_compile(
            isolate.isolate(),
            enabled_features,
            {
                *t.p().m() = CompileTimeImports::new();
                t.live()
            },
            shared_ptr::from_unique_ptr_2::<MockCompilationResolver>({
                *t_3.p().m() = make_unique(MockCompilationResolver::new(isolate, maybe_instance.p()));
                t_3.live()
            }),
            {
                unique_copy_of_zone_buffer(t_2.p(), buffer);
                t_4.p().construct_2(t_2.live());
                t_4.live()
            },
            api_method_name,
        );
    }
    while !is_wasm_instance_object(maybe_instance.deref_object()) {
        pump_message_loop(isolate);
    }
    let instance = <DirectHandle<WasmInstanceObject>>::from_handle(cast::<
        WasmInstanceObject,
        Object,
        _,
        Handle_2<WasmInstanceObject>,
    >(maybe_instance));
    instance
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunSeparatedTest {
    pub base: WasmUninitializedTestBase,
}

rt::derives!(WasmSharedEngineTestRunSeparatedTest, base: WasmUninitializedTestBase);

impl WasmSharedEngineTestRunSeparatedTest {
    pub unsafe fn test_body(&self) {
        {
            rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
            let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
            let buffer = build_return_constant_module(isolate.zone(), 23);
            let instance = isolate.compile_and_instantiate(buffer);
            check_eq!(23, isolate.run(instance), c"23 == isolate.Run(instance)");
        }
        rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
        let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
        let buffer = build_return_constant_module(isolate.zone(), 42);
        let instance = isolate.compile_and_instantiate(buffer);
        check_eq!(42, isolate.run(instance), c"42 == isolate.Run(instance)");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSharedEngineTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunSeparated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 179)).0), get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 179), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 179), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSharedEngineTestRunSeparatedTest>(TestFactoryImpl::<WasmSharedEngineTestRunSeparatedTest>::new_wasm_shared_engine_test_run_separated_test())).0).release().cast())
    };
}

impl WasmSharedEngineTestRunSeparatedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SHARED_ENGINE_TEST_RUN_SEPARATED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmUninitializedTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSharedEngineTestRunSeparatedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunImportedTest {
    pub base: WasmUninitializedTestBase,
}

rt::derives!(WasmSharedEngineTestRunImportedTest, base: WasmUninitializedTestBase);

impl WasmSharedEngineTestRunImportedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(shared_ptr<NativeModule>, module = <shared_ptr<NativeModule>>::new());
        {
            rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
            let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
            let buffer = build_return_constant_module(isolate.zone(), 23);
            let instance = isolate.compile_and_instantiate(buffer);
            module.assign_move(Ptr::to(&mut rt::scoped(isolate.export_instance(instance)).0));
            check_eq!(23, isolate.run(instance), c"23 == isolate.Run(instance)");
        }
        rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
        let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
        let instance = isolate.import_instance(shared_ptr::new_copy(module));
        check_eq!(23, isolate.run(instance), c"23 == isolate.Run(instance)");
    }
}

pub static WASM_SHARED_ENGINE_TEST_RUN_IMPORTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_shared_engine_test_run_imported_test_test_info() {
    *WASM_SHARED_ENGINE_TEST_RUN_IMPORTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSharedEngineTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunImported".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 198)).0), get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 198), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 198), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSharedEngineTestRunImportedTest>(TestFactoryImpl::<WasmSharedEngineTestRunImportedTest>::new_wasm_shared_engine_test_run_imported_test())).0).release().cast())
    };
}

impl WasmSharedEngineTestRunImportedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_SHARED_ENGINE_TEST_RUN_IMPORTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmUninitializedTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSharedEngineTestRunImportedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedBuildingSyncTest {
    pub base: WasmUninitializedTestBase,
}

rt::derives!(WasmSharedEngineTestRunThreadedBuildingSyncTest, base: WasmUninitializedTestBase);

impl WasmSharedEngineTestRunThreadedBuildingSyncTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            thread1 = ThreadWithNewIsolate::construct(Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut NewIsolateScope>>(rt::function!(
                    |isolate: Ptr<NewIsolateScope>| {
                        let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
                        let buffer = build_return_constant_module(isolate.zone(), 23);
                        let instance = isolate.compile_and_instantiate(buffer);
                        check_eq!(23, isolate.run(instance), c"23 == isolate->Run(instance)");
                    }
                ))
                .0
            ))
        );
        rt::object!(
            thread2 = ThreadWithNewIsolate::construct(Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut NewIsolateScope>>(rt::function!(
                    |isolate: Ptr<NewIsolateScope>| {
                        let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
                        let buffer = build_return_constant_module(isolate.zone(), 42);
                        let instance = isolate.compile_and_instantiate(buffer);
                        check_eq!(42, isolate.run(instance), c"42 == isolate->Run(instance)");
                    }
                ))
                .0
            ))
        );
        check!(thread1.start(), c"thread1.Start()");
        check!(thread2.start(), c"thread2.Start()");
        thread1.join();
        thread2.join();
    }
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_SYNC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_shared_engine_test_run_threaded_building_sync_test_test_info() {
    *WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_SYNC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSharedEngineTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunThreadedBuildingSync".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 217)).0), get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 217), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 217), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSharedEngineTestRunThreadedBuildingSyncTest>(TestFactoryImpl::<WasmSharedEngineTestRunThreadedBuildingSyncTest>::new_wasm_shared_engine_test_run_threaded_building_sync_test())).0).release().cast())
    };
}

impl WasmSharedEngineTestRunThreadedBuildingSyncTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_SYNC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmUninitializedTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSharedEngineTestRunThreadedBuildingSyncTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedBuildingAsyncTest {
    pub base: WasmUninitializedTestBase,
}

rt::derives!(WasmSharedEngineTestRunThreadedBuildingAsyncTest, base: WasmUninitializedTestBase);

impl WasmSharedEngineTestRunThreadedBuildingAsyncTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            thread1 = ThreadWithNewIsolate::construct(Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut NewIsolateScope>>(rt::function!(
                    |isolate: Ptr<NewIsolateScope>| {
                        let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
                        let buffer = build_return_constant_module(isolate.zone(), 23);
                        let instance = compile_and_instantiate_async(isolate, buffer);
                        check_eq!(23, isolate.run(instance), c"23 == isolate->Run(instance)");
                    }
                ))
                .0
            ))
        );
        rt::object!(
            thread2 = ThreadWithNewIsolate::construct(Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut NewIsolateScope>>(rt::function!(
                    |isolate: Ptr<NewIsolateScope>| {
                        let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
                        let buffer = build_return_constant_module(isolate.zone(), 42);
                        let instance = compile_and_instantiate_async(isolate, buffer);
                        check_eq!(42, isolate.run(instance), c"42 == isolate->Run(instance)");
                    }
                ))
                .0
            ))
        );
        check!(thread1.start(), c"thread1.Start()");
        check!(thread2.start(), c"thread2.Start()");
        thread1.join();
        thread2.join();
    }
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_ASYNC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_shared_engine_test_run_threaded_building_async_test_test_info() {
    *WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_ASYNC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSharedEngineTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunThreadedBuildingAsync".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 238)).0), get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 238), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 238), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSharedEngineTestRunThreadedBuildingAsyncTest>(TestFactoryImpl::<WasmSharedEngineTestRunThreadedBuildingAsyncTest>::new_wasm_shared_engine_test_run_threaded_building_async_test())).0).release().cast())
    };
}

impl WasmSharedEngineTestRunThreadedBuildingAsyncTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SHARED_ENGINE_TEST_RUN_THREADED_BUILDING_ASYNC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmUninitializedTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSharedEngineTestRunThreadedBuildingAsyncTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedExecutionTest {
    pub base: WasmUninitializedTestBase,
}

rt::derives!(WasmSharedEngineTestRunThreadedExecutionTest, base: WasmUninitializedTestBase);

impl WasmSharedEngineTestRunThreadedExecutionTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(shared_ptr<NativeModule>, module = <shared_ptr<NativeModule>>::new());
        {
            rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
            let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
            let buffer = build_return_constant_module(isolate.zone(), 23);
            let instance = isolate.compile_and_instantiate(buffer);
            module.assign_move(Ptr::to(&mut rt::scoped(isolate.export_instance(instance)).0));
        }
        rt::local!(thread1, ThreadWithNewIsolate);
        {
            rt::object!(
                function<*const __policy_storage, *mut NewIsolateScope>,
                t = function::<*const __policy_storage, *mut NewIsolateScope>::construct_from_test_body_closure::<
                    WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
                >(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure {
                    module: shared_ptr::new_copy(module)
                })
            );
            thread1.construct(t);
        }
        let _thread1 = rt::guard(thread1);
        rt::local!(thread2, ThreadWithNewIsolate);
        {
            rt::object!(
                function<*const __policy_storage, *mut NewIsolateScope>,
                t = function::<*const __policy_storage, *mut NewIsolateScope>::construct_from_test_body_closure::<
                    WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
                >(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 {
                    module: shared_ptr::new_copy(module)
                })
            );
            thread2.construct(t);
        }
        let _thread2 = rt::guard(thread2);
        check!(thread1.start(), c"thread1.Start()");
        check!(thread2.start(), c"thread2.Start()");
        thread1.join();
        thread2.join();
    }
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_EXECUTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_shared_engine_test_run_threaded_execution_test_test_info() {
    *WASM_SHARED_ENGINE_TEST_RUN_THREADED_EXECUTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSharedEngineTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunThreadedExecution".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 259)).0), get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 259), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 259), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSharedEngineTestRunThreadedExecutionTest>(TestFactoryImpl::<WasmSharedEngineTestRunThreadedExecutionTest>::new_wasm_shared_engine_test_run_threaded_execution_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure {
    pub module: shared_ptr<NativeModule>,
}

impl WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { module: shared_ptr::new_move(other.module.p()) } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { module: shared_ptr::new_copy(other.module) } }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<NewIsolateScope>) {
        let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
        let instance = isolate.import_instance(shared_ptr::new_copy(self.module));
        check_eq!(23, isolate.run(instance), c"23 == isolate->Run(instance)");
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.module.destroy(); }
}

impl rt::Destroy for WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure) {
        WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 {
    pub module: shared_ptr<NativeModule>,
}

impl WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { module: shared_ptr::new_move(other.module.p()) } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { module: shared_ptr::new_copy(other.module) } }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<NewIsolateScope>) {
        let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
        let instance = isolate.import_instance(shared_ptr::new_copy(self.module));
        check_eq!(23, isolate.run(instance), c"23 == isolate->Run(instance)");
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.module.destroy(); }
}

impl rt::Destroy for WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2) {
        WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2::destroy(&*this)
    }
}

impl WasmSharedEngineTestRunThreadedExecutionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SHARED_ENGINE_TEST_RUN_THREADED_EXECUTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmUninitializedTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSharedEngineTestRunThreadedExecutionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

rt::forward!(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure as NewWithZone<Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>, false, (), (), (), false>: new(other: Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>) -> Self = Self::new_copy);
rt::forward!(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 as NewWithZone<Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>, false, (), (), (), false>: new(other: Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>) -> Self = Self::new_copy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedTierUpTest {
    pub base: WasmUninitializedTestBase,
}

rt::derives!(WasmSharedEngineTestRunThreadedTierUpTest, base: WasmUninitializedTestBase);

impl WasmSharedEngineTestRunThreadedTierUpTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(shared_ptr<NativeModule>, module = <shared_ptr<NativeModule>>::new());
        {
            rt::scoped!(NewIsolateScope, isolate = NewIsolateScope::new());
            let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
            let buffer = build_return_constant_module(isolate.zone(), 23);
            let instance = isolate.compile_and_instantiate(buffer);
            module.assign_move(Ptr::to(&mut rt::scoped(isolate.export_instance(instance)).0));
        }
        let number_of_threads: i32 = 5;
        rt::object!(threads = list::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::construct());
        for _ in 0..number_of_threads {
            threads.emplace_back(Ptr::to(
                &mut rt::scoped(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure {
                    module: shared_ptr::new_copy(module),
                })
                .0,
            ));
        }
        threads.emplace_back(Ptr::to(
            &mut rt::scoped(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 {
                module: shared_ptr::new_copy(module),
            })
            .0,
        ));
        let begin = threads.begin_mut();
        let end = threads.end_mut();
        while ne(begin, end) {
            let thread = begin.deref();
            check!(thread.start(), c"thread.Start()");
            begin.inc();
        }
        let begin_2 = threads.begin_mut();
        let end_2 = threads.end_mut();
        while ne(begin_2, end_2) {
            let thread = begin_2.deref();
            thread.join();
            begin_2.inc();
        }
    }
}

pub static WASM_SHARED_ENGINE_TEST_RUN_THREADED_TIER_UP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_shared_engine_test_run_threaded_tier_up_test_test_info() {
    *WASM_SHARED_ENGINE_TEST_RUN_THREADED_TIER_UP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSharedEngineTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunThreadedTierUp".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 285)).0), get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 285), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".p(), 285), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSharedEngineTestRunThreadedTierUpTest>(TestFactoryImpl::<WasmSharedEngineTestRunThreadedTierUpTest>::new_wasm_shared_engine_test_run_threaded_tier_up_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure {
    pub module: shared_ptr<NativeModule>,
}

impl WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { module: shared_ptr::new_move(other.module.p()) } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { module: shared_ptr::new_copy(other.module) } }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<NewIsolateScope>) {
        let number_of_iterations: i32 = 100;
        let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
        let instance = isolate.import_instance(shared_ptr::new_copy(self.module));
        for _ in 0..number_of_iterations {
            check_eq!(23, isolate.run(instance), c"23 == isolate->Run(instance)");
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.module.destroy(); }
}

impl rt::Destroy for WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure) {
        WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 {
    pub module: shared_ptr<NativeModule>,
}

impl WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { module: shared_ptr::new_move(other.module.p()) } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { module: shared_ptr::new_copy(other.module) } }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<NewIsolateScope>) {
        let _scope = rt::scoped(handles::HandleScope::new(isolate.isolate()));
        let instance = isolate.import_instance(shared_ptr::new_copy(self.module));
        let mut detected = WasmDetectedFeatures::new();
        WasmCompilationUnit::compile_wasm_function(
            self.module.get(),
            detected.p(),
            self.module.module().functions.index(0),
            ExecutionTier::Turbofan,
        );
        check_eq!(23, isolate.run(instance), c"23 == isolate->Run(instance)");
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.module.destroy(); }
}

impl rt::Destroy for WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2) {
        WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2::destroy(&*this)
    }
}

impl WasmSharedEngineTestRunThreadedTierUpTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SHARED_ENGINE_TEST_RUN_THREADED_TIER_UP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmUninitializedTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSharedEngineTestRunThreadedTierUpTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure as NewMove: new_move(other: Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>) -> Self = Self::new_move);
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure as NewWithZone<Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>, false, (), (), (), false>: new(other: Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>) -> Self = Self::new_copy);
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 as NewMove: new_move(other: Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>) -> Self = Self::new_move);
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 as NewWithZone<Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>, false, (), (), (), false>: new(other: Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>) -> Self = Self::new_copy);

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-runner.h

use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::src::base::logging::{check, check_not_null};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::execution::isolate;
use crate::src::heap::heap::Heap;
use crate::src::sandbox::hardware_support::hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox;
use crate::src::trap_handler::handler_outside::G_CAN_ENABLE_TRAP_HANDLER;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunner0, CommonWasmRunner2, CommonWasmRunner3, CommonWasmRunner4, CreateSig,
    CreateSig_2, CreateSig_3, CreateSig_4, CreateSig_5, ManuallyImportedJSFunction, TestExecutionTier, WasmRunnerBase,
};
use crate::test_::unittests::test_utils::{
    CountersMode, InternalTestWithIsolate, TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin,
    WithIsolateScopeMixin,
};
use crate::test_::unittests::wasm::c_wasm_entry_unittest::Destroy;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapHandlerInitializer {
    pub _empty: u8,
}

impl WasmTrapHandlerInitializer {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        // SandboxHardwareSupport::initialize_before_thread_creation() has already run
        // in main(); enable the trap handler once per process before any call to
        // is_trap_handler_enabled() (such as during Isolate::New).
        if hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox()
            && __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
                G_CAN_ENABLE_TRAP_HANDLER.p() as *const __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
                MEMORY_ORDER_RELAXED,
            )
        {
            let use_default_trap_handler = true;
            check!(
                V8::enable_web_assembly_trap_handler(use_default_trap_handler),
                c"v8::V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler)"
            );
        }
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithWasmTrapHandlerMixin<TMixin> {
    pub base: TMixin,
}

impl WithWasmTrapHandlerMixin<TestWithHeapInternalsAndContext> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

pub type WasmUninitializedTestBase = WithWasmTrapHandlerMixin<TestWithPlatform>;

impl WasmUninitializedTestBase {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_PLATFORM_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }
}

impl WithWasmTrapHandlerMixin<InternalTestWithIsolate> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_ISOLATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithWasmTrapHandlerMixinVtable<TMixin> {
    pub destroy: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub delete: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub setup: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<WithWasmTrapHandlerMixinVtable<TestWithHeapInternalsAndContext>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithWasmTrapHandlerMixinVtable::<TestWithHeapInternalsAndContext> {
        destroy: WithWasmTrapHandlerMixin::<TestWithHeapInternalsAndContext>::destroy,
        delete: |p0| unsafe {
            WithWasmTrapHandlerMixin::<TestWithHeapInternalsAndContext>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WasmUninitializedTestBaseVtable = WithWasmTrapHandlerMixinVtable<TestWithPlatform>;

pub static WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WasmUninitializedTestBaseVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmUninitializedTestBaseVtable {
        destroy: WasmUninitializedTestBase::destroy,
        delete: |p0| unsafe {
            WasmUninitializedTestBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_ISOLATE_VTABLE: rt::Const<(
    rt::VTable<WithWasmTrapHandlerMixinVtable<InternalTestWithIsolate>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithWasmTrapHandlerMixinVtable::<InternalTestWithIsolate> {
        destroy: WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::destroy,
        delete: |p0| unsafe {
            WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionTestBase {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>,
}

impl WasmExecutionTestBase {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_isolate_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(WASM_EXECUTION_TEST_BASE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WASM_EXECUTION_TEST_BASE_VTABLE);
        while Isolate::in_context(
            WithIsolateMixin::<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>,
            ),
        ) {
            Context::exit(Local::<Context>::arrow(&Isolate::get_current_context(WithIsolateMixin::<
                WasmUninitializedTestBase,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>,
            ))));
        }
        WithIsolateScopeMixin::<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_isolate_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>);
    }

    #[inline]
    pub unsafe fn init_isolate_once() -> *mut isolate::Isolate {
        let isolate = Isolate::get_current();
        check_not_null!(isolate, c"(isolate) != nullptr");
        if !Isolate::in_context(isolate) {
            Context::enter(Local::<Context>::arrow(&Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            )));
        }
        isolate as *mut isolate::Isolate
    }

    #[inline]
    pub unsafe fn current_i_isolate() -> *mut isolate::Isolate { Isolate::get_current() as *mut isolate::Isolate }

    #[inline]
    pub unsafe fn current_isolate() -> *mut Isolate { Isolate::get_current() }

    #[inline]
    pub unsafe fn current_heap() -> *mut Heap { isolate::Isolate::heap_mut(Self::current_i_isolate()) }

    #[inline]
    pub unsafe fn random_number_generator() -> *mut RandomNumberGenerator {
        isolate::Isolate::random_number_generator(Self::init_isolate_once())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionTestBaseVtable {
    pub destroy: unsafe fn(*mut WasmExecutionTestBase),
    pub delete: unsafe fn(*mut WasmExecutionTestBase),
    pub set_up: unsafe fn(*mut WasmExecutionTestBase),
    pub tear_down: unsafe fn(*mut WasmExecutionTestBase),
    pub test_body: unsafe fn(*mut WasmExecutionTestBase),
    pub setup: unsafe fn(*mut WasmExecutionTestBase) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_EXECUTION_TEST_BASE_VTABLE: rt::Const<(rt::VTable<WasmExecutionTestBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmExecutionTestBaseVtable {
            destroy: WasmExecutionTestBase::destroy,
            delete: |p0| unsafe {
                WasmExecutionTestBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[inline]
pub unsafe fn compile_run(source: *const i8) -> Local<Value> {
    WasmExecutionTestBase::init_isolate_once();
    let isolate = Isolate::get_current();
    let context = Isolate::get_current_context(isolate);
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    let mut result = Local::<Value>::new();
    if MaybeLocal::<Value>::to_local(&Script::run(Local::<Script>::arrow(&raw const script), context), &raw mut result)
    {
        return result;
    }
    Local::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2> {
    pub base: CommonWasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes1, ParamTypes2)>,
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy>
    WasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonWasmRunner4::<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>::destroy(
            this as *mut CommonWasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
        );
    }

    /// If the caller does not provide an isolate, use the current test isolate.
    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    {
        CommonWasmRunner4::<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>::construct(
            this as *mut CommonWasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner3<ReturnType, ParamTypes0, ParamTypes2> {
    pub base: CommonWasmRunner3<ReturnType, ParamTypes0, ParamTypes2>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes2)>,
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> WasmRunner3<ReturnType, ParamTypes0, ParamTypes2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonWasmRunner3::<ReturnType, ParamTypes0, ParamTypes2>::destroy(
            this as *mut CommonWasmRunner3<ReturnType, ParamTypes0, ParamTypes2>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>,
    {
        CommonWasmRunner3::<ReturnType, ParamTypes0, ParamTypes2>::construct(
            this as *mut CommonWasmRunner3<ReturnType, ParamTypes0, ParamTypes2>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner2<ReturnType, ParamTypes0, ParamTypes1> {
    pub base: CommonWasmRunner2<ReturnType, ParamTypes0, ParamTypes1>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes1)>,
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> WasmRunner2<ReturnType, ParamTypes0, ParamTypes1> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonWasmRunner2::<ReturnType, ParamTypes0, ParamTypes1>::destroy(
            this as *mut CommonWasmRunner2<ReturnType, ParamTypes0, ParamTypes1>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>,
    {
        CommonWasmRunner2::<ReturnType, ParamTypes0, ParamTypes1>::construct(
            this as *mut CommonWasmRunner2<ReturnType, ParamTypes0, ParamTypes1>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner<ReturnType, ParamTypes0> {
    pub base: CommonWasmRunner<ReturnType, ParamTypes0>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0)>,
}

impl<ReturnType: Copy, ParamTypes0: Copy> WasmRunner<ReturnType, ParamTypes0> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonWasmRunner::<ReturnType, ParamTypes0>::destroy(this as *mut CommonWasmRunner<ReturnType, ParamTypes0>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig<ReturnType, ParamTypes0>,
    {
        CommonWasmRunner::<ReturnType, ParamTypes0>::construct(
            this as *mut CommonWasmRunner<ReturnType, ParamTypes0>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn construct_mutrtcvoid(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_2: *const [i8; 5],
    ) where
        WasmRunnerBase: CreateSig<ReturnType, ParamTypes0>,
    {
        CommonWasmRunner::<ReturnType, ParamTypes0>::construct(
            this as *mut CommonWasmRunner<ReturnType, ParamTypes0>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_2 as *const i8,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner0<ReturnType> {
    pub base: CommonWasmRunner0<ReturnType>,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl<ReturnType: Copy> WasmRunner0<ReturnType> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonWasmRunner0::<ReturnType>::destroy(this as *mut CommonWasmRunner0<ReturnType>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_4<ReturnType>,
    {
        CommonWasmRunner0::<ReturnType>::construct(
            this as *mut CommonWasmRunner0<ReturnType>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn construct_mutrtcvoid(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_2: *const [i8; 5],
    ) where
        WasmRunnerBase: CreateSig_4<ReturnType>,
    {
        CommonWasmRunner0::<ReturnType>::construct(
            this as *mut CommonWasmRunner0<ReturnType>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_2 as *const i8,
        );
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy> Destroy
    for WasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        WasmRunner4::<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>::destroy(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> Destroy
    for WasmRunner2<ReturnType, ParamTypes0, ParamTypes1>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmRunner2::<ReturnType, ParamTypes0, ParamTypes1>::destroy(this) }
}

impl<ReturnType: Copy, ParamTypes0: Copy> Destroy for WasmRunner<ReturnType, ParamTypes0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmRunner::<ReturnType, ParamTypes0>::destroy(this) }
}

impl<ReturnType: Copy> WasmRunner<ReturnType, ReturnType> {
    #[inline]
    pub unsafe fn construct_manually_imported_js_function(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut ManuallyImportedJSFunction,
    ) where
        WasmRunnerBase: CreateSig<ReturnType, ReturnType>,
    {
        CommonWasmRunner::<ReturnType, ReturnType>::construct(
            this as *mut CommonWasmRunner<ReturnType, ReturnType>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            *args,
            c"main".as_ptr(),
        );
    }

    /// If an isolate is provided, use that.
    #[inline]
    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut isolate::Isolate, args: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig<ReturnType, ReturnType>,
    {
        CommonWasmRunner::<ReturnType, ReturnType>::construct(
            this as *mut CommonWasmRunner<ReturnType, ReturnType>,
            isolate,
            args,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner0<()> {
    #[inline]
    pub unsafe fn construct_manually_imported_js_function(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut ManuallyImportedJSFunction,
    ) {
        CommonWasmRunner0::<()>::construct(
            this as *mut CommonWasmRunner0<()>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            *args,
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner0<u32> {
    #[inline]
    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut isolate::Isolate, args: TestExecutionTier) {
        CommonWasmRunner0::<u32>::construct(
            this as *mut CommonWasmRunner0<u32>,
            isolate,
            args,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl<ReturnType: Copy> rt::Destroy for WasmRunner4<ReturnType, ReturnType, ReturnType, ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner4<ReturnType, ReturnType, ReturnType, ReturnType>) {
        WasmRunner4::<ReturnType, ReturnType, ReturnType, ReturnType>::destroy(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> rt::Destroy
    for WasmRunner3<ReturnType, ParamTypes0, ParamTypes2>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner3<ReturnType, ParamTypes0, ParamTypes2>) {
        WasmRunner3::<ReturnType, ParamTypes0, ParamTypes2>::destroy(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> rt::Destroy
    for WasmRunner2<ReturnType, ParamTypes0, ParamTypes1>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner2<ReturnType, ParamTypes0, ParamTypes1>) {
        WasmRunner2::<ReturnType, ParamTypes0, ParamTypes1>::destroy(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> rt::Destroy for WasmRunner<ReturnType, ParamTypes0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner<ReturnType, ParamTypes0>) {
        WasmRunner::<ReturnType, ParamTypes0>::destroy(this)
    }
}

impl<ReturnType: Copy> rt::Destroy for WasmRunner0<ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner0<ReturnType>) { WasmRunner0::<ReturnType>::destroy(this) }
}

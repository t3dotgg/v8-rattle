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
use crate::lib::atomic::{AtomicBaseBool, MEMORY_ORDER_RELAXED};
use crate::src::base::logging::{check, check_not_null};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::execution::isolate;
use crate::src::heap::heap::Heap;
use crate::src::sandbox::hardware_support::hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox;
use crate::src::trap_handler::handler_outside::G_CAN_ENABLE_TRAP_HANDLER;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunner_2, CommonWasmRunner_3, CommonWasmRunner_4, CommonWasmRunner_5, CreateSig,
    CreateSig_2, CreateSig_3, CreateSig_4, CreateSig_5, ManuallyImportedJSFunction, TestExecutionTier, WasmRunnerBase,
};
use crate::test_::unittests::heap::heap_utils::WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithDefaultPlatformMixinVtable, WithInternalIsolateMixin,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateMixinWasmUninitializedTestBase,
    WithIsolateScopeMixinVtable,
};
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
            && AtomicBaseBool::load(G_CAN_ENABLE_TRAP_HANDLER.p() as *const AtomicBaseBool, MEMORY_ORDER_RELAXED)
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

impl
    WithWasmTrapHandlerMixin<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

impl WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

pub type WithWasmTrapHandlerMixinTestWithIsolate = WithWasmTrapHandlerMixin<
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

impl WithWasmTrapHandlerMixinTestWithIsolate {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_ISOLATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithWasmTrapHandlerMixin_2<TMixin> {
    pub destroy: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub delete: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub setup: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE: rt::Const<(rt::VTable<WithWasmTrapHandlerMixin_2<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithWasmTrapHandlerMixin_2::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>> { destroy: WithWasmTrapHandlerMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy, delete: |p0| unsafe {
        WithWasmTrapHandlerMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithWasmTrapHandlerMixin_2<WithDefaultPlatformMixinVtable<Test>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithWasmTrapHandlerMixin_2::<WithDefaultPlatformMixinVtable<Test>> {
        destroy: WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy,
        delete: |p0| unsafe {
            WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithWasmTrapHandlerMixinVtable = WithWasmTrapHandlerMixin_2<
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

pub static WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_ISOLATE_VTABLE: rt::Const<(
    rt::VTable<WithWasmTrapHandlerMixinVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithWasmTrapHandlerMixinVtable {
        destroy: WithWasmTrapHandlerMixinTestWithIsolate::destroy,
        delete: |p0| unsafe {
            WithWasmTrapHandlerMixinTestWithIsolate::destroy(p0);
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
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinWasmUninitializedTestBase>,
}

impl WasmExecutionTestBase {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinWasmUninitializedTestBase>::construct(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinWasmUninitializedTestBase>,
        );
        *(this as *mut *const rt::Table) = &raw const WASM_EXECUTION_TEST_BASE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WASM_EXECUTION_TEST_BASE_VTABLE.0.0.slots as *const rt::Table;
        while Isolate::in_context(WithIsolateMixinWasmUninitializedTestBase::v8_isolate(
            this as *const WithIsolateMixinWasmUninitializedTestBase,
        )) {
            Context::exit(Local::<Context>::arrow(&Isolate::get_current_context(
                WithIsolateMixinWasmUninitializedTestBase::v8_isolate(
                    this as *const WithIsolateMixinWasmUninitializedTestBase,
                ),
            )));
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinWasmUninitializedTestBase>::destroy(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinWasmUninitializedTestBase>,
        );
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
    pub unsafe fn current_heap() -> *mut Heap { isolate::Isolate::heap(Self::current_i_isolate()) }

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
pub struct WasmRunner_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2> {
    pub base: CommonWasmRunner_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes1, ParamTypes2)>,
}

pub type WasmRunnerF64F64F64 = WasmRunner_5<f64, f64, f64, f64>;

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy>
    WasmRunner_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonWasmRunner_5::<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>::destroy(
            this as *mut CommonWasmRunner_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
        );
    }

    /// If the caller does not provide an isolate, use the current test isolate.
    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    {
        CommonWasmRunner_5::<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>::construct(
            this as *mut CommonWasmRunner_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_4<ReturnType, ParamTypes0, ParamTypes2> {
    pub base: CommonWasmRunner_4<ReturnType, ParamTypes0, ParamTypes2>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes2)>,
}

pub type WasmRunnerF64I32 = WasmRunner_4<f64, f64, i32>;

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> WasmRunner_4<ReturnType, ParamTypes0, ParamTypes2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonWasmRunner_4::<ReturnType, ParamTypes0, ParamTypes2>::destroy(
            this as *mut CommonWasmRunner_4<ReturnType, ParamTypes0, ParamTypes2>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>,
    {
        CommonWasmRunner_4::<ReturnType, ParamTypes0, ParamTypes2>::construct(
            this as *mut CommonWasmRunner_4<ReturnType, ParamTypes0, ParamTypes2>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_3<ReturnType, ParamTypes0, ParamTypes1> {
    pub base: CommonWasmRunner_2<ReturnType, ParamTypes0, ParamTypes1>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes1)>,
}

pub type WasmRunnerF64F64 = WasmRunner_3<f64, f64, f64>;

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> WasmRunner_3<ReturnType, ParamTypes0, ParamTypes1> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonWasmRunner_2::<ReturnType, ParamTypes0, ParamTypes1>::destroy(
            this as *mut CommonWasmRunner_2<ReturnType, ParamTypes0, ParamTypes1>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>,
    {
        CommonWasmRunner_2::<ReturnType, ParamTypes0, ParamTypes1>::construct(
            this as *mut CommonWasmRunner_2<ReturnType, ParamTypes0, ParamTypes1>,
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
        args_3: *const [i8; 5],
    ) where
        WasmRunnerBase: CreateSig<ReturnType, ParamTypes0>,
    {
        CommonWasmRunner::<ReturnType, ParamTypes0>::construct(
            this as *mut CommonWasmRunner<ReturnType, ParamTypes0>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

pub type WasmRunnerI32F64 = WasmRunner_5<f64, i32, isize, f32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_2<ReturnType> {
    pub base: CommonWasmRunner_3<ReturnType>,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl<ReturnType: Copy> WasmRunner_2<ReturnType> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CommonWasmRunner_3::<ReturnType>::destroy(this as *mut CommonWasmRunner_3<ReturnType>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_4<ReturnType>,
    {
        CommonWasmRunner_3::<ReturnType>::construct(
            this as *mut CommonWasmRunner_3<ReturnType>,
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
        args_3: *const [i8; 5],
    ) where
        WasmRunnerBase: CreateSig_4<ReturnType>,
    {
        CommonWasmRunner_3::<ReturnType>::construct(
            this as *mut CommonWasmRunner_3<ReturnType>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

pub type WasmRunnerF32F32F32 = WasmRunner_5<f32, f32, f32, f32>;

pub type WasmRunnerF32I32 = WasmRunner_4<f32, f32, i32>;

pub type WasmRunnerF32F32 = WasmRunner_3<f32, f32, f32>;

pub type WasmRunnerI32F32 = WasmRunner_3<f32, i32, i32>;

pub type WasmRunnerF64F64I32 = WasmRunner_4<i32, f64, f64>;

pub type WasmRunnerF64I32_2 = WasmRunner_3<i32, f64, f64>;

pub type WasmRunnerF32F32I32 = WasmRunner_4<i32, f32, f32>;

pub type WasmRunnerF32I32_2 = WasmRunner_3<i32, f32, f32>;

pub type WasmRunnerI32I32I32 = WasmRunner_5<i32, i32, i32, i32>;

pub type WasmRunnerI32I32I32_2 = WasmRunner_4<i32, i32, i32>;

pub type WasmRunnerI32I32Isize = WasmRunner_4<i32, i32, isize>;

pub type WasmRunnerI32I32 = WasmRunner_3<i32, i32, i32>;

pub type WasmRunnerI32I32_2 = WasmRunner_3<i32, i32, isize>;

pub type WasmRunnerIsizeI32 = WasmRunner_3<i32, isize, isize>;

pub type WasmRunnerI16I32 = WasmRunner_3<i32, i16, i32>;

pub type WasmRunnerI16I16 = WasmRunner_3<i32, i16, i16>;

pub type WasmRunnerI8I16 = WasmRunner_3<i32, i8, i16>;

pub type WasmRunnerI8I8I32 = WasmRunner_4<i32, i8, i32>;

pub type WasmRunnerI8I8 = WasmRunner_3<i32, i8, i8>;

pub type WasmRunnerU8U8 = WasmRunner_3<i32, u8, u8>;

pub type WasmRunnerU8U16 = WasmRunner_3<i32, u8, u16>;

pub type WasmRunnerU32I32 = WasmRunner_3<i32, u32, u32>;

pub type WasmRunnerU16U32 = WasmRunner_3<i32, u16, u32>;

pub type WasmRunnerU16U16 = WasmRunner_3<i32, u16, u16>;

pub type WasmRunnerI32Isize = WasmRunner_4<isize, i32, i32>;

pub type WasmRunnerIsizeIsizeIsize = WasmRunner_5<isize, isize, isize, isize>;

pub type WasmRunnerIsizeIsizeIsize_2 = WasmRunner_4<isize, isize, isize>;

pub type WasmRunnerIsizeIsize = WasmRunner_3<isize, isize, isize>;

pub type WasmRunnerU32U32U32 = WasmRunner_4<u32, u32, u32>;

pub type WasmRunnerU32U32 = WasmRunner_3<u32, u32, u32>;

pub type WasmRunnerUsizeU32 = WasmRunner_3<u32, usize, usize>;

pub type WasmRunnerUsizeUsize = WasmRunner_3<usize, usize, usize>;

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

impl WasmRunner_2<()> {
    #[inline]
    pub unsafe fn construct_manually_imported_js_function(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut ManuallyImportedJSFunction,
    ) {
        CommonWasmRunner_3::<()>::construct(
            this as *mut CommonWasmRunner_3<()>,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            *args,
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_2<u32> {
    #[inline]
    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut isolate::Isolate, args: TestExecutionTier) {
        CommonWasmRunner_3::<u32>::construct(
            this as *mut CommonWasmRunner_3<u32>,
            isolate,
            args,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl<ReturnType: Copy> rt::Destroy for WasmRunner_5<ReturnType, ReturnType, ReturnType, ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_5<ReturnType, ReturnType, ReturnType, ReturnType>) {
        WasmRunner_5::<ReturnType, ReturnType, ReturnType, ReturnType>::destroy(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> rt::Destroy
    for WasmRunner_4<ReturnType, ParamTypes0, ParamTypes2>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_4<ReturnType, ParamTypes0, ParamTypes2>) {
        WasmRunner_4::<ReturnType, ParamTypes0, ParamTypes2>::destroy(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> rt::Destroy
    for WasmRunner_3<ReturnType, ParamTypes0, ParamTypes1>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_3<ReturnType, ParamTypes0, ParamTypes1>) {
        WasmRunner_3::<ReturnType, ParamTypes0, ParamTypes1>::destroy(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> rt::Destroy for WasmRunner<ReturnType, ParamTypes0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner<ReturnType, ParamTypes0>) {
        WasmRunner::<ReturnType, ParamTypes0>::destroy(this)
    }
}

impl<ReturnType: Copy> rt::Destroy for WasmRunner_2<ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_2<ReturnType>) { WasmRunner_2::<ReturnType>::destroy(this) }
}

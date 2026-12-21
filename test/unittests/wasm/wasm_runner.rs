// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-runner.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_initialization::V8;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::lib::atomic::{AtomicBaseFalse, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::src::base::logging::{check, check_not_null};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::execution::isolate::Isolate;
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
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::{Place as _, Ptr, Text as _};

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
            && AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
                &*G_CAN_ENABLE_TRAP_HANDLER.p(),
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

rt::derives!([TMixin: Copy] WithWasmTrapHandlerMixin<TMixin>, base: TMixin);

impl WithWasmTrapHandlerMixin<TestWithHeapInternalsAndContext> {
    #[inline]
    pub unsafe fn construct(&self) {
        _ = WasmTrapHandlerInitializer::new();
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_HEAP_INTERNALS_AND_CONTEXT_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

pub type WasmUninitializedTestBase = WithWasmTrapHandlerMixin<TestWithPlatform>;

impl WasmUninitializedTestBase {
    #[inline]
    pub unsafe fn construct(&self) {
        _ = WasmTrapHandlerInitializer::new();
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_PLATFORM_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

impl WithWasmTrapHandlerMixin<InternalTestWithIsolate> {
    #[inline]
    pub unsafe fn construct(&self) {
        _ = WasmTrapHandlerInitializer::new();
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_ISOLATE_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: WithWasmTrapHandlerMixinVtable::<TestWithHeapInternalsAndContext> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub type WasmUninitializedTestBaseVtable = WithWasmTrapHandlerMixinVtable<TestWithPlatform>;

pub static WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WasmUninitializedTestBaseVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmUninitializedTestBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_WASM_TRAP_HANDLER_MIXIN_TEST_WITH_ISOLATE_VTABLE: rt::Const<(
    rt::VTable<WithWasmTrapHandlerMixinVtable<InternalTestWithIsolate>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithWasmTrapHandlerMixinVtable::<InternalTestWithIsolate> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionTestBase {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(WasmExecutionTestBase, base: WithIsolateScopeMixin<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>);

impl WasmExecutionTestBase {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>::construct_wasm_uninitialized_test_base_with_isolate_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_EXECUTION_TEST_BASE_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_EXECUTION_TEST_BASE_VTABLE));
        while self.v8_isolate().in_context() {
            self.v8_isolate().get_current_context().exit();
        }
        WithIsolateScopeMixin::<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_isolate_mixin(self);
    }

    #[inline]
    pub unsafe fn init_isolate_once() -> Ptr<Isolate> {
        let isolate = v8_isolate::Isolate::get_current();
        check_not_null!(isolate, c"(isolate) != nullptr");
        if !isolate.in_context() {
            Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            )
            .enter();
        }
        isolate.cast()
    }

    #[inline]
    pub unsafe fn current_i_isolate() -> Ptr<Isolate> { v8_isolate::Isolate::get_current().cast() }

    #[inline]
    pub unsafe fn current_isolate() -> Ptr<v8_isolate::Isolate> { v8_isolate::Isolate::get_current() }

    #[inline]
    pub unsafe fn current_heap() -> Ptr<Heap> { Self::current_i_isolate().heap_mut() }

    #[inline]
    pub unsafe fn random_number_generator() -> Ptr<RandomNumberGenerator> {
        Self::init_isolate_once().random_number_generator()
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
        type_info: ptr::null(),
        slots: WasmExecutionTestBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[inline]
pub unsafe fn compile_run(source: Ptr<i8>) -> Local<Value> {
    WasmExecutionTestBase::init_isolate_once();
    let isolate = v8_isolate::Isolate::get_current();
    let context = isolate.get_current_context();
    let script = Ptr::to(&mut Script::compile(
        context,
        Ptr::to(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)).to_local_checked(),
        Ptr::null(),
    ))
    .to_local_checked();
    let mut result = Local::<Value>::new();
    if script.run(context).to_local(result.p()) {
        return result;
    }
    Local::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2> {
    pub base: CommonWasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    pub _of: PhantomData<(ReturnType, ParamTypes0, ParamTypes1, ParamTypes2)>,
}

rt::derives!([ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy] WasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>, base: CommonWasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>);

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy>
    WasmRunner4<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>
{
    #[inline]
    pub unsafe fn destroy(&self) {
        CommonWasmRunner4::<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>::destroy(self);
    }

    /// If the caller does not provide an isolate, use the current test isolate.
    #[inline]
    pub unsafe fn construct(&self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_5<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    {
        CommonWasmRunner4::<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>::construct(
            self,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            Ptr::null(),
            c"main".p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner3<ReturnType, ParamTypes0, ParamTypes2> {
    pub base: CommonWasmRunner3<ReturnType, ParamTypes0, ParamTypes2>,
    pub _of: PhantomData<(ReturnType, ParamTypes0, ParamTypes2)>,
}

rt::derives!([ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy] WasmRunner3<ReturnType, ParamTypes0, ParamTypes2>, base: CommonWasmRunner3<ReturnType, ParamTypes0, ParamTypes2>);

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> WasmRunner3<ReturnType, ParamTypes0, ParamTypes2> {
    #[inline]
    pub unsafe fn destroy(&self) { CommonWasmRunner3::<ReturnType, ParamTypes0, ParamTypes2>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_3<ReturnType, ParamTypes0, ParamTypes2>,
    {
        CommonWasmRunner3::<ReturnType, ParamTypes0, ParamTypes2>::construct(
            self,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            Ptr::null(),
            c"main".p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner2<ReturnType, ParamTypes0, ParamTypes1> {
    pub base: CommonWasmRunner2<ReturnType, ParamTypes0, ParamTypes1>,
    pub _of: PhantomData<(ReturnType, ParamTypes0, ParamTypes1)>,
}

rt::derives!([ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy] WasmRunner2<ReturnType, ParamTypes0, ParamTypes1>, base: CommonWasmRunner2<ReturnType, ParamTypes0, ParamTypes1>);

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> WasmRunner2<ReturnType, ParamTypes0, ParamTypes1> {
    #[inline]
    pub unsafe fn destroy(&self) { CommonWasmRunner2::<ReturnType, ParamTypes0, ParamTypes1>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_2<ReturnType, ParamTypes0, ParamTypes1>,
    {
        CommonWasmRunner2::<ReturnType, ParamTypes0, ParamTypes1>::construct(
            self,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            Ptr::null(),
            c"main".p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner<ReturnType, ParamTypes0> {
    pub base: CommonWasmRunner<ReturnType, ParamTypes0>,
    pub _of: PhantomData<(ReturnType, ParamTypes0)>,
}

rt::derives!([ReturnType: Copy, ParamTypes0: Copy] WasmRunner<ReturnType, ParamTypes0>, base: CommonWasmRunner<ReturnType, ParamTypes0>);

impl<ReturnType: Copy, ParamTypes0: Copy> WasmRunner<ReturnType, ParamTypes0> {
    #[inline]
    pub unsafe fn destroy(&self) { CommonWasmRunner::<ReturnType, ParamTypes0>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig<ReturnType, ParamTypes0>,
    {
        CommonWasmRunner::<ReturnType, ParamTypes0>::construct(
            self,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            Ptr::null(),
            c"main".p(),
        );
    }

    #[inline]
    pub unsafe fn construct_ptrrtcvoid(
        &self,
        execution_tier: TestExecutionTier,
        args: Ptr<Ptr<rt::c_void>>,
        args_2: Ptr<[i8; 5]>,
    ) where
        WasmRunnerBase: CreateSig<ReturnType, ParamTypes0>,
    {
        CommonWasmRunner::<ReturnType, ParamTypes0>::construct(
            self,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            Ptr::null(),
            args_2.cast(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner0<ReturnType> {
    pub base: CommonWasmRunner0<ReturnType>,
    pub _of: PhantomData<ReturnType>,
}

rt::derives!([ReturnType: Copy] WasmRunner0<ReturnType>, base: CommonWasmRunner0<ReturnType>);

impl<ReturnType: Copy> WasmRunner0<ReturnType> {
    #[inline]
    pub unsafe fn destroy(&self) { CommonWasmRunner0::<ReturnType>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig_4<ReturnType>,
    {
        CommonWasmRunner0::<ReturnType>::construct(
            self,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            Ptr::null(),
            c"main".p(),
        );
    }

    #[inline]
    pub unsafe fn construct_ptrrtcvoid(
        &self,
        execution_tier: TestExecutionTier,
        args: Ptr<Ptr<rt::c_void>>,
        args_2: Ptr<[i8; 5]>,
    ) where
        WasmRunnerBase: CreateSig_4<ReturnType>,
    {
        CommonWasmRunner0::<ReturnType>::construct(
            self,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            Ptr::null(),
            args_2.cast(),
        );
    }
}

impl<ReturnType: Copy> WasmRunner<ReturnType, ReturnType> {
    #[inline]
    pub unsafe fn construct_manually_imported_js_function(
        &self,
        execution_tier: TestExecutionTier,
        args: Ptr<Ptr<ManuallyImportedJSFunction>>,
    ) where
        WasmRunnerBase: CreateSig<ReturnType, ReturnType>,
    {
        CommonWasmRunner::<ReturnType, ReturnType>::construct(
            self,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            *args,
            c"main".p(),
        );
    }

    /// If an isolate is provided, use that.
    #[inline]
    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>, args: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig<ReturnType, ReturnType>,
    {
        CommonWasmRunner::<ReturnType, ReturnType>::construct(self, isolate, args, Ptr::null(), c"main".p());
    }
}

impl WasmRunner0<()> {
    #[inline]
    pub unsafe fn construct_manually_imported_js_function(
        &self,
        execution_tier: TestExecutionTier,
        args: Ptr<Ptr<ManuallyImportedJSFunction>>,
    ) {
        CommonWasmRunner0::<()>::construct(
            self,
            WasmExecutionTestBase::init_isolate_once(),
            execution_tier,
            *args,
            c"main".p(),
        );
    }
}

impl WasmRunner0<u32> {
    #[inline]
    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>, args: TestExecutionTier) {
        CommonWasmRunner0::<u32>::construct(self, isolate, args, Ptr::null(), c"main".p());
    }
}

impl<ReturnType: Copy> rt::Destroy for WasmRunner4<ReturnType, ReturnType, ReturnType, ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner4<ReturnType, ReturnType, ReturnType, ReturnType>) {
        WasmRunner4::<ReturnType, ReturnType, ReturnType, ReturnType>::destroy(&*this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> rt::Destroy
    for WasmRunner3<ReturnType, ParamTypes0, ParamTypes2>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner3<ReturnType, ParamTypes0, ParamTypes2>) {
        WasmRunner3::<ReturnType, ParamTypes0, ParamTypes2>::destroy(&*this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> rt::Destroy
    for WasmRunner2<ReturnType, ParamTypes0, ParamTypes1>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner2<ReturnType, ParamTypes0, ParamTypes1>) {
        WasmRunner2::<ReturnType, ParamTypes0, ParamTypes1>::destroy(&*this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> rt::Destroy for WasmRunner<ReturnType, ParamTypes0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner<ReturnType, ParamTypes0>) {
        WasmRunner::<ReturnType, ParamTypes0>::destroy(&*this)
    }
}

impl<ReturnType: Copy> rt::Destroy for WasmRunner0<ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner0<ReturnType>) { WasmRunner0::<ReturnType>::destroy(&*this) }
}

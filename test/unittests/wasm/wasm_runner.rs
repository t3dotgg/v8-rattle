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
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::__atomic_base_bool_0;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::heap::heap::Heap;
use crate::src::sandbox::hardware_support::HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox;
use crate::src::trap_handler::handler_outside::g_can_enable_trap_handler;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_f32_f32_f32, CommonWasmRunner_f32_f32_f32_f32_f32, CommonWasmRunner_f32_f32_f32_i32,
    CommonWasmRunner_f32_i32_i32, CommonWasmRunner_f64_f64_f64, CommonWasmRunner_f64_f64_f64_f64_f64,
    CommonWasmRunner_f64_f64_f64_i32, CommonWasmRunner_f64_i32_isize_f32_f64, CommonWasmRunner_i32_f32_f32,
    CommonWasmRunner_i32_f32_f32_f32, CommonWasmRunner_i32_f64_f64, CommonWasmRunner_i32_f64_f64_f64,
    CommonWasmRunner_i32_i16_i16, CommonWasmRunner_i32_i16_i32, CommonWasmRunner_i32_i32_i32,
    CommonWasmRunner_i32_i32_i32_i32, CommonWasmRunner_i32_i32_i32_i32_i32, CommonWasmRunner_i32_i32_i32_isize,
    CommonWasmRunner_i32_i32_isize, CommonWasmRunner_i32_i8_i16, CommonWasmRunner_i32_i8_i8,
    CommonWasmRunner_i32_i8_i8_i32, CommonWasmRunner_i32_isize_isize, CommonWasmRunner_i32_u16_u16,
    CommonWasmRunner_i32_u16_u32, CommonWasmRunner_i32_u32_u32, CommonWasmRunner_i32_u8_u16,
    CommonWasmRunner_i32_u8_u8, CommonWasmRunner_isize_i32_i32_i32, CommonWasmRunner_isize_isize_isize,
    CommonWasmRunner_isize_isize_isize_isize, CommonWasmRunner_isize_isize_isize_isize_isize,
    CommonWasmRunner_u32_u32_u32, CommonWasmRunner_u32_u32_u32_u32, CommonWasmRunner_u32_usize_usize,
    CommonWasmRunner_usize_usize_usize, ManuallyImportedJSFunction, TestExecutionTier, wasm_CommonWasmRunner_42a5b,
    wasm_CommonWasmRunner_43501, wasm_CommonWasmRunner_586f5, wasm_CommonWasmRunner_c2ee3, wasm_CommonWasmRunner_ed68f,
};
use crate::test_::unittests::heap::heap_utils::TestWithHeapInternals;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateMixin_WasmUninitializedTestBase, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapHandlerInitializer {
    pub _empty: u8,
}

impl WasmTrapHandlerInitializer {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        // SandboxHardwareSupport::InitializeBeforeThreadCreation() has already run
        // in main(); enable the trap handler once per process before any call to
        // IsTrapHandlerEnabled() (such as during Isolate::New).
        if HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox()
            && __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
                g_can_enable_trap_handler.p() as *const __atomic_base_bool_0,
                memory_order_relaxed,
            )
        {
            let kUseDefaultTrapHandler = true;
            rt::check!(
                V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler),
                V8_Fatal,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithWasmTrapHandlerMixin_vtable<TMixin> {
    pub destroy: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub delete: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub SetUp: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub TearDown: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub TestBody: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>),
    pub Setup: unsafe fn(*mut WithWasmTrapHandlerMixin<TMixin>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext_VTABLE: rt::Const<(
    rt::VTable<WithWasmTrapHandlerMixin_vtable<WithContextMixin<TestWithHeapInternals>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithWasmTrapHandlerMixin_vtable::<WithContextMixin<TestWithHeapInternals>> {
        destroy: WithWasmTrapHandlerMixin::<WithContextMixin<TestWithHeapInternals>>::wasm_dtor_1556d,
        delete: |p0| unsafe {
            WithWasmTrapHandlerMixin::<WithContextMixin<TestWithHeapInternals>>::wasm_dtor_1556d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithWasmTrapHandlerMixin<WithContextMixin<TestWithHeapInternals>> {
    #[inline]
    pub unsafe fn wasm_ctor_b331d(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn wasm_dtor_1556d(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

pub static WasmUninitializedTestBase_VTABLE: rt::Const<(
    rt::VTable<WithWasmTrapHandlerMixin_vtable<WithDefaultPlatformMixin<Test>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithWasmTrapHandlerMixin_vtable::<WithDefaultPlatformMixin<Test>> {
        destroy: WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_dtor_6a151,
        delete: |p0| unsafe {
            WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_dtor_6a151(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>> {
    #[inline]
    pub unsafe fn wasm_ctor_2f5f6(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const WasmUninitializedTestBase_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn wasm_dtor_6a151(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

pub type WithWasmTrapHandlerMixin_TestWithIsolate =
    WithWasmTrapHandlerMixin<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>>;

pub type WithWasmTrapHandlerMixin_TestWithIsolate_vtable =
    WithWasmTrapHandlerMixin_vtable<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>>;

pub static WithWasmTrapHandlerMixin_TestWithIsolate_VTABLE: rt::Const<(
    rt::VTable<WithWasmTrapHandlerMixin_TestWithIsolate_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithWasmTrapHandlerMixin_TestWithIsolate_vtable {
        destroy: WithWasmTrapHandlerMixin_TestWithIsolate::wasm_dtor_0e9ae,
        delete: |p0| unsafe {
            WithWasmTrapHandlerMixin_TestWithIsolate::wasm_dtor_0e9ae(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithWasmTrapHandlerMixin_TestWithIsolate {
    #[inline]
    pub unsafe fn wasm_ctor_d0668(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithWasmTrapHandlerMixin_TestWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn wasm_dtor_0e9ae(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionTestBase {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_WasmUninitializedTestBase>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionTestBase_vtable {
    pub destroy: unsafe fn(*mut WasmExecutionTestBase),
    pub delete: unsafe fn(*mut WasmExecutionTestBase),
    pub SetUp: unsafe fn(*mut WasmExecutionTestBase),
    pub TearDown: unsafe fn(*mut WasmExecutionTestBase),
    pub TestBody: unsafe fn(*mut WasmExecutionTestBase),
    pub Setup: unsafe fn(*mut WasmExecutionTestBase) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmExecutionTestBase_VTABLE: rt::Const<(rt::VTable<WasmExecutionTestBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmExecutionTestBase_vtable {
            destroy: WasmExecutionTestBase::dtor,
            delete: |p0| unsafe {
                WasmExecutionTestBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmExecutionTestBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_WasmUninitializedTestBase>::v8_ctor_1bbac(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_WasmUninitializedTestBase>,
        );
        *(this as *mut *const rt::Table) = &raw const WasmExecutionTestBase_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WasmExecutionTestBase_VTABLE.0.0.slots as *const rt::Table;
        while Isolate::InContext(WithIsolateMixin_WasmUninitializedTestBase::v8_isolate(
            this as *const WithIsolateMixin_WasmUninitializedTestBase,
        )) {
            Context::Exit(Local::<Context>::op_arrow(&Isolate::GetCurrentContext(
                WithIsolateMixin_WasmUninitializedTestBase::v8_isolate(
                    this as *const WithIsolateMixin_WasmUninitializedTestBase,
                ),
            )));
        }
        WithIsolateScopeMixin::<WithIsolateMixin_WasmUninitializedTestBase>::v8_dtor_24e6c(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_WasmUninitializedTestBase>,
        );
    }

    #[inline]
    pub unsafe fn InitIsolateOnce() -> *mut crate::src::execution::isolate::Isolate {
        let isolate = Isolate::GetCurrent();
        rt::check!(!isolate.is_null(), V8_Fatal, c"(isolate) != nullptr");
        if !Isolate::InContext(isolate) {
            Context::Enter(Local::<Context>::op_arrow(&Context::New(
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
        isolate as *mut crate::src::execution::isolate::Isolate
    }

    #[inline]
    pub unsafe fn current_i_isolate() -> *mut crate::src::execution::isolate::Isolate {
        Isolate::GetCurrent() as *mut crate::src::execution::isolate::Isolate
    }

    #[inline]
    pub unsafe fn current_isolate() -> *mut Isolate { Isolate::GetCurrent() }

    #[inline]
    pub unsafe fn current_heap() -> *mut Heap {
        crate::src::execution::isolate::Isolate::heap(Self::current_i_isolate())
    }

    #[inline]
    pub unsafe fn random_number_generator() -> *mut RandomNumberGenerator {
        crate::src::execution::isolate::Isolate::random_number_generator(Self::InitIsolateOnce())
    }
}

#[inline]
pub unsafe fn CompileRun(source: *const i8) -> Local<Value> {
    WasmExecutionTestBase::InitIsolateOnce();
    let isolate = Isolate::GetCurrent();
    let context = Isolate::GetCurrentContext(isolate);
    let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        context,
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    let mut result = Local::<Value>::new();
    if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Script::Run(Local::<Script>::op_arrow(&raw const script), context),
        &raw mut result,
    ) {
        return result;
    }
    Local::<Value>::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_WasmRunner_dda1f<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2> {
    pub base: wasm_CommonWasmRunner_42a5b<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes1, ParamTypes2)>,
}

pub type WasmRunner_f64_f64_f64_f64_f64 = wasm_WasmRunner_dda1f<f64, f64, f64, f64>;

impl<ReturnType: Copy> rt::Destroy for wasm_WasmRunner_dda1f<ReturnType, ReturnType, ReturnType, ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut wasm_WasmRunner_dda1f<ReturnType, ReturnType, ReturnType, ReturnType>) {
        wasm_WasmRunner_dda1f::<ReturnType, ReturnType, ReturnType, ReturnType>::dtor(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy, ParamTypes2: Copy>
    wasm_WasmRunner_dda1f<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>
{
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        wasm_CommonWasmRunner_42a5b::<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>::dtor(
            this as *mut wasm_CommonWasmRunner_42a5b<ReturnType, ParamTypes0, ParamTypes1, ParamTypes2>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_WasmRunner_634cd<ReturnType, ParamTypes0, ParamTypes2> {
    pub base: wasm_CommonWasmRunner_c2ee3<ReturnType, ParamTypes0, ParamTypes2>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes2)>,
}

pub type WasmRunner_f64_f64_f64_i32 = wasm_WasmRunner_634cd<f64, f64, i32>;

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy> rt::Destroy
    for wasm_WasmRunner_634cd<ReturnType, ParamTypes0, ParamTypes2>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut wasm_WasmRunner_634cd<ReturnType, ParamTypes0, ParamTypes2>) {
        wasm_WasmRunner_634cd::<ReturnType, ParamTypes0, ParamTypes2>::dtor(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes2: Copy>
    wasm_WasmRunner_634cd<ReturnType, ParamTypes0, ParamTypes2>
{
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        wasm_CommonWasmRunner_c2ee3::<ReturnType, ParamTypes0, ParamTypes2>::dtor(
            this as *mut wasm_CommonWasmRunner_c2ee3<ReturnType, ParamTypes0, ParamTypes2>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_WasmRunner_74b7d<ReturnType, ParamTypes0, ParamTypes1> {
    pub base: wasm_CommonWasmRunner_586f5<ReturnType, ParamTypes0, ParamTypes1>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0, ParamTypes1)>,
}

pub type WasmRunner_f64_f64_f64 = wasm_WasmRunner_74b7d<f64, f64, f64>;

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy> rt::Destroy
    for wasm_WasmRunner_74b7d<ReturnType, ParamTypes0, ParamTypes1>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut wasm_WasmRunner_74b7d<ReturnType, ParamTypes0, ParamTypes1>) {
        wasm_WasmRunner_74b7d::<ReturnType, ParamTypes0, ParamTypes1>::dtor(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy, ParamTypes1: Copy>
    wasm_WasmRunner_74b7d<ReturnType, ParamTypes0, ParamTypes1>
{
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        wasm_CommonWasmRunner_586f5::<ReturnType, ParamTypes0, ParamTypes1>::dtor(
            this as *mut wasm_CommonWasmRunner_586f5<ReturnType, ParamTypes0, ParamTypes1>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_WasmRunner_97b6d<ReturnType, ParamTypes0> {
    pub base: wasm_CommonWasmRunner_ed68f<ReturnType, ParamTypes0>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0)>,
}

impl<ReturnType: Copy, ParamTypes0: Copy> rt::Destroy for wasm_WasmRunner_97b6d<ReturnType, ParamTypes0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut wasm_WasmRunner_97b6d<ReturnType, ParamTypes0>) {
        wasm_WasmRunner_97b6d::<ReturnType, ParamTypes0>::dtor(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> wasm_WasmRunner_97b6d<ReturnType, ParamTypes0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        wasm_CommonWasmRunner_ed68f::<ReturnType, ParamTypes0>::dtor(
            this as *mut wasm_CommonWasmRunner_ed68f<ReturnType, ParamTypes0>,
        );
    }
}

pub type WasmRunner_f64_i32_isize_f32_f64 = wasm_WasmRunner_dda1f<f64, i32, isize, f32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_WasmRunner_2f23b<ReturnType> {
    pub base: wasm_CommonWasmRunner_43501<ReturnType>,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl<ReturnType: Copy> rt::Destroy for wasm_WasmRunner_2f23b<ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut wasm_WasmRunner_2f23b<ReturnType>) { wasm_WasmRunner_2f23b::<ReturnType>::dtor(this) }
}

impl<ReturnType: Copy> wasm_WasmRunner_2f23b<ReturnType> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        wasm_CommonWasmRunner_43501::<ReturnType>::dtor(this as *mut wasm_CommonWasmRunner_43501<ReturnType>);
    }
}

pub type WasmRunner_f32_f32_f32_f32_f32 = wasm_WasmRunner_dda1f<f32, f32, f32, f32>;

pub type WasmRunner_f32_f32_f32_i32 = wasm_WasmRunner_634cd<f32, f32, i32>;

pub type WasmRunner_f32_f32_f32 = wasm_WasmRunner_74b7d<f32, f32, f32>;

pub type WasmRunner_f32_i32_i32 = wasm_WasmRunner_74b7d<f32, i32, i32>;

pub type WasmRunner_i32_f64_f64_f64 = wasm_WasmRunner_634cd<i32, f64, f64>;

pub type WasmRunner_i32_f64_f64 = wasm_WasmRunner_74b7d<i32, f64, f64>;

pub type WasmRunner_i32_f32_f32_f32 = wasm_WasmRunner_634cd<i32, f32, f32>;

pub type WasmRunner_i32_f32_f32 = wasm_WasmRunner_74b7d<i32, f32, f32>;

pub type WasmRunner_i32_i32_i32_i32_i32 = wasm_WasmRunner_dda1f<i32, i32, i32, i32>;

pub type WasmRunner_i32_i32_i32_i32 = wasm_WasmRunner_634cd<i32, i32, i32>;

pub type WasmRunner_i32_i32_i32_isize = wasm_WasmRunner_634cd<i32, i32, isize>;

pub type WasmRunner_i32_i32_i32 = wasm_WasmRunner_74b7d<i32, i32, i32>;

pub type WasmRunner_i32_i32_isize = wasm_WasmRunner_74b7d<i32, i32, isize>;

pub type WasmRunner_i32_isize_isize = wasm_WasmRunner_74b7d<i32, isize, isize>;

pub type WasmRunner_i32_i16_i32 = wasm_WasmRunner_74b7d<i32, i16, i32>;

pub type WasmRunner_i32_i16_i16 = wasm_WasmRunner_74b7d<i32, i16, i16>;

pub type WasmRunner_i32_i8_i16 = wasm_WasmRunner_74b7d<i32, i8, i16>;

pub type WasmRunner_i32_i8_i8_i32 = wasm_WasmRunner_634cd<i32, i8, i32>;

pub type WasmRunner_i32_i8_i8 = wasm_WasmRunner_74b7d<i32, i8, i8>;

pub type WasmRunner_i32_u8_u8 = wasm_WasmRunner_74b7d<i32, u8, u8>;

pub type WasmRunner_i32_u8_u16 = wasm_WasmRunner_74b7d<i32, u8, u16>;

pub type WasmRunner_i32_u32_u32 = wasm_WasmRunner_74b7d<i32, u32, u32>;

pub type WasmRunner_i32_u16_u32 = wasm_WasmRunner_74b7d<i32, u16, u32>;

pub type WasmRunner_i32_u16_u16 = wasm_WasmRunner_74b7d<i32, u16, u16>;

pub type WasmRunner_isize_i32_i32_i32 = wasm_WasmRunner_634cd<isize, i32, i32>;

pub type WasmRunner_isize_isize_isize_isize_isize = wasm_WasmRunner_dda1f<isize, isize, isize, isize>;

pub type WasmRunner_isize_isize_isize_isize = wasm_WasmRunner_634cd<isize, isize, isize>;

pub type WasmRunner_isize_isize_isize = wasm_WasmRunner_74b7d<isize, isize, isize>;

pub type WasmRunner_u32_u32_u32_u32 = wasm_WasmRunner_634cd<u32, u32, u32>;

pub type WasmRunner_u32_u32_u32 = wasm_WasmRunner_74b7d<u32, u32, u32>;

pub type WasmRunner_u32_usize_usize = wasm_WasmRunner_74b7d<u32, usize, usize>;

pub type WasmRunner_usize_usize_usize = wasm_WasmRunner_74b7d<usize, usize, usize>;

impl WasmRunner_f64_f64_f64_f64_f64 {
    /// If the caller does not provide an isolate, use the current test isolate.
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_c982d(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_f64_f64_f64_f64::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_3106b(
            this as *mut CommonWasmRunner_f64_f64_f64_f64_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f64_f64_f64_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_3b2af(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_f64_f64_i32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_9195c(
            this as *mut CommonWasmRunner_f64_f64_f64_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f64_f64_f64 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_d5d66(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_f64_f64::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_8d192(
            this as *mut CommonWasmRunner_f64_f64_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<f64, f64> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_a26e9(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<f64, f64>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_89dae(
            this as *mut wasm_CommonWasmRunner_ed68f<f64, f64>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<f64, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_00076(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<f64, f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_1fdd8(
            this as *mut wasm_CommonWasmRunner_ed68f<f64, f32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f64_i32_isize_f32_f64 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_58619(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_i32_isize_f32_f64::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c00f5(
            this as *mut CommonWasmRunner_f64_i32_isize_f32_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<f64, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_38060(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<f64, isize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_b72c8(
            this as *mut wasm_CommonWasmRunner_ed68f<f64, isize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<f64, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_c95e3(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<f64, usize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_acf78(
            this as *mut wasm_CommonWasmRunner_ed68f<f64, usize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_2f23b<f64> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_ec777(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_43501::<f64>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_87c45(
            this as *mut wasm_CommonWasmRunner_43501<f64>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_0f730(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_f32_f32_f32_f32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e1bec(
            this as *mut CommonWasmRunner_f32_f32_f32_f32_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f32_f32_f32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_df1a7(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_f32_f32_i32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_108b9(
            this as *mut CommonWasmRunner_f32_f32_f32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f32_f32_f32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_5f515(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_f32_f32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_b88e9(
            this as *mut CommonWasmRunner_f32_f32_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<f32, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_4f83f(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<f32, f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_07618(
            this as *mut wasm_CommonWasmRunner_ed68f<f32, f32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_45a66(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_i32_i32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_985f6(
            this as *mut CommonWasmRunner_f32_i32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<f32, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_927aa(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<f32, isize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_f9b16(
            this as *mut wasm_CommonWasmRunner_ed68f<f32, isize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<f32, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_9a463(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<f32, usize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_3344e(
            this as *mut wasm_CommonWasmRunner_ed68f<f32, usize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_2f23b<f32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_89529(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_43501::<f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_4a5ad(
            this as *mut wasm_CommonWasmRunner_43501<f32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_5a165(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_f64_f64_f64::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_b0e77(
            this as *mut CommonWasmRunner_i32_f64_f64_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_f64_f64 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_fc24e(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_f64_f64::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_62f06(
            this as *mut CommonWasmRunner_i32_f64_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<i32, f64> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_e8812(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<i32, f64>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_d1886(
            this as *mut wasm_CommonWasmRunner_ed68f<i32, f64>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_da8d6(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_f32_f32_f32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_a06c5(
            this as *mut CommonWasmRunner_i32_f32_f32_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_f32_f32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_e38a4(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_f32_f32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_48858(
            this as *mut CommonWasmRunner_i32_f32_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<i32, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_e7d5e(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<i32, f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_aa1a7(
            this as *mut wasm_CommonWasmRunner_ed68f<i32, f32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_be9b7(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_i32_i32_i32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_b3050(
            this as *mut CommonWasmRunner_i32_i32_i32_i32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_751d8(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_i32_i32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_f95f5(
            this as *mut CommonWasmRunner_i32_i32_i32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i32_i32_isize {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_b2fa3(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_i32_isize::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_df6f6(
            this as *mut CommonWasmRunner_i32_i32_i32_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_dde95(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_i32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_85029(
            this as *mut CommonWasmRunner_i32_i32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i32_isize {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_38a93(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_isize::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_0a10a(
            this as *mut CommonWasmRunner_i32_i32_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<i32, i32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_7322b(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_71279(
            this as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn wasm_ctor_ManuallyImportedJSFunction_ptr_TestExecutionTier_ManuallyImportedJSFunction_pt_56ca0(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut ManuallyImportedJSFunction,
    ) {
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_71279(
            this as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            *args,
            c"main".as_ptr(),
        );
    }

    /// If an isolate is provided, use that.
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_ref_Isolate_ptr_TestExecutionTier_ref_99_e5a89(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        args: TestExecutionTier,
    ) {
        wasm_CommonWasmRunner_ed68f::<i32, i32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_71279(
            this as *mut wasm_CommonWasmRunner_ed68f<i32, i32>,
            isolate,
            args,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_isize_isize {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_6d35c(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_isize_isize::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_3d106(
            this as *mut CommonWasmRunner_i32_isize_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<i32, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_634b6(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<i32, isize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_07c23(
            this as *mut wasm_CommonWasmRunner_ed68f<i32, isize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i16_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_cf6d6(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i16_i32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e2717(
            this as *mut CommonWasmRunner_i32_i16_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i16_i16 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_efcd1(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i16_i16::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_d9cdf(
            this as *mut CommonWasmRunner_i32_i16_i16,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<i32, i16> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_86cfb(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<i32, i16>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_1a2e5(
            this as *mut wasm_CommonWasmRunner_ed68f<i32, i16>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i8_i16 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_d758c(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i8_i16::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_9a79d(
            this as *mut CommonWasmRunner_i32_i8_i16,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i8_i8_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_2aaa5(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i8_i8_i32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_baf98(
            this as *mut CommonWasmRunner_i32_i8_i8_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i8_i8 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_762a6(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i8_i8::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_543b3(
            this as *mut CommonWasmRunner_i32_i8_i8,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<i32, i8> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_9d56d(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<i32, i8>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_21eb6(
            this as *mut wasm_CommonWasmRunner_ed68f<i32, i8>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_u8_u8 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_cb753(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u8_u8::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_5589b(
            this as *mut CommonWasmRunner_i32_u8_u8,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_u8_u16 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_8ad0d(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u8_u16::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_61d83(
            this as *mut CommonWasmRunner_i32_u8_u16,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_u32_u32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_b594e(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u32_u32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_538ee(
            this as *mut CommonWasmRunner_i32_u32_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<i32, u32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_f329e(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<i32, u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_94a84(
            this as *mut wasm_CommonWasmRunner_ed68f<i32, u32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_u16_u32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_2d874(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u16_u32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_f76b8(
            this as *mut CommonWasmRunner_i32_u16_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_u16_u16 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_0d02f(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u16_u16::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_cc2dc(
            this as *mut CommonWasmRunner_i32_u16_u16,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_2f23b<i32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_7c12c(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_43501::<i32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_d8f09(
            this as *mut wasm_CommonWasmRunner_43501<i32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_8fab4(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        wasm_CommonWasmRunner_43501::<i32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_d8f09(
            this as *mut wasm_CommonWasmRunner_43501<i32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

impl wasm_WasmRunner_97b6d<isize, f64> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_16780(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<isize, f64>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_a7e95(
            this as *mut wasm_CommonWasmRunner_ed68f<isize, f64>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<isize, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_641d5(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<isize, f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_373fb(
            this as *mut wasm_CommonWasmRunner_ed68f<isize, f32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize_i32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_72708(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_i32_i32_i32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_efe12(
            this as *mut CommonWasmRunner_isize_i32_i32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<isize, i32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_ac979(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<isize, i32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_ed4d1(
            this as *mut wasm_CommonWasmRunner_ed68f<isize, i32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_98f49(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_isize_isize_isize_isize::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_82695(
            this as *mut CommonWasmRunner_isize_isize_isize_isize_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_077cb(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_isize_isize_isize::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c57a4(
            this as *mut CommonWasmRunner_isize_isize_isize_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize_isize_isize {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_7b859(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_isize_isize::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_8c70e(
            this as *mut CommonWasmRunner_isize_isize_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<isize, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_ea692(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_4b4fe(
            this as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_3d268(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_4b4fe(
            this as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

impl wasm_WasmRunner_97b6d<isize, u32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_13e37(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<isize, u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_67c8d(
            this as *mut wasm_CommonWasmRunner_ed68f<isize, u32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<isize, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_cf1d6(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<isize, usize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_be4bf(
            this as *mut wasm_CommonWasmRunner_ed68f<isize, usize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_2f23b<isize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_309fa(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_43501::<isize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_1cfb2(
            this as *mut wasm_CommonWasmRunner_43501<isize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_2f23b<i8> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_81090(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_43501::<i8>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_dffe8(
            this as *mut wasm_CommonWasmRunner_43501<i8>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<u32, f64> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_ef425(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<u32, f64>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_40af0(
            this as *mut wasm_CommonWasmRunner_ed68f<u32, f64>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<u32, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_5af18(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<u32, f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_62287(
            this as *mut wasm_CommonWasmRunner_ed68f<u32, f32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<u32, i32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_25d1c(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<u32, i32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c63e2(
            this as *mut wasm_CommonWasmRunner_ed68f<u32, i32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_1d714(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_u32_u32_u32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_2c9b0(
            this as *mut CommonWasmRunner_u32_u32_u32_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_u32_u32 {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_c98ad(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_u32_u32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_be5f4(
            this as *mut CommonWasmRunner_u32_u32_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<u32, u32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_83b1c(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e788e(
            this as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn wasm_ctor_ManuallyImportedJSFunction_ptr_TestExecutionTier_ManuallyImportedJSFunction_pt_a2b2c(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut ManuallyImportedJSFunction,
    ) {
        wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e788e(
            this as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            *args,
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_ref_Isolate_ptr_TestExecutionTier_ref_99_82459(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        args: TestExecutionTier,
    ) {
        wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e788e(
            this as *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
            isolate,
            args,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_usize_usize {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_a46ae(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_usize_usize::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_1c486(
            this as *mut CommonWasmRunner_u32_usize_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<u32, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_0591d(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_f299c(
            this as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_4d2c0(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_f299c(
            this as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

impl wasm_WasmRunner_2f23b<u32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_74aa3(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_43501::<u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_16384(
            this as *mut wasm_CommonWasmRunner_43501<u32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_6d3be(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        wasm_CommonWasmRunner_43501::<u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_16384(
            this as *mut wasm_CommonWasmRunner_43501<u32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }

    #[inline]
    pub unsafe fn ctor_TestExecutionTier_ref(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        args: TestExecutionTier,
    ) {
        wasm_CommonWasmRunner_43501::<u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_16384(
            this as *mut wasm_CommonWasmRunner_43501<u32>,
            isolate,
            args,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<usize, f64> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_36a0d(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<usize, f64>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c65d9(
            this as *mut wasm_CommonWasmRunner_ed68f<usize, f64>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<usize, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_3fc62(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<usize, f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_321a0(
            this as *mut wasm_CommonWasmRunner_ed68f<usize, f32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<usize, i32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_8a577(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<usize, i32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c7886(
            this as *mut wasm_CommonWasmRunner_ed68f<usize, i32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<usize, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_baa15(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<usize, isize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_7574d(
            this as *mut wasm_CommonWasmRunner_ed68f<usize, isize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_usize_usize_usize {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_20771(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_usize_usize_usize::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c5b0e(
            this as *mut CommonWasmRunner_usize_usize_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_97b6d<usize, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_9f8b9(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<usize, usize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_168d0(
            this as *mut wasm_CommonWasmRunner_ed68f<usize, usize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_2f23b<usize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_b232c(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_43501::<usize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_395b3(
            this as *mut wasm_CommonWasmRunner_43501<usize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_1e8c0(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        wasm_CommonWasmRunner_43501::<usize>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_395b3(
            this as *mut wasm_CommonWasmRunner_43501<usize>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

impl wasm_WasmRunner_97b6d<(), i32> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_7efb6(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_ed68f::<(), i32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_7952a(
            this as *mut wasm_CommonWasmRunner_ed68f<(), i32>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl wasm_WasmRunner_2f23b<()> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_91_e370e(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_43501::<()>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_deb04(
            this as *mut wasm_CommonWasmRunner_43501<()>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_553fd(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        wasm_CommonWasmRunner_43501::<()>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_deb04(
            this as *mut wasm_CommonWasmRunner_43501<()>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }

    #[inline]
    pub unsafe fn ctor_ManuallyImportedJSFunction_ptr(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut ManuallyImportedJSFunction,
    ) {
        wasm_CommonWasmRunner_43501::<()>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_deb04(
            this as *mut wasm_CommonWasmRunner_43501<()>,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            *args,
            c"main".as_ptr(),
        );
    }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-runner.h

use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_Context, Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value, v8_Local_Script_c65f6,
    v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::__atomic::atomic::__atomic_base_bool_0;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::heap::heap::Heap;
use crate::src::sandbox::hardware_support::HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox;
use crate::src::trap_handler::handler_outside::g_can_enable_trap_handler;
use crate::test_::common::wasm::wasm_run_utils::{ManuallyImportedJSFunction, TestExecutionTier};
use crate::test_::shared::copies::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_i32, CommonWasmRunner_i32_i32_i32,
};
use crate::test_::unittests::copies::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_f32, CommonWasmRunner_f32_f32, CommonWasmRunner_f32_f32_f32, CommonWasmRunner_f32_f32_f32_f32_f32,
    CommonWasmRunner_f32_f32_f32_i32, CommonWasmRunner_f32_i32_i32, CommonWasmRunner_f32_isize,
    CommonWasmRunner_f32_usize, CommonWasmRunner_f64, CommonWasmRunner_f64_f32, CommonWasmRunner_f64_f64,
    CommonWasmRunner_f64_f64_f64, CommonWasmRunner_f64_f64_f64_f64_f64, CommonWasmRunner_f64_f64_f64_i32,
    CommonWasmRunner_f64_i32_isize_f32_f64, CommonWasmRunner_f64_isize, CommonWasmRunner_f64_usize,
    CommonWasmRunner_i32_f32, CommonWasmRunner_i32_f32_f32, CommonWasmRunner_i32_f32_f32_f32, CommonWasmRunner_i32_f64,
    CommonWasmRunner_i32_f64_f64, CommonWasmRunner_i32_f64_f64_f64, CommonWasmRunner_i32_i16,
    CommonWasmRunner_i32_i16_i16, CommonWasmRunner_i32_i16_i32, CommonWasmRunner_i32_i32,
    CommonWasmRunner_i32_i32_i32_i32, CommonWasmRunner_i32_i32_i32_i32_i32, CommonWasmRunner_i32_i32_i32_isize,
    CommonWasmRunner_i32_i32_isize, CommonWasmRunner_i32_i8, CommonWasmRunner_i32_i8_i16, CommonWasmRunner_i32_i8_i8,
    CommonWasmRunner_i32_i8_i8_i32, CommonWasmRunner_i32_isize, CommonWasmRunner_i32_isize_isize,
    CommonWasmRunner_i32_u16_u16, CommonWasmRunner_i32_u16_u32, CommonWasmRunner_i32_u32, CommonWasmRunner_i32_u32_u32,
    CommonWasmRunner_i32_u8_u16, CommonWasmRunner_i32_u8_u8, CommonWasmRunner_i8, CommonWasmRunner_isize,
    CommonWasmRunner_isize_f32, CommonWasmRunner_isize_f64, CommonWasmRunner_isize_i32,
    CommonWasmRunner_isize_i32_i32_i32, CommonWasmRunner_isize_isize, CommonWasmRunner_isize_isize_isize,
    CommonWasmRunner_isize_isize_isize_isize, CommonWasmRunner_isize_isize_isize_isize_isize,
    CommonWasmRunner_isize_u32, CommonWasmRunner_isize_usize, CommonWasmRunner_u32, CommonWasmRunner_u32_f32,
    CommonWasmRunner_u32_f64, CommonWasmRunner_u32_i32, CommonWasmRunner_u32_u32, CommonWasmRunner_u32_u32_u32,
    CommonWasmRunner_u32_u32_u32_u32, CommonWasmRunner_u32_usize, CommonWasmRunner_u32_usize_usize,
    CommonWasmRunner_usize, CommonWasmRunner_usize_f32, CommonWasmRunner_usize_f64, CommonWasmRunner_usize_i32,
    CommonWasmRunner_usize_isize, CommonWasmRunner_usize_usize, CommonWasmRunner_usize_usize_usize,
    CommonWasmRunner_void, CommonWasmRunner_void_i32,
};
use crate::test_::unittests::test_utils::{
    TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin_WasmUninitializedTestBase,
    WithIsolateScopeMixin_4a4c, internal_TestWithIsolate,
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
            && __atomic_base_bool_0::load(
                g_can_enable_trap_handler.p() as *const __atomic_base_bool_0,
                memory_order_relaxed,
            )
        {
            let kUseDefaultTrapHandler: bool = true;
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
pub struct WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext_vtable {
    pub destroy: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext),
    pub delete: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext),
    pub SetUp: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext),
    pub TearDown: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext),
    pub TestBody: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext),
    pub Setup: unsafe fn(
        *mut WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext_VTABLE: rt::Const<(
    rt::VTable<WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext_vtable {
        destroy: WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext::dtor,
        delete: |p0| unsafe {
            WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUninitializedTestBase {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUninitializedTestBase_vtable {
    pub destroy: unsafe fn(*mut WasmUninitializedTestBase),
    pub delete: unsafe fn(*mut WasmUninitializedTestBase),
    pub SetUp: unsafe fn(*mut WasmUninitializedTestBase),
    pub TearDown: unsafe fn(*mut WasmUninitializedTestBase),
    pub TestBody: unsafe fn(*mut WasmUninitializedTestBase),
    pub Setup: unsafe fn(*mut WasmUninitializedTestBase) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmUninitializedTestBase_VTABLE: rt::Const<(rt::VTable<WasmUninitializedTestBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUninitializedTestBase_vtable {
            destroy: WasmUninitializedTestBase::dtor,
            delete: |p0| unsafe {
                WasmUninitializedTestBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmUninitializedTestBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const WasmUninitializedTestBase_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithWasmTrapHandlerMixin_TestWithIsolate {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithWasmTrapHandlerMixin_TestWithIsolate_vtable {
    pub destroy: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithIsolate),
    pub delete: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithIsolate),
    pub SetUp: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithIsolate),
    pub TearDown: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithIsolate),
    pub TestBody: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithIsolate),
    pub Setup: unsafe fn(*mut WithWasmTrapHandlerMixin_TestWithIsolate) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithWasmTrapHandlerMixin_TestWithIsolate_VTABLE: rt::Const<(
    rt::VTable<WithWasmTrapHandlerMixin_TestWithIsolate_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithWasmTrapHandlerMixin_TestWithIsolate_vtable {
        destroy: WithWasmTrapHandlerMixin_TestWithIsolate::dtor,
        delete: |p0| unsafe {
            WithWasmTrapHandlerMixin_TestWithIsolate::dtor(p0);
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
    pub unsafe fn ctor(this: *mut Self) {
        _ = WasmTrapHandlerInitializer::new();
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WithWasmTrapHandlerMixin_TestWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionTestBase {
    pub base: WithIsolateScopeMixin_4a4c,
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
        WithIsolateScopeMixin_4a4c::ctor(this as *mut WithIsolateScopeMixin_4a4c);
        *(this as *mut *const rt::Table) = &raw const WasmExecutionTestBase_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WasmExecutionTestBase_VTABLE.0.0.slots as *const rt::Table;
        while Isolate::InContext(WithIsolateMixin_WasmUninitializedTestBase::v8_isolate(
            this as *const WithIsolateMixin_WasmUninitializedTestBase,
        )) {
            Context::Exit(Local_Context::op_arrow(&Isolate::GetCurrentContext(
                WithIsolateMixin_WasmUninitializedTestBase::v8_isolate(
                    this as *const WithIsolateMixin_WasmUninitializedTestBase,
                ),
            )));
        }
        WithIsolateScopeMixin_4a4c::dtor(this as *mut WithIsolateScopeMixin_4a4c);
    }

    #[inline]
    pub unsafe fn InitIsolateOnce() -> *mut crate::src::execution::isolate::Isolate {
        let isolate = Isolate::GetCurrent();
        rt::check!(!isolate.is_null(), V8_Fatal, c"(isolate) != nullptr");
        if !Isolate::InContext(isolate) {
            Context::Enter(Local_Context::op_arrow(&Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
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
pub unsafe fn CompileRun(source: *const i8) -> Local_Value {
    WasmExecutionTestBase::InitIsolateOnce();
    let isolate = Isolate::GetCurrent();
    let context = Isolate::GetCurrentContext(isolate);
    let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        context,
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    let mut result = Local_Value::new();
    if MaybeLocal_Value::ToLocal_Value(
        &Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context),
        &raw mut result,
    ) {
        return result;
    }
    Local_Value::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f64_f64_f64_f64_f64 {
    pub base: CommonWasmRunner_f64_f64_f64_f64_f64,
}

impl rt::Destroy for WasmRunner_f64_f64_f64_f64_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f64_f64_f64_f64_f64) { WasmRunner_f64_f64_f64_f64_f64::dtor(this) }
}

impl WasmRunner_f64_f64_f64_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_f64_f64_f64_f64_f64::dtor(this as *mut CommonWasmRunner_f64_f64_f64_f64_f64);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f64_f64_f64_i32 {
    pub base: CommonWasmRunner_f64_f64_f64_i32,
}

impl rt::Destroy for WasmRunner_f64_f64_f64_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f64_f64_f64_i32) { WasmRunner_f64_f64_f64_i32::dtor(this) }
}

impl WasmRunner_f64_f64_f64_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_f64_f64_f64_i32::dtor(this as *mut CommonWasmRunner_f64_f64_f64_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f64_f64_f64 {
    pub base: CommonWasmRunner_f64_f64_f64,
}

impl rt::Destroy for WasmRunner_f64_f64_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f64_f64_f64) { WasmRunner_f64_f64_f64::dtor(this) }
}

impl WasmRunner_f64_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_f64_f64_f64::dtor(this as *mut CommonWasmRunner_f64_f64_f64);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f64_f64 {
    pub base: CommonWasmRunner_f64_f64,
}

impl rt::Destroy for WasmRunner_f64_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f64_f64) { WasmRunner_f64_f64::dtor(this) }
}

impl WasmRunner_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_f64_f64::dtor(this as *mut CommonWasmRunner_f64_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f64_f32 {
    pub base: CommonWasmRunner_f64_f32,
}

impl WasmRunner_f64_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_f64_f32::dtor(this as *mut CommonWasmRunner_f64_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f64_i32_isize_f32_f64 {
    pub base: CommonWasmRunner_f64_i32_isize_f32_f64,
}

impl WasmRunner_f64_i32_isize_f32_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_f64_i32_isize_f32_f64::dtor(this as *mut CommonWasmRunner_f64_i32_isize_f32_f64);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f64_isize {
    pub base: CommonWasmRunner_f64_isize,
}

impl rt::Destroy for WasmRunner_f64_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f64_isize) { WasmRunner_f64_isize::dtor(this) }
}

impl WasmRunner_f64_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_f64_isize::dtor(this as *mut CommonWasmRunner_f64_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f64_usize {
    pub base: CommonWasmRunner_f64_usize,
}

impl rt::Destroy for WasmRunner_f64_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f64_usize) { WasmRunner_f64_usize::dtor(this) }
}

impl WasmRunner_f64_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_f64_usize::dtor(this as *mut CommonWasmRunner_f64_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f64 {
    pub base: CommonWasmRunner_f64,
}

impl rt::Destroy for WasmRunner_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f64) { WasmRunner_f64::dtor(this) }
}

impl WasmRunner_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_f64::dtor(this as *mut CommonWasmRunner_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f32_f32_f32_f32_f32 {
    pub base: CommonWasmRunner_f32_f32_f32_f32_f32,
}

impl rt::Destroy for WasmRunner_f32_f32_f32_f32_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f32_f32_f32_f32_f32) { WasmRunner_f32_f32_f32_f32_f32::dtor(this) }
}

impl WasmRunner_f32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_f32_f32_f32_f32_f32::dtor(this as *mut CommonWasmRunner_f32_f32_f32_f32_f32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f32_f32_f32_i32 {
    pub base: CommonWasmRunner_f32_f32_f32_i32,
}

impl rt::Destroy for WasmRunner_f32_f32_f32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f32_f32_f32_i32) { WasmRunner_f32_f32_f32_i32::dtor(this) }
}

impl WasmRunner_f32_f32_f32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_f32_f32_f32_i32::dtor(this as *mut CommonWasmRunner_f32_f32_f32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f32_f32_f32 {
    pub base: CommonWasmRunner_f32_f32_f32,
}

impl rt::Destroy for WasmRunner_f32_f32_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f32_f32_f32) { WasmRunner_f32_f32_f32::dtor(this) }
}

impl WasmRunner_f32_f32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_f32_f32_f32::dtor(this as *mut CommonWasmRunner_f32_f32_f32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f32_f32 {
    pub base: CommonWasmRunner_f32_f32,
}

impl rt::Destroy for WasmRunner_f32_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f32_f32) { WasmRunner_f32_f32::dtor(this) }
}

impl WasmRunner_f32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_f32_f32::dtor(this as *mut CommonWasmRunner_f32_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f32_i32_i32 {
    pub base: CommonWasmRunner_f32_i32_i32,
}

impl rt::Destroy for WasmRunner_f32_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f32_i32_i32) { WasmRunner_f32_i32_i32::dtor(this) }
}

impl WasmRunner_f32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_f32_i32_i32::dtor(this as *mut CommonWasmRunner_f32_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f32_isize {
    pub base: CommonWasmRunner_f32_isize,
}

impl rt::Destroy for WasmRunner_f32_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f32_isize) { WasmRunner_f32_isize::dtor(this) }
}

impl WasmRunner_f32_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_f32_isize::dtor(this as *mut CommonWasmRunner_f32_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f32_usize {
    pub base: CommonWasmRunner_f32_usize,
}

impl rt::Destroy for WasmRunner_f32_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f32_usize) { WasmRunner_f32_usize::dtor(this) }
}

impl WasmRunner_f32_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_f32_usize::dtor(this as *mut CommonWasmRunner_f32_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_f32 {
    pub base: CommonWasmRunner_f32,
}

impl rt::Destroy for WasmRunner_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_f32) { WasmRunner_f32::dtor(this) }
}

impl WasmRunner_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_f32::dtor(this as *mut CommonWasmRunner_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_f64_f64_f64 {
    pub base: CommonWasmRunner_i32_f64_f64_f64,
}

impl rt::Destroy for WasmRunner_i32_f64_f64_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_f64_f64_f64) { WasmRunner_i32_f64_f64_f64::dtor(this) }
}

impl WasmRunner_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_f64_f64_f64::dtor(this as *mut CommonWasmRunner_i32_f64_f64_f64);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_f64_f64 {
    pub base: CommonWasmRunner_i32_f64_f64,
}

impl rt::Destroy for WasmRunner_i32_f64_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_f64_f64) { WasmRunner_i32_f64_f64::dtor(this) }
}

impl WasmRunner_i32_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_f64_f64::dtor(this as *mut CommonWasmRunner_i32_f64_f64);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_f64 {
    pub base: CommonWasmRunner_i32_f64,
}

impl rt::Destroy for WasmRunner_i32_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_f64) { WasmRunner_i32_f64::dtor(this) }
}

impl WasmRunner_i32_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_f64::dtor(this as *mut CommonWasmRunner_i32_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_f32_f32_f32 {
    pub base: CommonWasmRunner_i32_f32_f32_f32,
}

impl rt::Destroy for WasmRunner_i32_f32_f32_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_f32_f32_f32) { WasmRunner_i32_f32_f32_f32::dtor(this) }
}

impl WasmRunner_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_f32_f32_f32::dtor(this as *mut CommonWasmRunner_i32_f32_f32_f32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_f32_f32 {
    pub base: CommonWasmRunner_i32_f32_f32,
}

impl rt::Destroy for WasmRunner_i32_f32_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_f32_f32) { WasmRunner_i32_f32_f32::dtor(this) }
}

impl WasmRunner_i32_f32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_f32_f32::dtor(this as *mut CommonWasmRunner_i32_f32_f32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_f32 {
    pub base: CommonWasmRunner_i32_f32,
}

impl rt::Destroy for WasmRunner_i32_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_f32) { WasmRunner_i32_f32::dtor(this) }
}

impl WasmRunner_i32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_f32::dtor(this as *mut CommonWasmRunner_i32_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i32_i32_i32_i32 {
    pub base: CommonWasmRunner_i32_i32_i32_i32_i32,
}

impl rt::Destroy for WasmRunner_i32_i32_i32_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i32_i32_i32_i32) { WasmRunner_i32_i32_i32_i32_i32::dtor(this) }
}

impl WasmRunner_i32_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_i32_i32_i32_i32::dtor(this as *mut CommonWasmRunner_i32_i32_i32_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i32_i32_i32 {
    pub base: CommonWasmRunner_i32_i32_i32_i32,
}

impl rt::Destroy for WasmRunner_i32_i32_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i32_i32_i32) { WasmRunner_i32_i32_i32_i32::dtor(this) }
}

impl WasmRunner_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_i32_i32_i32::dtor(this as *mut CommonWasmRunner_i32_i32_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i32_i32_isize {
    pub base: CommonWasmRunner_i32_i32_i32_isize,
}

impl rt::Destroy for WasmRunner_i32_i32_i32_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i32_i32_isize) { WasmRunner_i32_i32_i32_isize::dtor(this) }
}

impl WasmRunner_i32_i32_i32_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_i32_i32_isize::dtor(this as *mut CommonWasmRunner_i32_i32_i32_isize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i32_i32 {
    pub base: CommonWasmRunner_i32_i32_i32,
}

impl rt::Destroy for WasmRunner_i32_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i32_i32) { WasmRunner_i32_i32_i32::dtor(this) }
}

impl WasmRunner_i32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_i32_i32::dtor(this as *mut CommonWasmRunner_i32_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i32_isize {
    pub base: CommonWasmRunner_i32_i32_isize,
}

impl rt::Destroy for WasmRunner_i32_i32_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i32_isize) { WasmRunner_i32_i32_isize::dtor(this) }
}

impl WasmRunner_i32_i32_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_i32_isize::dtor(this as *mut CommonWasmRunner_i32_i32_isize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i32 {
    pub base: CommonWasmRunner_i32_i32,
}

impl rt::Destroy for WasmRunner_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i32) { WasmRunner_i32_i32::dtor(this) }
}

impl WasmRunner_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_i32::dtor(this as *mut CommonWasmRunner_i32_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_isize_isize {
    pub base: CommonWasmRunner_i32_isize_isize,
}

impl rt::Destroy for WasmRunner_i32_isize_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_isize_isize) { WasmRunner_i32_isize_isize::dtor(this) }
}

impl WasmRunner_i32_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_isize_isize::dtor(this as *mut CommonWasmRunner_i32_isize_isize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_isize {
    pub base: CommonWasmRunner_i32_isize,
}

impl rt::Destroy for WasmRunner_i32_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_isize) { WasmRunner_i32_isize::dtor(this) }
}

impl WasmRunner_i32_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_isize::dtor(this as *mut CommonWasmRunner_i32_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i16_i32 {
    pub base: CommonWasmRunner_i32_i16_i32,
}

impl rt::Destroy for WasmRunner_i32_i16_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i16_i32) { WasmRunner_i32_i16_i32::dtor(this) }
}

impl WasmRunner_i32_i16_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_i16_i32::dtor(this as *mut CommonWasmRunner_i32_i16_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i16_i16 {
    pub base: CommonWasmRunner_i32_i16_i16,
}

impl rt::Destroy for WasmRunner_i32_i16_i16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i16_i16) { WasmRunner_i32_i16_i16::dtor(this) }
}

impl WasmRunner_i32_i16_i16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_i16_i16::dtor(this as *mut CommonWasmRunner_i32_i16_i16);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i16 {
    pub base: CommonWasmRunner_i32_i16,
}

impl rt::Destroy for WasmRunner_i32_i16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i16) { WasmRunner_i32_i16::dtor(this) }
}

impl WasmRunner_i32_i16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_i16::dtor(this as *mut CommonWasmRunner_i32_i16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i8_i16 {
    pub base: CommonWasmRunner_i32_i8_i16,
}

impl rt::Destroy for WasmRunner_i32_i8_i16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i8_i16) { WasmRunner_i32_i8_i16::dtor(this) }
}

impl WasmRunner_i32_i8_i16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_i8_i16::dtor(this as *mut CommonWasmRunner_i32_i8_i16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i8_i8_i32 {
    pub base: CommonWasmRunner_i32_i8_i8_i32,
}

impl rt::Destroy for WasmRunner_i32_i8_i8_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i8_i8_i32) { WasmRunner_i32_i8_i8_i32::dtor(this) }
}

impl WasmRunner_i32_i8_i8_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_i8_i8_i32::dtor(this as *mut CommonWasmRunner_i32_i8_i8_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i8_i8 {
    pub base: CommonWasmRunner_i32_i8_i8,
}

impl rt::Destroy for WasmRunner_i32_i8_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i8_i8) { WasmRunner_i32_i8_i8::dtor(this) }
}

impl WasmRunner_i32_i8_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_i8_i8::dtor(this as *mut CommonWasmRunner_i32_i8_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i8 {
    pub base: CommonWasmRunner_i32_i8,
}

impl rt::Destroy for WasmRunner_i32_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i8) { WasmRunner_i32_i8::dtor(this) }
}

impl WasmRunner_i32_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_i8::dtor(this as *mut CommonWasmRunner_i32_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_u8_u8 {
    pub base: CommonWasmRunner_i32_u8_u8,
}

impl rt::Destroy for WasmRunner_i32_u8_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_u8_u8) { WasmRunner_i32_u8_u8::dtor(this) }
}

impl WasmRunner_i32_u8_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_u8_u8::dtor(this as *mut CommonWasmRunner_i32_u8_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_u8_u16 {
    pub base: CommonWasmRunner_i32_u8_u16,
}

impl rt::Destroy for WasmRunner_i32_u8_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_u8_u16) { WasmRunner_i32_u8_u16::dtor(this) }
}

impl WasmRunner_i32_u8_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_u8_u16::dtor(this as *mut CommonWasmRunner_i32_u8_u16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_u32_u32 {
    pub base: CommonWasmRunner_i32_u32_u32,
}

impl rt::Destroy for WasmRunner_i32_u32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_u32_u32) { WasmRunner_i32_u32_u32::dtor(this) }
}

impl WasmRunner_i32_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_u32_u32::dtor(this as *mut CommonWasmRunner_i32_u32_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_u32 {
    pub base: CommonWasmRunner_i32_u32,
}

impl rt::Destroy for WasmRunner_i32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_u32) { WasmRunner_i32_u32::dtor(this) }
}

impl WasmRunner_i32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32_u32::dtor(this as *mut CommonWasmRunner_i32_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_u16_u32 {
    pub base: CommonWasmRunner_i32_u16_u32,
}

impl rt::Destroy for WasmRunner_i32_u16_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_u16_u32) { WasmRunner_i32_u16_u32::dtor(this) }
}

impl WasmRunner_i32_u16_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_u16_u32::dtor(this as *mut CommonWasmRunner_i32_u16_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_u16_u16 {
    pub base: CommonWasmRunner_i32_u16_u16,
}

impl rt::Destroy for WasmRunner_i32_u16_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_u16_u16) { WasmRunner_i32_u16_u16::dtor(this) }
}

impl WasmRunner_i32_u16_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_u16_u16::dtor(this as *mut CommonWasmRunner_i32_u16_u16);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32 {
    pub base: CommonWasmRunner_i32,
}

impl rt::Destroy for WasmRunner_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32) { WasmRunner_i32::dtor(this) }
}

impl WasmRunner_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i32::dtor(this as *mut CommonWasmRunner_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize_f64 {
    pub base: CommonWasmRunner_isize_f64,
}

impl rt::Destroy for WasmRunner_isize_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize_f64) { WasmRunner_isize_f64::dtor(this) }
}

impl WasmRunner_isize_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_isize_f64::dtor(this as *mut CommonWasmRunner_isize_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize_f32 {
    pub base: CommonWasmRunner_isize_f32,
}

impl rt::Destroy for WasmRunner_isize_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize_f32) { WasmRunner_isize_f32::dtor(this) }
}

impl WasmRunner_isize_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_isize_f32::dtor(this as *mut CommonWasmRunner_isize_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize_i32_i32_i32 {
    pub base: CommonWasmRunner_isize_i32_i32_i32,
}

impl rt::Destroy for WasmRunner_isize_i32_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize_i32_i32_i32) { WasmRunner_isize_i32_i32_i32::dtor(this) }
}

impl WasmRunner_isize_i32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_isize_i32_i32_i32::dtor(this as *mut CommonWasmRunner_isize_i32_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize_i32 {
    pub base: CommonWasmRunner_isize_i32,
}

impl rt::Destroy for WasmRunner_isize_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize_i32) { WasmRunner_isize_i32::dtor(this) }
}

impl WasmRunner_isize_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_isize_i32::dtor(this as *mut CommonWasmRunner_isize_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize_isize_isize_isize_isize {
    pub base: CommonWasmRunner_isize_isize_isize_isize_isize,
}

impl rt::Destroy for WasmRunner_isize_isize_isize_isize_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize_isize_isize_isize_isize) {
        WasmRunner_isize_isize_isize_isize_isize::dtor(this)
    }
}

impl WasmRunner_isize_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_isize_isize_isize_isize_isize::dtor(
            this as *mut CommonWasmRunner_isize_isize_isize_isize_isize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize_isize_isize_isize {
    pub base: CommonWasmRunner_isize_isize_isize_isize,
}

impl rt::Destroy for WasmRunner_isize_isize_isize_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize_isize_isize_isize) { WasmRunner_isize_isize_isize_isize::dtor(this) }
}

impl WasmRunner_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_isize_isize_isize_isize::dtor(this as *mut CommonWasmRunner_isize_isize_isize_isize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize_isize_isize {
    pub base: CommonWasmRunner_isize_isize_isize,
}

impl rt::Destroy for WasmRunner_isize_isize_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize_isize_isize) { WasmRunner_isize_isize_isize::dtor(this) }
}

impl WasmRunner_isize_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_isize_isize_isize::dtor(this as *mut CommonWasmRunner_isize_isize_isize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize_isize {
    pub base: CommonWasmRunner_isize_isize,
}

impl rt::Destroy for WasmRunner_isize_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize_isize) { WasmRunner_isize_isize::dtor(this) }
}

impl WasmRunner_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_isize_isize::dtor(this as *mut CommonWasmRunner_isize_isize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize_u32 {
    pub base: CommonWasmRunner_isize_u32,
}

impl rt::Destroy for WasmRunner_isize_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize_u32) { WasmRunner_isize_u32::dtor(this) }
}

impl WasmRunner_isize_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_isize_u32::dtor(this as *mut CommonWasmRunner_isize_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize_usize {
    pub base: CommonWasmRunner_isize_usize,
}

impl rt::Destroy for WasmRunner_isize_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize_usize) { WasmRunner_isize_usize::dtor(this) }
}

impl WasmRunner_isize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_isize_usize::dtor(this as *mut CommonWasmRunner_isize_usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_isize {
    pub base: CommonWasmRunner_isize,
}

impl rt::Destroy for WasmRunner_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_isize) { WasmRunner_isize::dtor(this) }
}

impl WasmRunner_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_isize::dtor(this as *mut CommonWasmRunner_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i8 {
    pub base: CommonWasmRunner_i8,
}

impl rt::Destroy for WasmRunner_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i8) { WasmRunner_i8::dtor(this) }
}

impl WasmRunner_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_i8::dtor(this as *mut CommonWasmRunner_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_u32_f64 {
    pub base: CommonWasmRunner_u32_f64,
}

impl rt::Destroy for WasmRunner_u32_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_u32_f64) { WasmRunner_u32_f64::dtor(this) }
}

impl WasmRunner_u32_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_u32_f64::dtor(this as *mut CommonWasmRunner_u32_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_u32_f32 {
    pub base: CommonWasmRunner_u32_f32,
}

impl rt::Destroy for WasmRunner_u32_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_u32_f32) { WasmRunner_u32_f32::dtor(this) }
}

impl WasmRunner_u32_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_u32_f32::dtor(this as *mut CommonWasmRunner_u32_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_u32_i32 {
    pub base: CommonWasmRunner_u32_i32,
}

impl rt::Destroy for WasmRunner_u32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_u32_i32) { WasmRunner_u32_i32::dtor(this) }
}

impl WasmRunner_u32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_u32_i32::dtor(this as *mut CommonWasmRunner_u32_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_u32_u32_u32_u32 {
    pub base: CommonWasmRunner_u32_u32_u32_u32,
}

impl rt::Destroy for WasmRunner_u32_u32_u32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_u32_u32_u32_u32) { WasmRunner_u32_u32_u32_u32::dtor(this) }
}

impl WasmRunner_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_u32_u32_u32_u32::dtor(this as *mut CommonWasmRunner_u32_u32_u32_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_u32_u32_u32 {
    pub base: CommonWasmRunner_u32_u32_u32,
}

impl rt::Destroy for WasmRunner_u32_u32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_u32_u32_u32) { WasmRunner_u32_u32_u32::dtor(this) }
}

impl WasmRunner_u32_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_u32_u32_u32::dtor(this as *mut CommonWasmRunner_u32_u32_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_u32_u32 {
    pub base: CommonWasmRunner_u32_u32,
}

impl rt::Destroy for WasmRunner_u32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_u32_u32) { WasmRunner_u32_u32::dtor(this) }
}

impl WasmRunner_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_u32_u32::dtor(this as *mut CommonWasmRunner_u32_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_u32_usize_usize {
    pub base: CommonWasmRunner_u32_usize_usize,
}

impl rt::Destroy for WasmRunner_u32_usize_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_u32_usize_usize) { WasmRunner_u32_usize_usize::dtor(this) }
}

impl WasmRunner_u32_usize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_u32_usize_usize::dtor(this as *mut CommonWasmRunner_u32_usize_usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_u32_usize {
    pub base: CommonWasmRunner_u32_usize,
}

impl rt::Destroy for WasmRunner_u32_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_u32_usize) { WasmRunner_u32_usize::dtor(this) }
}

impl WasmRunner_u32_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_u32_usize::dtor(this as *mut CommonWasmRunner_u32_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_u32 {
    pub base: CommonWasmRunner_u32,
}

impl rt::Destroy for WasmRunner_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_u32) { WasmRunner_u32::dtor(this) }
}

impl WasmRunner_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_u32::dtor(this as *mut CommonWasmRunner_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_usize_f64 {
    pub base: CommonWasmRunner_usize_f64,
}

impl rt::Destroy for WasmRunner_usize_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_usize_f64) { WasmRunner_usize_f64::dtor(this) }
}

impl WasmRunner_usize_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_usize_f64::dtor(this as *mut CommonWasmRunner_usize_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_usize_f32 {
    pub base: CommonWasmRunner_usize_f32,
}

impl rt::Destroy for WasmRunner_usize_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_usize_f32) { WasmRunner_usize_f32::dtor(this) }
}

impl WasmRunner_usize_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_usize_f32::dtor(this as *mut CommonWasmRunner_usize_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_usize_i32 {
    pub base: CommonWasmRunner_usize_i32,
}

impl rt::Destroy for WasmRunner_usize_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_usize_i32) { WasmRunner_usize_i32::dtor(this) }
}

impl WasmRunner_usize_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_usize_i32::dtor(this as *mut CommonWasmRunner_usize_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_usize_isize {
    pub base: CommonWasmRunner_usize_isize,
}

impl rt::Destroy for WasmRunner_usize_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_usize_isize) { WasmRunner_usize_isize::dtor(this) }
}

impl WasmRunner_usize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_usize_isize::dtor(this as *mut CommonWasmRunner_usize_isize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_usize_usize_usize {
    pub base: CommonWasmRunner_usize_usize_usize,
}

impl rt::Destroy for WasmRunner_usize_usize_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_usize_usize_usize) { WasmRunner_usize_usize_usize::dtor(this) }
}

impl WasmRunner_usize_usize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_usize_usize_usize::dtor(this as *mut CommonWasmRunner_usize_usize_usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_usize_usize {
    pub base: CommonWasmRunner_usize_usize,
}

impl rt::Destroy for WasmRunner_usize_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_usize_usize) { WasmRunner_usize_usize::dtor(this) }
}

impl WasmRunner_usize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_usize_usize::dtor(this as *mut CommonWasmRunner_usize_usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_usize {
    pub base: CommonWasmRunner_usize,
}

impl rt::Destroy for WasmRunner_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_usize) { WasmRunner_usize::dtor(this) }
}

impl WasmRunner_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_usize::dtor(this as *mut CommonWasmRunner_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_void_i32 {
    pub base: CommonWasmRunner_void_i32,
}

impl rt::Destroy for WasmRunner_void_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_void_i32) { WasmRunner_void_i32::dtor(this) }
}

impl WasmRunner_void_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_void_i32::dtor(this as *mut CommonWasmRunner_void_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_void {
    pub base: CommonWasmRunner_void,
}

impl rt::Destroy for WasmRunner_void {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_void) { WasmRunner_void::dtor(this) }
}

impl WasmRunner_void {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CommonWasmRunner_void::dtor(this as *mut CommonWasmRunner_void); }
}

impl WasmRunner_f64_f64_f64_f64_f64 {
    // If the caller does not provide an isolate, use the current test isolate.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_f64_f64_f64_f64::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_f64_f64_i32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_f64_f64::ctor(
            this as *mut CommonWasmRunner_f64_f64_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f64_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_f64::ctor(
            this as *mut CommonWasmRunner_f64_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f64_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_f32::ctor(
            this as *mut CommonWasmRunner_f64_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f64_i32_isize_f32_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_i32_isize_f32_f64::ctor(
            this as *mut CommonWasmRunner_f64_i32_isize_f32_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f64_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_isize::ctor(
            this as *mut CommonWasmRunner_f64_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f64_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64_usize::ctor(
            this as *mut CommonWasmRunner_f64_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f64::ctor(
            this as *mut CommonWasmRunner_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_f32_f32_f32_f32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_f32_f32_i32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_f32_f32::ctor(
            this as *mut CommonWasmRunner_f32_f32_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f32_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_f32::ctor(
            this as *mut CommonWasmRunner_f32_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f32_i32_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_i32_i32::ctor(
            this as *mut CommonWasmRunner_f32_i32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f32_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_isize::ctor(
            this as *mut CommonWasmRunner_f32_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f32_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32_usize::ctor(
            this as *mut CommonWasmRunner_f32_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_f32::ctor(
            this as *mut CommonWasmRunner_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_f64_f64_f64::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_f64_f64::ctor(
            this as *mut CommonWasmRunner_i32_f64_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_f64::ctor(
            this as *mut CommonWasmRunner_i32_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_f32_f32_f32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_f32_f32::ctor(
            this as *mut CommonWasmRunner_i32_f32_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_f32::ctor(
            this as *mut CommonWasmRunner_i32_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_i32_i32_i32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_i32_i32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_i32_isize::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_i32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_isize::ctor(
            this as *mut CommonWasmRunner_i32_i32_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32::ctor(
            this as *mut CommonWasmRunner_i32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor_ManuallyImportedJSFunction_ptr(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut ManuallyImportedJSFunction,
    ) {
        CommonWasmRunner_i32_i32::ctor(
            this as *mut CommonWasmRunner_i32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            *args,
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_isize_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_isize_isize::ctor(
            this as *mut CommonWasmRunner_i32_isize_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_isize::ctor(
            this as *mut CommonWasmRunner_i32_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i16_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i16_i32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i16_i16::ctor(
            this as *mut CommonWasmRunner_i32_i16_i16,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i16::ctor(
            this as *mut CommonWasmRunner_i32_i16,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i8_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i8_i16::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i8_i8_i32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i8_i8::ctor(
            this as *mut CommonWasmRunner_i32_i8_i8,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i8::ctor(
            this as *mut CommonWasmRunner_i32_i8,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_u8_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u8_u8::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u8_u16::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u32_u32::ctor(
            this as *mut CommonWasmRunner_i32_u32_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u32::ctor(
            this as *mut CommonWasmRunner_i32_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_u16_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u16_u32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_u16_u16::ctor(
            this as *mut CommonWasmRunner_i32_u16_u16,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32::ctor(
            this as *mut CommonWasmRunner_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor_mutrtcvoid_i8_array_ref(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        CommonWasmRunner_i32::ctor(
            this as *mut CommonWasmRunner_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

impl WasmRunner_isize_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_f64::ctor(
            this as *mut CommonWasmRunner_isize_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_f32::ctor(
            this as *mut CommonWasmRunner_isize_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize_i32_i32_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_i32_i32_i32::ctor(
            this as *mut CommonWasmRunner_isize_i32_i32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_i32::ctor(
            this as *mut CommonWasmRunner_isize_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_isize_isize_isize_isize::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_isize_isize_isize::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_isize_isize::ctor(
            this as *mut CommonWasmRunner_isize_isize_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_isize::ctor(
            this as *mut CommonWasmRunner_isize_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor_mutrtcvoid_i8_array_ref(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        CommonWasmRunner_isize_isize::ctor(
            this as *mut CommonWasmRunner_isize_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

impl WasmRunner_isize_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_u32::ctor(
            this as *mut CommonWasmRunner_isize_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize_usize::ctor(
            this as *mut CommonWasmRunner_isize_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_isize::ctor(
            this as *mut CommonWasmRunner_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i8::ctor(
            this as *mut CommonWasmRunner_i8,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_f64::ctor(
            this as *mut CommonWasmRunner_u32_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_f32::ctor(
            this as *mut CommonWasmRunner_u32_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_i32::ctor(
            this as *mut CommonWasmRunner_u32_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_u32_u32_u32::ctor(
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
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_u32_u32::ctor(
            this as *mut CommonWasmRunner_u32_u32_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_u32::ctor(
            this as *mut CommonWasmRunner_u32_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor_ManuallyImportedJSFunction_ptr(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut ManuallyImportedJSFunction,
    ) {
        CommonWasmRunner_u32_u32::ctor(
            this as *mut CommonWasmRunner_u32_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            *args,
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_usize_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_usize_usize::ctor(
            this as *mut CommonWasmRunner_u32_usize_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32_usize::ctor(
            this as *mut CommonWasmRunner_u32_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor_mutrtcvoid_i8_array_ref(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        CommonWasmRunner_u32_usize::ctor(
            this as *mut CommonWasmRunner_u32_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

impl WasmRunner_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_u32::ctor(
            this as *mut CommonWasmRunner_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor_mutrtcvoid_i8_array_ref(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        CommonWasmRunner_u32::ctor(
            this as *mut CommonWasmRunner_u32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

impl WasmRunner_usize_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_usize_f64::ctor(
            this as *mut CommonWasmRunner_usize_f64,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_usize_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_usize_f32::ctor(
            this as *mut CommonWasmRunner_usize_f32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_usize_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_usize_i32::ctor(
            this as *mut CommonWasmRunner_usize_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_usize_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_usize_isize::ctor(
            this as *mut CommonWasmRunner_usize_isize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_usize_usize_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_usize_usize_usize::ctor(
            this as *mut CommonWasmRunner_usize_usize_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_usize_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_usize_usize::ctor(
            this as *mut CommonWasmRunner_usize_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_usize::ctor(
            this as *mut CommonWasmRunner_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor_mutrtcvoid_i8_array_ref(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        CommonWasmRunner_usize::ctor(
            this as *mut CommonWasmRunner_usize,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            args_3 as *const i8,
        );
    }
}

impl WasmRunner_void_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_void_i32::ctor(
            this as *mut CommonWasmRunner_void_i32,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_void {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_void::ctor(
            this as *mut CommonWasmRunner_void,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor_mutrtcvoid_i8_array_ref(
        this: *mut Self,
        execution_tier: TestExecutionTier,
        args: *mut *mut rt::c_void,
        args_3: *const [i8; 5],
    ) {
        CommonWasmRunner_void::ctor(
            this as *mut CommonWasmRunner_void,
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
        CommonWasmRunner_void::ctor(
            this as *mut CommonWasmRunner_void,
            WasmExecutionTestBase::InitIsolateOnce(),
            execution_tier,
            *args,
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_i32_i32 {
    // If an isolate is provided, use that.
    #[inline]
    pub unsafe fn ctor_TestExecutionTier_ref(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        args: TestExecutionTier,
    ) {
        CommonWasmRunner_i32_i32::ctor(
            this as *mut CommonWasmRunner_i32_i32,
            isolate,
            args,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32_u32 {
    #[inline]
    pub unsafe fn ctor_TestExecutionTier_ref(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        args: TestExecutionTier,
    ) {
        CommonWasmRunner_u32_u32::ctor(
            this as *mut CommonWasmRunner_u32_u32,
            isolate,
            args,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl WasmRunner_u32 {
    #[inline]
    pub unsafe fn ctor_TestExecutionTier_ref(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        args: TestExecutionTier,
    ) {
        CommonWasmRunner_u32::ctor(
            this as *mut CommonWasmRunner_u32,
            isolate,
            args,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

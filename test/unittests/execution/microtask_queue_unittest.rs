// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/execution/microtask-queue-unittest.cc

use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_8722;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_external::{External, kExternalPointerTypeTagDefault};
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_Context, Local_Data, Local_External, Local_Object, Local_Promise, Local_Value, MaybeLocal_ObjectTemplate,
    MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_microtask::microtasks_policy;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_object::Object;
use crate::include::v8_promise::PromiseHookType;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{GarbageCollector, allocation_type};
use crate::src::copies::lib::__vector::vector::vector_Tagged_Object;
use crate::src::execution::microtask_queue::{MicrotaskQueue, MicrotaskQueue_kMinimumCapacity};
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{
    DirectHandle_Context, DirectHandle_Foreign, DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSBoundFunction,
    DirectHandle_JSFunction, DirectHandle_JSPromise, DirectHandle_JSProxy, DirectHandle_JSReceiver,
    DirectHandle_Microtask, DirectHandle_Name, DirectHandle_Object, direct_handle_ReadOnly_Undefined,
};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::Cast_JSReceiver_6bbe;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{IsPromiseFulfillReactionJobTask, IsPromiseRejectReactionJobTask};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::oddball_predicates::{IsFalse, IsTrue};
use crate::src::objects::promise::PromiseReactionJobTask;
use crate::src::objects::slots::{FullObjectSlot, SlotBase_FullObjectSlot_usize_8};
use crate::src::objects::tagged::{Tagged_Microtask, Tagged_Object};
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::test_::unittests::copies::lib::__algorithm::sort::sort___wrap_iter_Tagged_Object_ptr;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_function_fn;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_541fa, __Cr_source_location___impl_value_9d99b,
    __Cr_source_location___impl_value_c9879,
};
use crate::test_::unittests::copies::lib::tuple::make_tuple_2cb3;
use crate::test_::unittests::copies::src::objects::casting::{
    Cast_8abe, Cast_JSReceiver_6cae, Cast_JSReceiver_7f5c, Cast_cec8,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGT_isize_isize, CmpHelperLT_i32_isize, CmpHelperLT_isize_isize, CmpHelperNE_9d41,
    WithParamInterface_MicrotaskQueueTestConfig, WithParamInterface_MicrotaskQueueTestConfig_vtable,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{ParamGenerator_MicrotaskQueueTestConfig,
    ParameterizedTestSuiteInfo_MicrotaskQueueTest, TestMetaFactoryBase_MicrotaskQueueTestConfig, TestMetaFactory_108e, TestMetaFactory_17fa,
    TestMetaFactory_224f, TestMetaFactory_2bc0, TestMetaFactory_34b5, TestMetaFactory_55c6, TestMetaFactory_6641, TestMetaFactory_6d65,
    TestMetaFactory_782a, TestMetaFactory_c129, TestMetaFactory_d5d0, TestMetaFactory_d823, TestMetaFactory_da35, TestMetaFactory_da60,
TestParamInfo_MicrotaskQueueTestConfig, ValueArray_2dd0, internal_TestNotEmpty_Lambda_Lambda_ref_393_71111};
use crate::test_::unittests::test_utils::{
    WithContextMixin_45ed, WithInternalIsolateMixin_1626, WithIsolateMixin_TestWithPlatform, v8_TestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, Test_Setup_should_be_spelled_SetUp, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::Values_e1a6;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{AlwaysFalse, CodeLocation};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteRegistry;
use crate::third_party::googletest::src::googletest::src::gtest::GetBoolAssertionFailureMessage;

pub unsafe fn GetRaw_MicrotaskQueue(ptr: *const BasicPersistent_MicrotaskQueue_8722) -> *mut MicrotaskQueue {
    BasicPersistent_MicrotaskQueue_8722::Get(ptr)
}

pub unsafe fn RunStdFunction(data: *mut rt::c_void) {
    let mut f = unique_ptr_function_fn::new_default_delete_function_fn_0(data as *mut __Cr_function_fn_d0930);
    let _f = rt::guard(&raw mut f);
    __Cr_function_fn_d0930::call(f.op_deref_function_fn_ptr_0());
}

pub unsafe fn RunStdFunctionWithData(data: Local_Data) {
    let ext: Local_External = data.As_External();
    let mut f = unique_ptr_function_fn::new_default_delete_function_fn_0(External::Value(
        Local_External::op_arrow(&raw const ext),
        kExternalPointerTypeTagDefault,
    ) as *mut __Cr_function_fn_d0930);
    let _f = rt::guard(&raw mut f);
    __Cr_function_fn_d0930::call(f.op_deref_function_fn_ptr_0());
}

pub unsafe fn RunStdFunctionWithData_plain(p0: usize) { RunStdFunctionWithData(rt::same_bytes(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithFinalizationRegistryMixin_TestWithIsolate {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithFinalizationRegistryMixin_TestWithIsolate_vtable {
    pub destroy: unsafe fn(*mut WithFinalizationRegistryMixin_TestWithIsolate),
    pub delete: unsafe fn(*mut WithFinalizationRegistryMixin_TestWithIsolate),
    pub SetUp: unsafe fn(*mut WithFinalizationRegistryMixin_TestWithIsolate),
    pub TearDown: unsafe fn(*mut WithFinalizationRegistryMixin_TestWithIsolate),
    pub TestBody: unsafe fn(*mut WithFinalizationRegistryMixin_TestWithIsolate),
    pub Setup: unsafe fn(*mut WithFinalizationRegistryMixin_TestWithIsolate) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithFinalizationRegistryMixin_TestWithIsolate_VTABLE: rt::Const<(
    rt::VTable<WithFinalizationRegistryMixin_TestWithIsolate_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithFinalizationRegistryMixin_TestWithIsolate_vtable {
        destroy: WithFinalizationRegistryMixin_TestWithIsolate::dtor,
        delete: |p0| unsafe {
            WithFinalizationRegistryMixin_TestWithIsolate::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithFinalizationRegistryMixin_TestWithIsolate {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WithFinalizationRegistryMixin_TestWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        rt::check!(
            (*WithFinalizationRegistryMixin_TestWithIsolate_save_flags_.p()).is_null(),
            V8_Fatal,
            c"(save_flags_) == nullptr"
        );
        let p_1 = rt::operator_new(size_of::<SaveFlags>()) as *mut SaveFlags;
        SaveFlags::ctor(p_1);
        *WithFinalizationRegistryMixin_TestWithIsolate_save_flags_.p() = p_1;
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).expose_gc, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    }

    #[inline]
    pub unsafe fn TearDownTestSuite() {
        rt::check!(
            !(*WithFinalizationRegistryMixin_TestWithIsolate_save_flags_.p()).is_null(),
            V8_Fatal,
            c"(save_flags_) != nullptr"
        );
        let p_1 = *WithFinalizationRegistryMixin_TestWithIsolate_save_flags_.p();
        if !p_1.is_null() {
            SaveFlags::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        *WithFinalizationRegistryMixin_TestWithIsolate_save_flags_.p() = std::ptr::null_mut::<SaveFlags>();
    }
}

pub static WithFinalizationRegistryMixin_TestWithIsolate_save_flags_: rt::Global<*mut SaveFlags> =
    rt::Global::new(std::ptr::null_mut::<SaveFlags>());

pub unsafe fn DummyPromiseHook_plain(p0: PromiseHookType, p1: usize, p2: usize) {
    DummyPromiseHook(p0, rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn DummyPromiseHook(type_: PromiseHookType, promise: Local_Promise, parent: Local_Value) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestConfig {
    pub runtime_promise_hook: bool,
    pub callback_v8_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest {
    pub base_WithInternalIsolateMixin_1626: WithInternalIsolateMixin_1626,
    pub base_WithParamInterface_MicrotaskQueueTestConfig: WithParamInterface_MicrotaskQueueTestConfig,
    pub microtask_queue_: BasicPersistent_MicrotaskQueue_8722,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTest),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest),
    pub Setup: unsafe fn(*mut MicrotaskQueueTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_vtable {
            destroy: MicrotaskQueueTest::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: MicrotaskQueueTest::SetUp,
            TearDown: MicrotaskQueueTest::TearDown,
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe { MicrotaskQueueTest::dtor((p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest) },
            delete: |p0| unsafe {
                MicrotaskQueueTest::dtor((p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest);
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin_1626::ctor(this as *mut WithInternalIsolateMixin_1626);
        (*this).base_WithParamInterface_MicrotaskQueueTestConfig = WithParamInterface_MicrotaskQueueTestConfig::new();
        *(this as *mut *const rt::Table) = &raw const MicrotaskQueueTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_VTABLE.0.1.slots as *const rt::Table;
        (*this).microtask_queue_ = BasicPersistent_MicrotaskQueue_8722::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_9d99b.p(),
        }));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MicrotaskQueueTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_VTABLE.0.1.slots as *const rt::Table;
        BasicPersistent_MicrotaskQueue_8722::dtor(&raw mut (*this).microtask_queue_);
        WithParamInterface_MicrotaskQueueTestConfig::dtor(
            &raw mut (*this).base_WithParamInterface_MicrotaskQueueTestConfig,
        );
        WithInternalIsolateMixin_1626::dtor(this as *mut WithInternalIsolateMixin_1626);
    }

    #[inline]
    pub unsafe fn NewMicrotask_Lambda(
        this: *mut Self,
        f: *mut MicrotaskQueueTest_VisitRoot_Test_TestBody_Lambda_275,
    ) -> DirectHandle_Microtask {
        let closure: *mut __Cr_function_fn_d0930 =
            rt::operator_new(size_of::<__Cr_function_fn_d0930>()) as *mut __Cr_function_fn_d0930;
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_4b13c(closure, *f);
        let runner = DirectHandle_Foreign::new_Foreign(Factory::NewForeign_83(
            WithInternalIsolateMixin_1626::factory(this as *const WithInternalIsolateMixin_1626),
            if (*WithParamInterface_MicrotaskQueueTestConfig::GetParam()).callback_v8_data {
                rt::fn_address(RunStdFunctionWithData_plain as unsafe fn(usize))
            } else {
                rt::fn_address(RunStdFunction as unsafe fn(*mut rt::c_void))
            },
            allocation_type::kYoung,
        ));
        let mut data = DirectHandle_Object::new();
        if (*WithParamInterface_MicrotaskQueueTestConfig::GetParam()).callback_v8_data {
            let ext_data = External::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                closure as *mut rt::c_void,
                kExternalPointerTypeTagDefault,
            );
            data = Utils::OpenDirectHandle_External_ptr(Local_External::op_deref(&raw const ext_data), false);
        } else {
            data = DirectHandle_Object::new_Foreign(Factory::NewForeign_84(
                WithInternalIsolateMixin_1626::factory(this as *const WithInternalIsolateMixin_1626),
                closure as usize,
                allocation_type::kYoung,
            ));
        }
        DirectHandle_Microtask::new_CallbackTask(Factory::NewCallbackTask(
            WithInternalIsolateMixin_1626::factory(this as *const WithInternalIsolateMixin_1626),
            runner,
            data,
        ))
    }

    #[inline]
    pub unsafe fn internal_Enqueue_Lambda_Lambda_ref_126_b3d0a(
        this: *mut Self,
        f: *mut MicrotaskQueueTest_EnqueueAndRun_Test_TestBody_Lambda,
    ) {
        let closure: *mut __Cr_function_fn_d0930 =
            rt::operator_new(size_of::<__Cr_function_fn_d0930>()) as *mut __Cr_function_fn_d0930;
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_df290(closure, *f);
        if (*WithParamInterface_MicrotaskQueueTestConfig::GetParam()).callback_v8_data {
            let data = External::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                closure as *mut rt::c_void,
                kExternalPointerTypeTagDefault,
            );
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunctionWithData_plain),
                Local_Data::new_External(data),
            );
        } else {
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_void_ptr(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunction),
                closure as *mut rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Enqueue_Lambda_Lambda_ref_126_ad67c(
        this: *mut Self,
        f: *mut MicrotaskQueueTest_SetMicrotasksPolicy_Test_TestBody_Lambda,
    ) {
        let closure: *mut __Cr_function_fn_d0930 =
            rt::operator_new(size_of::<__Cr_function_fn_d0930>()) as *mut __Cr_function_fn_d0930;
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_f92ed(closure, *f);
        if (*WithParamInterface_MicrotaskQueueTestConfig::GetParam()).callback_v8_data {
            let data = External::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                closure as *mut rt::c_void,
                kExternalPointerTypeTagDefault,
            );
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunctionWithData_plain),
                Local_Data::new_External(data),
            );
        } else {
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_void_ptr(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunction),
                closure as *mut rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Enqueue_Lambda_Lambda_ref_126_20384(
        this: *mut Self,
        f: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_237,
    ) {
        let closure: *mut __Cr_function_fn_d0930 =
            rt::operator_new(size_of::<__Cr_function_fn_d0930>()) as *mut __Cr_function_fn_d0930;
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_de88d(closure, *f);
        if (*WithParamInterface_MicrotaskQueueTestConfig::GetParam()).callback_v8_data {
            let data = External::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                closure as *mut rt::c_void,
                kExternalPointerTypeTagDefault,
            );
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunctionWithData_plain),
                Local_Data::new_External(data),
            );
        } else {
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_void_ptr(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunction),
                closure as *mut rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Enqueue_Lambda_Lambda_ref_126_53955(
        this: *mut Self,
        f: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_246,
    ) {
        let closure: *mut __Cr_function_fn_d0930 =
            rt::operator_new(size_of::<__Cr_function_fn_d0930>()) as *mut __Cr_function_fn_d0930;
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_81e73(closure, *f);
        if (*WithParamInterface_MicrotaskQueueTestConfig::GetParam()).callback_v8_data {
            let data = External::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                closure as *mut rt::c_void,
                kExternalPointerTypeTagDefault,
            );
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunctionWithData_plain),
                Local_Data::new_External(data),
            );
        } else {
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_void_ptr(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunction),
                closure as *mut rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Enqueue_Lambda_Lambda_ref_126_fd28c(
        this: *mut Self,
        f: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_252,
    ) {
        let closure: *mut __Cr_function_fn_d0930 =
            rt::operator_new(size_of::<__Cr_function_fn_d0930>()) as *mut __Cr_function_fn_d0930;
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_dfa8d(closure, *f);
        if (*WithParamInterface_MicrotaskQueueTestConfig::GetParam()).callback_v8_data {
            let data = External::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                closure as *mut rt::c_void,
                kExternalPointerTypeTagDefault,
            );
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunctionWithData_plain),
                Local_Data::new_External(data),
            );
        } else {
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_void_ptr(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunction),
                closure as *mut rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Enqueue_Lambda_Lambda_ref_126_04517(
        this: *mut Self,
        f: *mut MicrotaskQueueTest_VisitRoot_Test_TestBody_Lambda_268,
    ) {
        let closure: *mut __Cr_function_fn_d0930 =
            rt::operator_new(size_of::<__Cr_function_fn_d0930>()) as *mut __Cr_function_fn_d0930;
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_36317(closure, *f);
        if (*WithParamInterface_MicrotaskQueueTestConfig::GetParam()).callback_v8_data {
            let data = External::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                closure as *mut rt::c_void,
                kExternalPointerTypeTagDefault,
            );
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunctionWithData_plain),
                Local_Data::new_External(data),
            );
        } else {
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_void_ptr(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunction),
                closure as *mut rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Enqueue_Lambda_Lambda_ref_126_fb344(
        this: *mut Self,
        f: *mut MicrotaskQueueTest_MicrotasksScope_Test_TestBody_Lambda,
    ) {
        let closure: *mut __Cr_function_fn_d0930 =
            rt::operator_new(size_of::<__Cr_function_fn_d0930>()) as *mut __Cr_function_fn_d0930;
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_2d8c7(closure, *f);
        if (*WithParamInterface_MicrotaskQueueTestConfig::GetParam()).callback_v8_data {
            let data = External::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                closure as *mut rt::c_void,
                kExternalPointerTypeTagDefault,
            );
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunctionWithData_plain),
                Local_Data::new_External(data),
            );
        } else {
            MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_void_ptr(
                Self::microtask_queue(this),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(RunStdFunction),
                closure as *mut rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        BasicPersistent_MicrotaskQueue_8722::op_assign_MicrotaskQueue_ptr(
            &raw mut (*this).microtask_queue_,
            MicrotaskQueue::New(WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626)),
        );
        NativeContext::set_microtask_queue(
            WithInternalIsolateMixin_1626::native_context(this as *const WithInternalIsolateMixin_1626)
                .op_arrow()
                .op_arrow()
                .op_arrow(),
            IsolateForPointerCompression::new_Isolate(WithInternalIsolateMixin_1626::isolate(
                this as *const WithInternalIsolateMixin_1626,
            )),
            Self::microtask_queue(this),
        );
        if (*WithParamInterface_MicrotaskQueueTestConfig::GetParam()).runtime_promise_hook {
            // Use a PromiseHook to switch the implementation to ResolvePromise
            // runtime, instead of ResolvePromise builtin.
            Isolate::SetPromiseHook(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                Some(DummyPromiseHook_plain),
            );
        }
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        if !Self::microtask_queue(this).is_null() {
            MicrotaskQueue::RunMicrotasks(
                Self::microtask_queue(this),
                WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
            );
            Context::DetachGlobal(Local_Context::op_arrow(&WithContextMixin_45ed::context(
                this as *const WithContextMixin_45ed,
            )));
        }
    }

    #[inline]
    pub unsafe fn microtask_queue(this: *const Self) -> *mut MicrotaskQueue {
        GetRaw_MicrotaskQueue(&raw const (*this).microtask_queue_)
    }

    #[inline]
    pub unsafe fn NameFromChars_21(this: *mut Self, chars: *const [i8; 21]) -> DirectHandle_Name {
        DirectHandle_Name::new_String_(Factory::NewStringFromStaticChars_21(
            crate::src::execution::isolate::Isolate::factory(WithInternalIsolateMixin_1626::isolate(
                this as *const WithInternalIsolateMixin_1626,
            )),
            chars,
            allocation_type::kYoung,
        ))
    }

    #[inline]
    pub unsafe fn NameFromChars_22(this: *mut Self, chars: *const [i8; 22]) -> DirectHandle_Name {
        DirectHandle_Name::new_String_(Factory::NewStringFromStaticChars_22(
            crate::src::execution::isolate::Isolate::factory(WithInternalIsolateMixin_1626::isolate(
                this as *const WithInternalIsolateMixin_1626,
            )),
            chars,
            allocation_type::kYoung,
        ))
    }

    #[inline]
    pub unsafe fn NameFromChars_23(this: *mut Self, chars: *const [i8; 23]) -> DirectHandle_Name {
        DirectHandle_Name::new_String_(Factory::NewStringFromStaticChars_23(
            crate::src::execution::isolate::Isolate::factory(WithInternalIsolateMixin_1626::isolate(
                this as *const WithInternalIsolateMixin_1626,
            )),
            chars,
            allocation_type::kYoung,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordingVisitor {
    pub base: RootVisitor,
    pub visited_: vector_Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordingVisitor_vtable {
    pub destroy: unsafe fn(*mut RecordingVisitor),
    pub delete: unsafe fn(*mut RecordingVisitor),
    pub VisitRootPointers: unsafe fn(*mut RecordingVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut RecordingVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut RecordingVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut RecordingVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut RecordingVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const RecordingVisitor) -> GarbageCollector,
}

impl rt::Destroy for RecordingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordingVisitor) { RecordingVisitor::dtor(this) }
}

pub static RecordingVisitor_VTABLE: rt::Const<(rt::VTable<RecordingVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecordingVisitor_vtable {
        destroy: RecordingVisitor::dtor,
        delete: |p0| unsafe {
            RecordingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RecordingVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
        },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::VisitCompressedRootPointers(
                p0 as *mut RootVisitor,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
    },
},));

impl RecordingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), visited_: vector_Tagged_Object::new() };
        this.base.vptr = &raw const RecordingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const RecordingVisitor_VTABLE.0.0.slots as *const rt::Table;
        vector_Tagged_Object::dtor(&raw mut (*this).visited_);
        RootVisitor::dtor(this as *mut RootVisitor);
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut current = start;
        while current.base.op_ne(end.base) {
            vector_Tagged_Object::push_back(&raw mut (*this).visited_, &mut current.op_deref());
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut current.base);
        }
    }

    #[inline]
    pub unsafe fn visited(this: *const Self) -> *const vector_Tagged_Object { &raw const (*this).visited_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_EnqueueAndRun_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_EnqueueAndRun_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_EnqueueAndRun_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_EnqueueAndRun_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_EnqueueAndRun_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_EnqueueAndRun_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_EnqueueAndRun_Test),
    pub Setup: unsafe fn(*mut MicrotaskQueueTest_EnqueueAndRun_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_EnqueueAndRun_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_EnqueueAndRun_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_EnqueueAndRun_Test_vtable {
            destroy: MicrotaskQueueTest_EnqueueAndRun_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_EnqueueAndRun_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_EnqueueAndRun_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_EnqueueAndRun_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_EnqueueAndRun_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_EnqueueAndRun_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_EnqueueAndRun_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_EnqueueAndRun_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            192,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"EnqueueAndRun".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_34b5>()) as *mut TestMetaFactory_34b5,
                    TestMetaFactory_34b5::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        192,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_EnqueueAndRun_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_EnqueueAndRun_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ran: bool = false;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                &0,
                &MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        MicrotaskQueueTest::internal_Enqueue_Lambda_Lambda_ref_126_b3d0a(
            this as *mut MicrotaskQueueTest,
            &mut MicrotaskQueueTest_EnqueueAndRun_Test_TestBody_Lambda { this_: this, ran: &raw mut ran },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                *MicrotaskQueue_kMinimumCapacity.p(),
                MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &1,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &1,
                &MicrotaskQueue::RunMicrotasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                ),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ran),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, string);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        204,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_EnqueueAndRun_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_EnqueueAndRun_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_EnqueueAndRun_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_EnqueueAndRun_Test::AddToRegistry();
}

impl MicrotaskQueueTest_EnqueueAndRun_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_EnqueueAndRun_Test_TestBody_Lambda {
    pub this_: *mut MicrotaskQueueTest_EnqueueAndRun_Test,
    pub ran: *mut bool,
}

impl MicrotaskQueueTest_EnqueueAndRun_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(*(*this).ran),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        197,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *(*this).ran = true;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MicrotaskQueue::HasMicrotasksSuppressions(
                    MicrotaskQueueTest::microtask_queue((*this).this_ as *const MicrotaskQueueTest),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        199,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"microtask_queue()->HasMicrotasksSuppressions()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_SetMicrotasksPolicy_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_SetMicrotasksPolicy_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_SetMicrotasksPolicy_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_SetMicrotasksPolicy_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_SetMicrotasksPolicy_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_SetMicrotasksPolicy_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_SetMicrotasksPolicy_Test),
    pub Setup: unsafe fn(*mut MicrotaskQueueTest_SetMicrotasksPolicy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_SetMicrotasksPolicy_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_SetMicrotasksPolicy_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_SetMicrotasksPolicy_Test_vtable {
            destroy: MicrotaskQueueTest_SetMicrotasksPolicy_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_SetMicrotasksPolicy_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_SetMicrotasksPolicy_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_SetMicrotasksPolicy_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_SetMicrotasksPolicy_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_SetMicrotasksPolicy_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_SetMicrotasksPolicy_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_SetMicrotasksPolicy_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            210,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"SetMicrotasksPolicy".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_782a>()) as *mut TestMetaFactory_782a,
                    TestMetaFactory_782a::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        210,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_SetMicrotasksPolicy_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_SetMicrotasksPolicy_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let api_queue = MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)
            as *mut crate::include::v8_microtask_queue::MicrotaskQueue;
        MicrotaskQueue::SetMicrotasksPolicy(api_queue as *mut MicrotaskQueue, microtasks_policy::kExplicit);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MicrotasksPolicy_8de2(
                &raw mut gtest_ar,
                c"MicrotasksPolicy::kExplicit".as_ptr(),
                c"api_queue->GetMicrotasksPolicy()".as_ptr(),
                &microtasks_policy::kExplicit,
                &MicrotaskQueue::GetMicrotasksPolicy(api_queue as *const MicrotaskQueue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MicrotasksPolicy_8de2(
                &raw mut gtest_ar,
                c"MicrotasksPolicy::kExplicit".as_ptr(),
                c"microtask_queue()->microtasks_policy()".as_ptr(),
                &microtasks_policy::kExplicit,
                &MicrotaskQueue::microtasks_policy(MicrotaskQueueTest::microtask_queue(
                    this as *const MicrotaskQueueTest,
                )),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut ran: bool = false;
        MicrotaskQueueTest::internal_Enqueue_Lambda_Lambda_ref_126_ad67c(
            this as *mut MicrotaskQueueTest,
            &mut MicrotaskQueueTest_SetMicrotasksPolicy_Test_TestBody_Lambda { ran: &raw mut ran },
        );
        // With kExplicit, completing a script run does not drain this queue.
        WithInternalIsolateMixin_1626::RunJS_Object(this as *mut WithInternalIsolateMixin_1626, c"0".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ran),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        221,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &1,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        // With kAuto it does.
        MicrotaskQueue::SetMicrotasksPolicy(api_queue as *mut MicrotaskQueue, microtasks_policy::kAuto);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MicrotasksPolicy_8de2(
                &raw mut gtest_ar,
                c"MicrotasksPolicy::kAuto".as_ptr(),
                c"api_queue->GetMicrotasksPolicy()".as_ptr(),
                &microtasks_policy::kAuto,
                &MicrotaskQueue::GetMicrotasksPolicy(api_queue as *const MicrotaskQueue),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        WithInternalIsolateMixin_1626::RunJS_Object(this as *mut WithInternalIsolateMixin_1626, c"0".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ran),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        228,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_SetMicrotasksPolicy_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_SetMicrotasksPolicy_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_SetMicrotasksPolicy_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_SetMicrotasksPolicy_Test::AddToRegistry();
}

impl MicrotaskQueueTest_SetMicrotasksPolicy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_SetMicrotasksPolicy_Test_TestBody_Lambda {
    pub ran: *mut bool,
}

impl MicrotaskQueueTest_SetMicrotasksPolicy_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).ran = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_BufferGrowth_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_BufferGrowth_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_BufferGrowth_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_BufferGrowth_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_BufferGrowth_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_BufferGrowth_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_BufferGrowth_Test),
    pub Setup: unsafe fn(*mut MicrotaskQueueTest_BufferGrowth_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_BufferGrowth_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_BufferGrowth_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_BufferGrowth_Test_vtable {
            destroy: MicrotaskQueueTest_BufferGrowth_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_BufferGrowth_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_BufferGrowth_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_BufferGrowth_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_BufferGrowth_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_BufferGrowth_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_BufferGrowth_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_BufferGrowth_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            233,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"BufferGrowth".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_224f>()) as *mut TestMetaFactory_224f,
                    TestMetaFactory_224f::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        233,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_BufferGrowth_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_BufferGrowth_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut count: i32 = 0;
        // Enqueue and flush the queue first to have non-zero |start_|.
        MicrotaskQueueTest::internal_Enqueue_Lambda_Lambda_ref_126_20384(
            this as *mut MicrotaskQueueTest,
            &mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_237 { count: &raw mut count },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &1,
                &MicrotaskQueue::RunMicrotasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                &0,
                &MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->start()".as_ptr(),
                &1,
                &MicrotaskQueue::start(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Fill the queue with Microtasks.
        let mut i: i32 = 1;
        while i as isize <= *MicrotaskQueue_kMinimumCapacity.p() {
            MicrotaskQueueTest::internal_Enqueue_Lambda_Lambda_ref_126_53955(
                this as *mut MicrotaskQueueTest,
                &mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_246 { count: &raw mut count, i },
            );
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                *MicrotaskQueue_kMinimumCapacity.p(),
                MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                *MicrotaskQueue_kMinimumCapacity.p(),
                MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // Add another to grow the ring buffer.
        MicrotaskQueueTest::internal_Enqueue_Lambda_Lambda_ref_126_fd28c(
            this as *mut MicrotaskQueueTest,
            &mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_252 { count: &raw mut count },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_isize_isize(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                MicrotaskQueue_kMinimumCapacity.p(),
                &MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity + 1".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                (*MicrotaskQueue_kMinimumCapacity.p()).wrapping_add(1),
                MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_isize_i32(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity + 1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &(*MicrotaskQueue_kMinimumCapacity.p()).wrapping_add(1),
                &MicrotaskQueue::RunMicrotasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                ),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_isize_i32(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity + 2".as_ptr(),
                c"count".as_ptr(),
                &(*MicrotaskQueue_kMinimumCapacity.p()).wrapping_add(2),
                &raw const count,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_BufferGrowth_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_BufferGrowth_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_BufferGrowth_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_BufferGrowth_Test::AddToRegistry();
}

impl MicrotaskQueueTest_BufferGrowth_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_237 {
    pub count: *mut i32,
}

impl MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_237 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"count++".as_ptr(), &0, &{
                let v_1 = *(*this).count;
                *(*this).count = v_1.wrapping_add(1);
                v_1
            });
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_246 {
    pub count: *mut i32,
    pub i: i32,
}

impl MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_246 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"i".as_ptr(), c"count++".as_ptr(), &raw const (*this).i, &{
                let v_1 = *(*this).count;
                *(*this).count = v_1.wrapping_add(1);
                v_1
            });
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_252 {
    pub count: *mut i32,
}

impl MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_252 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_isize_i32(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity + 1".as_ptr(),
                c"count++".as_ptr(),
                &(*MicrotaskQueue_kMinimumCapacity.p()).wrapping_add(1),
                &{
                    let v_1 = *(*this).count;
                    *(*this).count = v_1.wrapping_add(1);
                    v_1
                },
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_VisitRoot_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_VisitRoot_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_VisitRoot_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_VisitRoot_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_VisitRoot_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_VisitRoot_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_VisitRoot_Test),
    pub Setup: unsafe fn(*mut MicrotaskQueueTest_VisitRoot_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_VisitRoot_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_VisitRoot_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_VisitRoot_Test_vtable {
            destroy: MicrotaskQueueTest_VisitRoot_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_VisitRoot_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_VisitRoot_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_VisitRoot_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_VisitRoot_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_VisitRoot_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_VisitRoot_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_VisitRoot_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            265,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"VisitRoot".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_55c6>()) as *mut TestMetaFactory_55c6,
                    TestMetaFactory_55c6::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        265,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_VisitRoot_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_VisitRoot_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Ensure that the ring buffer has separate in-use region.
        let mut i: i32 = 0;
        while (i as isize) < (*MicrotaskQueue_kMinimumCapacity.p() / 2).wrapping_add(1) {
            MicrotaskQueueTest::internal_Enqueue_Lambda_Lambda_ref_126_04517(
                this as *mut MicrotaskQueueTest,
                &mut MicrotaskQueueTest_VisitRoot_Test_TestBody_Lambda_268 { _empty: 0 },
            );
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_isize_i32(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity / 2 + 1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &(*MicrotaskQueue_kMinimumCapacity.p() / 2).wrapping_add(1),
                &MicrotaskQueue::RunMicrotasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut expected = vector_Tagged_Object::new();
        let _expected = rt::guard(&raw mut expected);
        let mut i: i32 = 0;
        while (i as isize) < (*MicrotaskQueue_kMinimumCapacity.p() / 2).wrapping_add(1) {
            let microtask = MicrotaskQueueTest::NewMicrotask_Lambda(
                this as *mut MicrotaskQueueTest,
                &mut MicrotaskQueueTest_VisitRoot_Test_TestBody_Lambda_275 { _empty: 0 },
            );
            vector_Tagged_Object::push_back(
                &raw mut expected,
                &mut Tagged_Object::new_TaggedImpl_1_usize(microtask.op_deref().base.base),
            );
            MicrotaskQueue::EnqueueMicrotask(
                MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                microtask.op_deref(),
            );
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_isize_isize(
                &raw mut gtest_ar,
                c"microtask_queue()->start() + microtask_queue()->size()".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                &MicrotaskQueue::start(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest))
                    .wrapping_add(MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(
                        this as *const MicrotaskQueueTest,
                    ))),
                &MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut visitor = RecordingVisitor::new();
        let _visitor = rt::guard(&raw mut visitor);
        MicrotaskQueue::IterateMicrotasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            &raw mut visitor as *mut RootVisitor,
        );
        let mut actual = rt::room!(vector_Tagged_Object);
        vector_Tagged_Object::ctor(&raw mut actual, RecordingVisitor::visited(&raw const visitor));
        let _actual = rt::guard(&raw mut actual);
        sort___wrap_iter_Tagged_Object_ptr(
            vector_Tagged_Object::begin(&raw mut expected),
            vector_Tagged_Object::end(&raw mut expected),
        );
        sort___wrap_iter_Tagged_Object_ptr(
            vector_Tagged_Object::begin(&raw mut actual),
            vector_Tagged_Object::end(&raw mut actual),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_cf4b(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"actual".as_ptr(),
                &raw const expected,
                &raw const actual,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_VisitRoot_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_VisitRoot_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_VisitRoot_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_VisitRoot_Test::AddToRegistry();
}

impl MicrotaskQueueTest_VisitRoot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_VisitRoot_Test_TestBody_Lambda_268 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_VisitRoot_Test_TestBody_Lambda_275 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_PromiseHandlerContext_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_PromiseHandlerContext_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_PromiseHandlerContext_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_PromiseHandlerContext_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_PromiseHandlerContext_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_PromiseHandlerContext_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_PromiseHandlerContext_Test),
    pub Setup: unsafe fn(*mut MicrotaskQueueTest_PromiseHandlerContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_PromiseHandlerContext_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_PromiseHandlerContext_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_PromiseHandlerContext_Test_vtable {
            destroy: MicrotaskQueueTest_PromiseHandlerContext_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_PromiseHandlerContext_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_PromiseHandlerContext_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_PromiseHandlerContext_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_PromiseHandlerContext_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_PromiseHandlerContext_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_PromiseHandlerContext_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_PromiseHandlerContext_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            291,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"PromiseHandlerContext".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_6d65>()) as *mut TestMetaFactory_6d65,
                    TestMetaFactory_6d65::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        291,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_PromiseHandlerContext_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_PromiseHandlerContext_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            microtasks_policy::kExplicit,
        );
        let v8_context2 = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<crate::include::v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let v8_context3 = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<crate::include::v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let v8_context4 = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<crate::include::v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context2 =
            DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(Utils::OpenDirectHandle_Context_ptr(
                Local_Context::op_deref(&raw const v8_context2),
                !WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626).is_null(),
            ));
        let context3 =
            DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(Utils::OpenDirectHandle_Context_ptr(
                Local_Context::op_deref(&raw const v8_context3),
                !WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626).is_null(),
            ));
        let context4 =
            DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(Utils::OpenDirectHandle_Context_ptr(
                Local_Context::op_deref(&raw const v8_context3),
                !WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626).is_null(),
            ));
        NativeContext::set_microtask_queue(
            crate::src::objects::contexts::Context::native_context(context2.op_arrow().op_arrow().op_arrow())
                .op_arrow(),
            IsolateForPointerCompression::new_Isolate(WithInternalIsolateMixin_1626::isolate(
                this as *const WithInternalIsolateMixin_1626,
            )),
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
        );
        NativeContext::set_microtask_queue(
            crate::src::objects::contexts::Context::native_context(context3.op_arrow().op_arrow().op_arrow())
                .op_arrow(),
            IsolateForPointerCompression::new_Isolate(WithInternalIsolateMixin_1626::isolate(
                this as *const WithInternalIsolateMixin_1626,
            )),
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
        );
        NativeContext::set_microtask_queue(
            crate::src::objects::contexts::Context::native_context(context4.op_arrow().op_arrow().op_arrow())
                .op_arrow(),
            IsolateForPointerCompression::new_Isolate(WithInternalIsolateMixin_1626::isolate(
                this as *const WithInternalIsolateMixin_1626,
            )),
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
        );
        let mut handler = DirectHandle_JSFunction::new();
        let mut proxy = DirectHandle_JSProxy::new();
        let mut revoked_proxy = DirectHandle_JSProxy::new();
        let mut bound = DirectHandle_JSBoundFunction::new();
        // Create a JSFunction on |context2|
        {
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, v8_context2);
            let _scope = rt::guard(&raw mut scope);
            handler = DirectHandle_JSFunction::new_JSFunction(WithInternalIsolateMixin_1626::RunJS_JSFunction(
                this as *mut WithInternalIsolateMixin_1626,
                c"()=>{}".as_ptr(),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Tagged_Context_c773(
                    &raw mut gtest_ar,
                    c"*context2".as_ptr(),
                    c"*JSReceiver::GetContextForMicrotask(handler).ToHandleChecked()".as_ptr(),
                    &context2.op_deref(),
                    &JSReceiver::GetContextForMicrotask(
                        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(handler),
                    )
                    .ToHandleChecked()
                    .op_deref(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            316,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        // Create a JSProxy on |context3|.
        {
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, v8_context3);
            let _scope_2 = rt::guard(&raw mut scope);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                        &mut Object::Set_Local_Context_Local_Value_Local_Value(
                            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const v8_context3))),
                            v8_context3,
                            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                                this as *mut v8_TestWithIsolate,
                                c"handler".as_ptr(),
                            )),
                            Local_Value::new_Function(Utils::ToLocal_DirectHandle_JSFunction(handler)),
                        ),
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                __size_: 58,
                            },
                            325,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"v8_context3->Global() ->Set(v8_context3, NewString(\"handler\"), Utils::ToLocal(handler)) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            proxy = DirectHandle_JSProxy::new_JSProxy(WithInternalIsolateMixin_1626::RunJS_JSProxy(
                this as *mut WithInternalIsolateMixin_1626,
                c"new Proxy(handler, {})".as_ptr(),
            ));
            revoked_proxy = DirectHandle_JSProxy::new_JSProxy(WithInternalIsolateMixin_1626::RunJS_JSProxy(
                this as *mut WithInternalIsolateMixin_1626,
                c"let {proxy, revoke} = Proxy.revocable(handler, {});revoke();proxy".as_ptr(),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Tagged_Context_c773(
                    &raw mut gtest_ar,
                    c"*context2".as_ptr(),
                    c"*JSReceiver::GetContextForMicrotask(proxy).ToHandleChecked()".as_ptr(),
                    &context2.op_deref(),
                    &JSReceiver::GetContextForMicrotask(DirectHandle_JSReceiver::new_JSProxy_DirectHandle_JSProxy(
                        proxy,
                    ))
                    .ToHandleChecked()
                    .op_deref(),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            332,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        JSReceiver::GetContextForMicrotask(DirectHandle_JSReceiver::new_JSProxy_DirectHandle_JSProxy(
                            revoked_proxy,
                        ))
                        .base
                        .is_null(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, string);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                __size_: 58,
                            },
                            333,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"JSReceiver::GetContextForMicrotask(revoked_proxy).is_null()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
        }
        // Create a JSBoundFunction on |context4|.
        // Note that its CreationContext and ContextForTaskCancellation is |context2|.
        {
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, v8_context4);
            let _scope_3 = rt::guard(&raw mut scope);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                        &mut Object::Set_Local_Context_Local_Value_Local_Value(
                            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const v8_context4))),
                            v8_context4,
                            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                                this as *mut v8_TestWithIsolate,
                                c"handler".as_ptr(),
                            )),
                            Local_Value::new_Function(Utils::ToLocal_DirectHandle_JSFunction(handler)),
                        ),
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_18, string);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_17.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                __size_: 58,
                            },
                            343,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_18.p(), &raw const gtest_are_.assertion_result, c"v8_context4->Global() ->Set(v8_context4, NewString(\"handler\"), Utils::ToLocal(handler)) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_18.live()
                            }),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                    return;
                }
            }
            bound = DirectHandle_JSBoundFunction::new_JSBoundFunction(
                WithInternalIsolateMixin_1626::RunJS_JSBoundFunction(
                    this as *mut WithInternalIsolateMixin_1626,
                    c"handler.bind()".as_ptr(),
                ),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Tagged_Context_c773(
                    &raw mut gtest_ar,
                    c"*context2".as_ptr(),
                    c"*JSReceiver::GetContextForMicrotask(bound).ToHandleChecked()".as_ptr(),
                    &context2.op_deref(),
                    &JSReceiver::GetContextForMicrotask(DirectHandle_JSReceiver::new_JSBoundFunction(bound))
                        .ToHandleChecked()
                        .op_deref(),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            346,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        // Give the objects to the main context.
        WithContextMixin_45ed::SetGlobalProperty(
            this as *mut WithContextMixin_45ed,
            c"handler".as_ptr(),
            Local_Value::new_Function(Utils::ToLocal_DirectHandle_JSFunction(handler)),
        );
        WithContextMixin_45ed::SetGlobalProperty(
            this as *mut WithContextMixin_45ed,
            c"proxy".as_ptr(),
            Local_Value::new_Proxy(Utils::ToLocal_DirectHandle_JSProxy(proxy)),
        );
        WithContextMixin_45ed::SetGlobalProperty(
            this as *mut WithContextMixin_45ed,
            c"revoked_proxy".as_ptr(),
            Local_Value::new_Proxy(Utils::ToLocal_DirectHandle_JSProxy(revoked_proxy)),
        );
        WithContextMixin_45ed::SetGlobalProperty(
            this as *mut WithContextMixin_45ed,
            c"bound".as_ptr(),
            Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSReceiver(Cast_JSReceiver_6cae(
                bound,
                SourceLocation::CurrentIfDebug(),
            ))),
        );
        WithInternalIsolateMixin_1626::RunJS_Object(this as *mut WithInternalIsolateMixin_1626, c"Promise.resolve().then(handler);Promise.reject().catch(proxy);Promise.resolve().then(revoked_proxy);Promise.resolve().then(bound);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &4,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        let microtask1 = DirectHandle_Microtask::new(
            MicrotaskQueue::get(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest), 0),
            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsPromiseFulfillReactionJobTask(
                    microtask1.op_deref().base,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        362,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPromiseFulfillReactionJobTask(*microtask1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Context_Tagged_Context(
                &raw mut gtest_ar,
                c"*context2".as_ptr(),
                c"Cast<PromiseFulfillReactionJobTask>(microtask1)->context()".as_ptr(),
                &context2.op_deref(),
                &PromiseReactionJobTask::context(
                    Cast_8abe(microtask1, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow()
                        as *const PromiseReactionJobTask,
                ),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        let microtask2 = DirectHandle_Microtask::new(
            MicrotaskQueue::get(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest), 1),
            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsPromiseRejectReactionJobTask(
                    microtask2.op_deref().base,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_35, string);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_34.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        367,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_35.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPromiseRejectReactionJobTask(*microtask2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_35.live()
                        }),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Context_Tagged_Context(
                &raw mut gtest_ar,
                c"*context2".as_ptr(),
                c"Cast<PromiseRejectReactionJobTask>(microtask2)->context()".as_ptr(),
                &context2.op_deref(),
                &PromiseReactionJobTask::context(
                    Cast_cec8(microtask2, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow()
                        as *const PromiseReactionJobTask,
                ),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        let microtask3 = DirectHandle_Microtask::new(
            MicrotaskQueue::get(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest), 2),
            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsPromiseFulfillReactionJobTask(
                    microtask3.op_deref().base,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_42, string);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_41.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        372,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_42.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPromiseFulfillReactionJobTask(*microtask3)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_42.live()
                        }),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_d661(
                &raw mut gtest_ar,
                c"*native_context()".as_ptr(),
                c"Cast<PromiseFulfillReactionJobTask>(microtask3)->context()".as_ptr(),
                &WithInternalIsolateMixin_1626::native_context(this as *const WithInternalIsolateMixin_1626).op_deref(),
                &PromiseReactionJobTask::context(
                    Cast_8abe(microtask3, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow()
                        as *const PromiseReactionJobTask,
                ),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        377,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        let microtask4 = DirectHandle_Microtask::new(
            MicrotaskQueue::get(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest), 3),
            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsPromiseFulfillReactionJobTask(
                    microtask4.op_deref().base,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, string);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        380,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPromiseFulfillReactionJobTask(*microtask4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Context_Tagged_Context(
                &raw mut gtest_ar,
                c"*context2".as_ptr(),
                c"Cast<PromiseFulfillReactionJobTask>(microtask4)->context()".as_ptr(),
                &context2.op_deref(),
                &PromiseReactionJobTask::context(
                    Cast_8abe(microtask4, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow()
                        as *const PromiseReactionJobTask,
                ),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        Context::DetachGlobal(Local_Context::op_arrow(&raw const v8_context4));
        Context::DetachGlobal(Local_Context::op_arrow(&raw const v8_context3));
        Context::DetachGlobal(Local_Context::op_arrow(&raw const v8_context2));
    }
}

pub static MicrotaskQueueTest_PromiseHandlerContext_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_PromiseHandlerContext_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_PromiseHandlerContext_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_PromiseHandlerContext_Test::AddToRegistry();
}

impl MicrotaskQueueTest_PromiseHandlerContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_Enqueue_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_Enqueue_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Enqueue_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Enqueue_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Enqueue_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Enqueue_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Enqueue_Test),
    pub Setup: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Enqueue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_DetachGlobal_Enqueue_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_DetachGlobal_Enqueue_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_DetachGlobal_Enqueue_Test_vtable {
            destroy: MicrotaskQueueTest_DetachGlobal_Enqueue_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_Enqueue_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_DetachGlobal_Enqueue_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_Enqueue_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_Enqueue_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_Enqueue_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_Enqueue_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_DetachGlobal_Enqueue_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            389,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_Enqueue".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_d823>()) as *mut TestMetaFactory_d823,
                    TestMetaFactory_d823::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        389,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_DetachGlobal_Enqueue_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_DetachGlobal_Enqueue_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        390,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Detach MicrotaskQueue from the current context.
        Context::DetachGlobal(Local_Context::op_arrow(&WithContextMixin_45ed::context(
            this as *const WithContextMixin_45ed,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        WithInternalIsolateMixin_1626::RunJS_Object(
            this as *mut WithInternalIsolateMixin_1626,
            c"Promise.resolve().then(()=>{})".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_DetachGlobal_Enqueue_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_DetachGlobal_Enqueue_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_DetachGlobal_Enqueue_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_DetachGlobal_Enqueue_Test::AddToRegistry();
}

impl MicrotaskQueueTest_DetachGlobal_Enqueue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_Run_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_Run_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Run_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Run_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Run_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Run_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Run_Test),
    pub Setup: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Run_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_DetachGlobal_Run_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_DetachGlobal_Run_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_DetachGlobal_Run_Test_vtable {
            destroy: MicrotaskQueueTest_DetachGlobal_Run_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_Run_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_DetachGlobal_Run_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_Run_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_Run_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_Run_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_Run_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_DetachGlobal_Run_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            401,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_Run".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_da35>()) as *mut TestMetaFactory_da35,
                    TestMetaFactory_da35::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        401,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_DetachGlobal_Run_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_DetachGlobal_Run_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            microtasks_policy::kExplicit,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        403,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Enqueue microtasks to the current context.
        let ran = DirectHandle_JSArray::new_JSArray(WithInternalIsolateMixin_1626::RunJS_JSArray(this as *mut WithInternalIsolateMixin_1626, c"var ran = [false, false, false, false];Promise.resolve().then(() => { ran[0] = true; });Promise.reject().catch(() => { ran[1] = true; });ran".as_ptr()));
        let function = DirectHandle_JSFunction::new_JSFunction(WithInternalIsolateMixin_1626::RunJS_JSFunction(
            this as *mut WithInternalIsolateMixin_1626,
            c"(function() { ran[2] = true; })".as_ptr(),
        ));
        let callable = Factory::NewCallableTask(
            WithInternalIsolateMixin_1626::factory(this as *const WithInternalIsolateMixin_1626),
            DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(function),
            Utils::OpenDirectHandle_Context_ptr(
                Local_Context::op_deref(&WithContextMixin_45ed::context(this as *const WithContextMixin_45ed)),
                false,
            ),
        );
        MicrotaskQueue::EnqueueMicrotask(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            Tagged_Microtask::new_CallableTask(callable.op_deref()),
        );
        // The handler should not run at this point.
        let kNumExpectedTasks: i32 = 3;
        for i in 0..kNumExpectedTasks {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsFalse(
                        crate::src::objects::objects::Object::GetElement(
                            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                            DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(ran),
                            i as u32,
                        )
                        .ToHandleChecked()
                        .op_deref(),
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                __size_: 58,
                            },
                            422,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsFalse(*Object::GetElement(isolate(), ran, i).ToHandleChecked())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"kNumExpectedTasks".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &raw const kNumExpectedTasks,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        424,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        // Detach MicrotaskQueue from the current context.
        Context::DetachGlobal(Local_Context::op_arrow(&WithContextMixin_45ed::context(
            this as *const WithContextMixin_45ed,
        )));
        // RunMicrotasks processes pending Microtasks, but Microtasks that are
        // associated to a detached context should be cancelled and should not take
        // effect.
        MicrotaskQueue::RunMicrotasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        433,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        for i in 0..kNumExpectedTasks {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsFalse(
                        crate::src::objects::objects::Object::GetElement(
                            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                            DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(ran),
                            i as u32,
                        )
                        .ToHandleChecked()
                        .op_deref(),
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_17, string);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                __size_: 58,
                            },
                            436,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_17.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsFalse(*Object::GetElement(isolate(), ran, i).ToHandleChecked())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_17.live()
                            }),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_DetachGlobal_Run_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_DetachGlobal_Run_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_DetachGlobal_Run_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_DetachGlobal_Run_Test::AddToRegistry();
}

impl MicrotaskQueueTest_DetachGlobal_Run_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test),
    pub Setup: unsafe fn(
        *mut MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test_vtable {
                destroy: MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test::dtor,
                delete: |p0| unsafe {
                    MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
                TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
                TestBody: MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test::TestBody,
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -88,
            type_info: std::ptr::null(),
            slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
                destroy: |p0| unsafe {
                    MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test::dtor((p0 as *mut u8).sub(88)
                        as *mut MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test)
                },
                delete: |p0| unsafe {
                    MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test::dtor((p0 as *mut u8).sub(88)
                        as *mut MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test);
                    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
                },
            },
        },
    ));

impl MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            440,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_PromiseResolveThenableJobTask".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_2bc0>()) as *mut TestMetaFactory_2bc0,
                    TestMetaFactory_2bc0::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        440,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test_VTABLE.0.1.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            microtasks_policy::kExplicit,
        );
        WithInternalIsolateMixin_1626::RunJS_Object(
            this as *mut WithInternalIsolateMixin_1626,
            c"var resolve;var promise = new Promise(r => { resolve = r; });promise.then(() => {});resolve({});"
                .as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &1,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Detach MicrotaskQueue from the current context.
        Context::DetachGlobal(Local_Context::op_arrow(&WithContextMixin_45ed::context(
            this as *const WithContextMixin_45ed,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &1,
                &MicrotaskQueue::RunMicrotasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        459,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        460,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test_gtest_registering_dummy_: rt::Global<
    i32,
> = rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test::AddToRegistry();
}

impl MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test),
    pub Setup: unsafe fn(
        *mut MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test_vtable {
            destroy: MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            463,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_ResolveThenableForeignThen".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_c129>()) as *mut TestMetaFactory_c129,
                    TestMetaFactory_c129::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        463,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test_VTABLE.0.1.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            microtasks_policy::kExplicit,
        );
        let result = DirectHandle_JSArray::new_JSArray(WithInternalIsolateMixin_1626::RunJS_JSArray(
            this as *mut WithInternalIsolateMixin_1626,
            c"let result = [false];result".as_ptr(),
        ));
        let then = DirectHandle_JSFunction::new_JSFunction(WithInternalIsolateMixin_1626::RunJS_JSFunction(
            this as *mut WithInternalIsolateMixin_1626,
            c"() => { result[0] = true; }".as_ptr(),
        ));
        let mut stale_promise = DirectHandle_JSPromise::new();
        {
            // Create a context with its own microtask queue.
            let mut sub_microtask_queue = rt::room!(BasicPersistent_MicrotaskQueue_8722);
            BasicPersistent_MicrotaskQueue_8722::ctor(
                &raw mut sub_microtask_queue,
                MicrotaskQueue::New(WithInternalIsolateMixin_1626::isolate(
                    this as *const WithInternalIsolateMixin_1626,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c9879.p() }),
            );
            let _sub_microtask_queue = rt::guard(&raw mut sub_microtask_queue);
            MicrotaskQueue::set_microtasks_policy(
                BasicPersistent_MicrotaskQueue_8722::op_arrow(&raw const sub_microtask_queue),
                microtasks_policy::kExplicit,
            );
            let sub_context = Context::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                GetRaw_MicrotaskQueue(&raw const sub_microtask_queue)
                    as *mut crate::include::v8_microtask_queue::MicrotaskQueue,
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            {
                let mut scope = rt::room!(Context_Scope);
                Context_Scope::ctor(&raw mut scope, sub_context);
                let _scope = rt::guard(&raw mut scope);
                rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const sub_context))), sub_context, Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"then".as_ptr())), Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSReceiver(Cast_JSReceiver_6bbe(then, SourceLocation::CurrentIfDebug()))))), V8_Fatal, c"sub_context->Global() ->Set(sub_context, NewString(\"then\"), Utils::ToLocal(Cast<JSReceiver>(then))) .FromJust()");
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                494,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(BasicPersistent_MicrotaskQueue_8722::op_arrow(
                            &raw const sub_microtask_queue,
                        )),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor(
                                t_6.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                495,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(IsFalse(
                            crate::src::objects::objects::Object::GetElement(
                                WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                                DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(result),
                                0,
                            )
                            .ToHandleChecked()
                            .op_deref(),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_10, string);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = t_7.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_9.p(),
                                TestPartResult::kFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    __size_: 58,
                                },
                                497,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_10.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())"
                                            .as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_10.live()
                                }),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                        return;
                    }
                }
                // With a regular thenable, a microtask is queued on the sub-context.
                WithInternalIsolateMixin_1626::RunJS_JSPromise(
                    this as *mut WithInternalIsolateMixin_1626,
                    c"Promise.resolve({ then: cb => cb(1) })".as_ptr(),
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_11, Message);
                            rt::temp!(t_13, AssertHelper);
                            Message::ctor(t_11.p());
                            let a_12 = t_11.live() as *const Message;
                            AssertHelper::ctor(
                                t_13.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                501,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(BasicPersistent_MicrotaskQueue_8722::op_arrow(
                            &raw const sub_microtask_queue,
                        )),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_14, Message);
                            rt::temp!(t_16, AssertHelper);
                            Message::ctor(t_14.p());
                            let a_15 = t_14.live() as *const Message;
                            AssertHelper::ctor(
                                t_16.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                502,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_16.live(), a_15);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(IsFalse(
                            crate::src::objects::objects::Object::GetElement(
                                WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                                DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(result),
                                0,
                            )
                            .ToHandleChecked()
                            .op_deref(),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_17, Message);
                            rt::temp!(t_20, string);
                            rt::temp!(t_19, AssertHelper);
                            Message::ctor(t_17.p());
                            let a_18 = t_17.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_19.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    __size_: 58,
                                },
                                504,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_20.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())"
                                            .as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_20.live()
                                }),
                            );
                            AssertHelper::op_assign(t_19.live(), a_18);
                        }
                    }
                }
                // But when the `then` method comes from another context, a microtask is
                // instead queued on the main context.
                stale_promise = DirectHandle_JSPromise::new_JSPromise(WithInternalIsolateMixin_1626::RunJS_JSPromise(
                    this as *mut WithInternalIsolateMixin_1626,
                    c"Promise.resolve({ then })".as_ptr(),
                ));
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_21, Message);
                            rt::temp!(t_23, AssertHelper);
                            Message::ctor(t_21.p());
                            let a_22 = t_21.live() as *const Message;
                            AssertHelper::ctor(
                                t_23.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                509,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_23.live(), a_22);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(BasicPersistent_MicrotaskQueue_8722::op_arrow(
                            &raw const sub_microtask_queue,
                        )),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_24, Message);
                            rt::temp!(t_26, AssertHelper);
                            Message::ctor(t_24.p());
                            let a_25 = t_24.live() as *const Message;
                            AssertHelper::ctor(
                                t_26.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                510,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_26.live(), a_25);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(IsFalse(
                            crate::src::objects::objects::Object::GetElement(
                                WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                                DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(result),
                                0,
                            )
                            .ToHandleChecked()
                            .op_deref(),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_27, Message);
                            rt::temp!(t_30, string);
                            rt::temp!(t_29, AssertHelper);
                            Message::ctor(t_27.p());
                            let a_28 = t_27.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_29.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    __size_: 58,
                                },
                                512,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_30.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())"
                                            .as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_30.live()
                                }),
                            );
                            AssertHelper::op_assign(t_29.live(), a_28);
                        }
                    }
                }
            }
            Context::DetachGlobal(Local_Context::op_arrow(&raw const sub_context));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &1,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        518,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsFalse(
                    crate::src::objects::objects::Object::GetElement(
                        WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                        DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(result),
                        0,
                    )
                    .ToHandleChecked()
                    .op_deref(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, string);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        520,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &1,
                &MicrotaskQueue::RunMicrotasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                ),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        522,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        523,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsTrue(
                    crate::src::objects::objects::Object::GetElement(
                        WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                        DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(result),
                        0,
                    )
                    .ToHandleChecked()
                    .op_deref(),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_47, string);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        525,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_47.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsTrue(*Object::GetElement(isolate(), result, 0).ToHandleChecked())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_47.live()
                        }),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test::AddToRegistry();
}

impl MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test),
    pub Setup: unsafe fn(
        *mut MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test_vtable {
            destroy: MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            528,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_ResolveThenableNativeThen".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_17fa>()) as *mut TestMetaFactory_17fa,
                    TestMetaFactory_17fa::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        528,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test_VTABLE.0.1.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            microtasks_policy::kExplicit,
        );
        // A native promise object built in the main context.
        let resolution = DirectHandle_JSPromise::new_JSPromise(WithInternalIsolateMixin_1626::RunJS_JSPromise(
            this as *mut WithInternalIsolateMixin_1626,
            c"Promise.resolve(true)".as_ptr(),
        ));
        {
            // Create a context with its own microtask queue.
            let mut sub_microtask_queue = rt::room!(BasicPersistent_MicrotaskQueue_8722);
            BasicPersistent_MicrotaskQueue_8722::ctor(
                &raw mut sub_microtask_queue,
                MicrotaskQueue::New(WithInternalIsolateMixin_1626::isolate(
                    this as *const WithInternalIsolateMixin_1626,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_541fa.p() }),
            );
            let _sub_microtask_queue = rt::guard(&raw mut sub_microtask_queue);
            MicrotaskQueue::set_microtasks_policy(
                BasicPersistent_MicrotaskQueue_8722::op_arrow(&raw const sub_microtask_queue),
                microtasks_policy::kExplicit,
            );
            let sub_context = Context::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                GetRaw_MicrotaskQueue(&raw const sub_microtask_queue)
                    as *mut crate::include::v8_microtask_queue::MicrotaskQueue,
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            {
                let mut scope = rt::room!(Context_Scope);
                Context_Scope::ctor(&raw mut scope, sub_context);
                let _scope = rt::guard(&raw mut scope);
                rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const sub_context))), sub_context, Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"resolution".as_ptr())), Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSReceiver(Cast_JSReceiver_7f5c(resolution, SourceLocation::CurrentIfDebug()))))), V8_Fatal, c"sub_context->Global() ->Set(sub_context, NewString(\"resolution\"), Utils::ToLocal(Cast<JSReceiver>(resolution))) .FromJust()");
                // A native promise object built in the sub-context.
                let sub_resolution =
                    DirectHandle_JSPromise::new_JSPromise(WithInternalIsolateMixin_1626::RunJS_JSPromise(
                        this as *mut WithInternalIsolateMixin_1626,
                        c"Promise.resolve(true)".as_ptr(),
                    ));
                rt::check!(Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const sub_context))), sub_context, Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"sub_resolution".as_ptr())), Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSReceiver(Cast_JSReceiver_7f5c(sub_resolution, SourceLocation::CurrentIfDebug()))))), V8_Fatal, c"sub_context->Global() ->Set(sub_context, NewString(\"sub_resolution\"), Utils::ToLocal(Cast<JSReceiver>(sub_resolution))) .FromJust()");
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                564,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(BasicPersistent_MicrotaskQueue_8722::op_arrow(
                            &raw const sub_microtask_queue,
                        )),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor(
                                t_6.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                565,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                        return;
                    }
                }
                // With a resolution from the sub-context, a microtask is enqueued on the
                // sub-context.
                WithInternalIsolateMixin_1626::RunJS_JSPromise(
                    this as *mut WithInternalIsolateMixin_1626,
                    c"(async () => { await sub_resolution; })()".as_ptr(),
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = t_7.live() as *const Message;
                            AssertHelper::ctor(
                                t_9.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                570,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(BasicPersistent_MicrotaskQueue_8722::op_arrow(
                            &raw const sub_microtask_queue,
                        )),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_10, Message);
                            rt::temp!(t_12, AssertHelper);
                            Message::ctor(t_10.p());
                            let a_11 = t_10.live() as *const Message;
                            AssertHelper::ctor(
                                t_12.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                571,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                    }
                }
                // But when the resolution comes from the main context, a microtask is
                // enqueued on the main context.
                WithInternalIsolateMixin_1626::RunJS_JSPromise(
                    this as *mut WithInternalIsolateMixin_1626,
                    c"(async () => { await resolution; })()".as_ptr(),
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_13, Message);
                            rt::temp!(t_15, AssertHelper);
                            Message::ctor(t_13.p());
                            let a_14 = t_13.live() as *const Message;
                            AssertHelper::ctor(
                                t_15.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                576,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_15.live(), a_14);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_isize(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(BasicPersistent_MicrotaskQueue_8722::op_arrow(
                            &raw const sub_microtask_queue,
                        )),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_16, Message);
                            rt::temp!(t_18, AssertHelper);
                            Message::ctor(t_16.p());
                            let a_17 = t_16.live() as *const Message;
                            AssertHelper::ctor(
                                t_18.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                577,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_18.live(), a_17);
                        }
                    }
                }
            }
            Context::DetachGlobal(Local_Context::op_arrow(&raw const sub_context));
        }
    }
}

pub static MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test::AddToRegistry();
}

impl MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_HandlerContext_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_HandlerContext_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_HandlerContext_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_HandlerContext_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_HandlerContext_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_HandlerContext_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_HandlerContext_Test),
    pub Setup:
        unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_HandlerContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_DetachGlobal_HandlerContext_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_DetachGlobal_HandlerContext_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_DetachGlobal_HandlerContext_Test_vtable {
            destroy: MicrotaskQueueTest_DetachGlobal_HandlerContext_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_HandlerContext_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_DetachGlobal_HandlerContext_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_HandlerContext_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_HandlerContext_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_HandlerContext_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_HandlerContext_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_DetachGlobal_HandlerContext_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            584,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_HandlerContext".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_6641>()) as *mut TestMetaFactory_6641,
                    TestMetaFactory_6641::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        584,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_DetachGlobal_HandlerContext_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_DetachGlobal_HandlerContext_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let results = DirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(
            crate::src::execution::isolate::Isolate::factory(WithInternalIsolateMixin_1626::isolate(
                this as *const WithInternalIsolateMixin_1626,
            )),
        ));
        // These belong to a stale Context.
        let mut stale_resolved_promise = DirectHandle_JSPromise::new();
        let mut stale_rejected_promise = DirectHandle_JSPromise::new();
        let mut stale_handler = DirectHandle_JSReceiver::new();
        let mut sub_context = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<crate::include::v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, sub_context);
            let _scope = rt::guard(&raw mut scope);
            stale_resolved_promise =
                DirectHandle_JSPromise::new_JSPromise(WithInternalIsolateMixin_1626::RunJS_JSPromise(
                    this as *mut WithInternalIsolateMixin_1626,
                    c"Promise.resolve()".as_ptr(),
                ));
            stale_rejected_promise =
                DirectHandle_JSPromise::new_JSPromise(WithInternalIsolateMixin_1626::RunJS_JSPromise(
                    this as *mut WithInternalIsolateMixin_1626,
                    c"Promise.reject()".as_ptr(),
                ));
            stale_handler = DirectHandle_JSReceiver::new_JSReceiver(WithInternalIsolateMixin_1626::RunJS_JSReceiver(
                this as *mut WithInternalIsolateMixin_1626,
                c"(results, label) => {  results[label] = true;}".as_ptr(),
            ));
        }
        // DetachGlobal() cancels all microtasks associated to the context.
        Context::DetachGlobal(Local_Context::op_arrow(&raw const sub_context));
        IndirectHandleBase::Clear(&raw mut sub_context.base.base);
        WithContextMixin_45ed::SetGlobalProperty(
            this as *mut WithContextMixin_45ed,
            c"results".as_ptr(),
            Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSReceiver(results)),
        );
        WithContextMixin_45ed::SetGlobalProperty(
            this as *mut WithContextMixin_45ed,
            c"stale_resolved_promise".as_ptr(),
            Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSReceiver(Cast_JSReceiver_7f5c(
                stale_resolved_promise,
                SourceLocation::CurrentIfDebug(),
            ))),
        );
        WithContextMixin_45ed::SetGlobalProperty(
            this as *mut WithContextMixin_45ed,
            c"stale_rejected_promise".as_ptr(),
            Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSReceiver(Cast_JSReceiver_7f5c(
                stale_rejected_promise,
                SourceLocation::CurrentIfDebug(),
            ))),
        );
        WithContextMixin_45ed::SetGlobalProperty(
            this as *mut WithContextMixin_45ed,
            c"stale_handler".as_ptr(),
            Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSReceiver(stale_handler)),
        );
        // Set valid handlers to stale promises.
        WithInternalIsolateMixin_1626::RunJS_Object(
            this as *mut WithInternalIsolateMixin_1626,
            c"stale_resolved_promise.then(() => {  results['stale_resolved_promise'] = true;})".as_ptr(),
        );
        WithInternalIsolateMixin_1626::RunJS_Object(
            this as *mut WithInternalIsolateMixin_1626,
            c"stale_rejected_promise.catch(() => {  results['stale_rejected_promise'] = true;})".as_ptr(),
        );
        MicrotaskQueue::RunMicrotasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                    &mut JSReceiver::HasProperty_Isolate_ptr(
                        WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                        results,
                        MicrotaskQueueTest::NameFromChars_23(
                            this as *mut MicrotaskQueueTest,
                            c"stale_resolved_promise".as_ptr() as *const [i8; 23],
                        ),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        641,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_resolved_promise\")) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                    &mut JSReceiver::HasProperty_Isolate_ptr(
                        WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                        results,
                        MicrotaskQueueTest::NameFromChars_23(
                            this as *mut MicrotaskQueueTest,
                            c"stale_rejected_promise".as_ptr() as *const [i8; 23],
                        ),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        644,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_8.p(), &raw const gtest_are_.assertion_result, c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_rejected_promise\")) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Set stale handlers to valid promises.
        WithInternalIsolateMixin_1626::RunJS_Object(
            this as *mut WithInternalIsolateMixin_1626,
            c"Promise.resolve(    stale_handler.bind(null, results, 'stale_handler_resolve'))".as_ptr(),
        );
        WithInternalIsolateMixin_1626::RunJS_Object(
            this as *mut WithInternalIsolateMixin_1626,
            c"Promise.reject(    stale_handler.bind(null, results, 'stale_handler_reject'))".as_ptr(),
        );
        MicrotaskQueue::RunMicrotasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                    &mut JSReceiver::HasProperty_Isolate_ptr(
                        WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                        results,
                        MicrotaskQueueTest::NameFromChars_22(
                            this as *mut MicrotaskQueueTest,
                            c"stale_handler_resolve".as_ptr() as *const [i8; 22],
                        ),
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        656,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_handler_resolve\")) .FromJust()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::FromJust(
                    &mut JSReceiver::HasProperty_Isolate_ptr(
                        WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                        results,
                        MicrotaskQueueTest::NameFromChars_21(
                            this as *mut MicrotaskQueueTest,
                            c"stale_handler_reject".as_ptr() as *const [i8; 21],
                        ),
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        659,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_16.p(), &raw const gtest_are_.assertion_result, c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_handler_reject\")) .FromJust()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_DetachGlobal_HandlerContext_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_DetachGlobal_HandlerContext_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_DetachGlobal_HandlerContext_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_DetachGlobal_HandlerContext_Test::AddToRegistry();
}

impl MicrotaskQueueTest_DetachGlobal_HandlerContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_Chain_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_Chain_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Chain_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Chain_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Chain_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Chain_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Chain_Test),
    pub Setup: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_Chain_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_DetachGlobal_Chain_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_DetachGlobal_Chain_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_DetachGlobal_Chain_Test_vtable {
            destroy: MicrotaskQueueTest_DetachGlobal_Chain_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_Chain_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_DetachGlobal_Chain_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_Chain_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_Chain_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_Chain_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_Chain_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_DetachGlobal_Chain_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            662,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_Chain".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_d5d0>()) as *mut TestMetaFactory_d5d0,
                    TestMetaFactory_d5d0::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        662,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_DetachGlobal_Chain_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_DetachGlobal_Chain_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut stale_rejected_promise = DirectHandle_JSPromise::new();
        let mut sub_context = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<crate::include::v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, sub_context);
            let _scope = rt::guard(&raw mut scope);
            stale_rejected_promise =
                DirectHandle_JSPromise::new_JSPromise(WithInternalIsolateMixin_1626::RunJS_JSPromise(
                    this as *mut WithInternalIsolateMixin_1626,
                    c"Promise.reject()".as_ptr(),
                ));
        }
        Context::DetachGlobal(Local_Context::op_arrow(&raw const sub_context));
        IndirectHandleBase::Clear(&raw mut sub_context.base.base);
        WithContextMixin_45ed::SetGlobalProperty(
            this as *mut WithContextMixin_45ed,
            c"stale_rejected_promise".as_ptr(),
            Local_Value::new_Object(Utils::ToLocal_DirectHandle_JSReceiver(Cast_JSReceiver_7f5c(
                stale_rejected_promise,
                SourceLocation::CurrentIfDebug(),
            ))),
        );
        let result = DirectHandle_JSArray::new_JSArray(WithInternalIsolateMixin_1626::RunJS_JSArray(this as *mut WithInternalIsolateMixin_1626, c"let result = [false];stale_rejected_promise  .then(() => {})  .catch(() => {    result[0] = true;  });result".as_ptr()));
        MicrotaskQueue::RunMicrotasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsTrue(
                    crate::src::objects::objects::Object::GetElement(
                        WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                        DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(result),
                        0,
                    )
                    .ToHandleChecked()
                    .op_deref(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        685,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsTrue(*Object::GetElement(isolate(), result, 0).ToHandleChecked())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_DetachGlobal_Chain_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_DetachGlobal_Chain_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_DetachGlobal_Chain_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_DetachGlobal_Chain_Test::AddToRegistry();
}

impl MicrotaskQueueTest_DetachGlobal_Chain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test),
    pub Setup:
        unsafe fn(*mut MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test_vtable {
            destroy: MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            688,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_InactiveHandler".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_108e>()) as *mut TestMetaFactory_108e,
                    TestMetaFactory_108e::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        688,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut sub_context = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<crate::include::v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        NativeContext::set_microtask_queue(
            crate::src::objects::contexts::Context::native_context(
                Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const sub_context), false)
                    .op_arrow()
                    .op_arrow()
                    .op_arrow() as *const crate::src::objects::contexts::Context,
            )
            .op_arrow(),
            IsolateForPointerCompression::new_Isolate(WithInternalIsolateMixin_1626::isolate(
                this as *const WithInternalIsolateMixin_1626,
            )),
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
        );
        let mut result = DirectHandle_JSArray::new();
        let mut stale_handler = DirectHandle_JSFunction::new();
        let mut stale_promise = DirectHandle_JSPromise::new();
        {
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, sub_context);
            let _scope = rt::guard(&raw mut scope);
            result = DirectHandle_JSArray::new_JSArray(WithInternalIsolateMixin_1626::RunJS_JSArray(
                this as *mut WithInternalIsolateMixin_1626,
                c"var result = [false, false]; result".as_ptr(),
            ));
            stale_handler = DirectHandle_JSFunction::new_JSFunction(WithInternalIsolateMixin_1626::RunJS_JSFunction(
                this as *mut WithInternalIsolateMixin_1626,
                c"() => { result[0] = true; }".as_ptr(),
            ));
            stale_promise = DirectHandle_JSPromise::new_JSPromise(WithInternalIsolateMixin_1626::RunJS_JSPromise(
                this as *mut WithInternalIsolateMixin_1626,
                c"var stale_promise = new Promise(()=>{});stale_promise".as_ptr(),
            ));
            WithInternalIsolateMixin_1626::RunJS_Object(
                this as *mut WithInternalIsolateMixin_1626,
                c"stale_promise.then(() => { result [1] = true; });".as_ptr(),
            );
        }
        Context::DetachGlobal(Local_Context::op_arrow(&raw const sub_context));
        IndirectHandleBase::Clear(&raw mut sub_context.base.base);
        WithContextMixin_45ed::SetGlobalProperty(
            this as *mut WithContextMixin_45ed,
            c"stale_handler".as_ptr(),
            Local_Value::new_Function(Utils::ToLocal_DirectHandle_JSFunction(stale_handler)),
        );
        WithInternalIsolateMixin_1626::RunJS_Object(
            this as *mut WithInternalIsolateMixin_1626,
            c"%EnqueueMicrotask(stale_handler)".as_ptr(),
        );
        JSPromise::Fulfill(
            stale_promise,
            DirectHandle_Object::new_ReadOnly_Undefined(direct_handle_ReadOnly_Undefined(
                ReadOnlyRoots::new_Isolate_ptr(WithInternalIsolateMixin_1626::isolate(
                    this as *const WithInternalIsolateMixin_1626,
                ))
                .undefined_value(),
                WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
            )),
        );
        MicrotaskQueue::RunMicrotasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsFalse(
                    crate::src::objects::objects::Object::GetElement(
                        WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                        DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(result),
                        0,
                    )
                    .ToHandleChecked()
                    .op_deref(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        723,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsFalse(
                    crate::src::objects::objects::Object::GetElement(
                        WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                        DirectHandle_JSAny::new_JSArray_DirectHandle_JSArray(result),
                        1,
                    )
                    .ToHandleChecked()
                    .op_deref(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        725,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsFalse(*Object::GetElement(isolate(), result, 1).ToHandleChecked())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test::AddToRegistry();
}

impl MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_MicrotasksScope_Test {
    pub base: MicrotaskQueueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_MicrotasksScope_Test_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest_MicrotasksScope_Test),
    pub delete: unsafe fn(*mut MicrotaskQueueTest_MicrotasksScope_Test),
    pub SetUp: unsafe fn(*mut MicrotaskQueueTest_MicrotasksScope_Test),
    pub TearDown: unsafe fn(*mut MicrotaskQueueTest_MicrotasksScope_Test),
    pub TestBody: unsafe fn(*mut MicrotaskQueueTest_MicrotasksScope_Test),
    pub Setup: unsafe fn(*mut MicrotaskQueueTest_MicrotasksScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MicrotaskQueueTest_MicrotasksScope_Test_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTest_MicrotasksScope_Test_vtable>,
    rt::VTable<WithParamInterface_MicrotaskQueueTestConfig_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTest_MicrotasksScope_Test_vtable {
            destroy: MicrotaskQueueTest_MicrotasksScope_Test::dtor,
            delete: |p0| unsafe {
                MicrotaskQueueTest_MicrotasksScope_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { MicrotaskQueueTest::SetUp(p0 as *mut MicrotaskQueueTest) },
            TearDown: |p0| unsafe { MicrotaskQueueTest::TearDown(p0 as *mut MicrotaskQueueTest) },
            TestBody: MicrotaskQueueTest_MicrotasksScope_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: WithParamInterface_MicrotaskQueueTestConfig_vtable {
            destroy: |p0| unsafe {
                MicrotaskQueueTest_MicrotasksScope_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_MicrotasksScope_Test
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest_MicrotasksScope_Test::dtor(
                    (p0 as *mut u8).sub(88) as *mut MicrotaskQueueTest_MicrotasksScope_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
            },
        },
    },
));

impl MicrotaskQueueTest_MicrotasksScope_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            728,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"MicrotasksScope".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_da60>()) as *mut TestMetaFactory_da60,
                    TestMetaFactory_da60::new(),
                ) as *mut TestMetaFactoryBase_MicrotaskQueueTestConfig,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        728,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MicrotaskQueueTest::ctor(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MicrotaskQueueTest_MicrotasksScope_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MicrotaskQueueTestConfig.vptr =
            &raw const MicrotaskQueueTest_MicrotasksScope_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_9d41(
                &raw mut gtest_ar,
                c"isolate()->default_microtask_queue()".as_ptr(),
                c"microtask_queue()".as_ptr(),
                &crate::src::execution::isolate::Isolate::default_microtask_queue(
                    WithInternalIsolateMixin_1626::isolate(this as *const WithInternalIsolateMixin_1626),
                ),
                &MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        729,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            microtasks_policy::kScoped,
        );
        let mut ran: bool = false;
        {
            let mut scope = rt::room!(MicrotasksScope);
            MicrotasksScope::ctor_Isolate_ptr(
                &raw mut scope,
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)
                    as *mut crate::include::v8_microtask_queue::MicrotaskQueue,
                MicrotasksScope::kRunMicrotasks,
            );
            let _scope = rt::guard(&raw mut scope);
            MicrotaskQueueTest::internal_Enqueue_Lambda_Lambda_ref_126_fb344(
                this as *mut MicrotaskQueueTest,
                &mut MicrotaskQueueTest_MicrotasksScope_Test_TestBody_Lambda { ran: &raw mut ran },
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ran),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        741,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static MicrotaskQueueTest_MicrotasksScope_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_MicrotaskQueueTest_MicrotasksScope_Test_gtest_registering_dummy_() {
    *MicrotaskQueueTest_MicrotasksScope_Test_gtest_registering_dummy_.p() =
        MicrotaskQueueTest_MicrotasksScope_Test::AddToRegistry();
}

impl MicrotaskQueueTest_MicrotasksScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MicrotaskQueueTest::dtor(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest_MicrotasksScope_Test_TestBody_Lambda {
    pub ran: *mut bool,
}

impl MicrotaskQueueTest_MicrotasksScope_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(*(*this).ran),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size_: 58,
                        },
                        737,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *(*this).ran = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_3a511 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_dfa57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_e1899 {
    pub _empty: u8,
}

pub unsafe fn gtest_MicrotaskQueueTest_EvalGenerateName_(
    ret: *mut string,
    info: *const TestParamInfo_MicrotaskQueueTestConfig,
) {
    if AlwaysFalse() {
        internal_TestNotEmpty_Lambda_Lambda_ref_393_71111(
            &internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_3a511 { _empty: 0 },
        );
        let t = make_tuple_2cb3(
            Values_e1a6(
                MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: false },
                MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: true },
                MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: false },
                MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: true },
            ),
            &mut internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_dfa57 { _empty: 0 },
        );
    }
    internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_e1899::call(
        ret,
        &internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_e1899 { _empty: 0 },
        info,
    );
}

impl internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_e1899 {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, info: *const TestParamInfo_MicrotaskQueueTestConfig) {
        string::ctor_0(
            ret,
            if (*info).param.runtime_promise_hook {
                c"runtime".as_ptr() as *const [i8; 8]
            } else {
                c"builtin".as_ptr() as *const [i8; 8]
            } as *const i8,
            rt::zeroed!(allocator_i8),
        );
        let _name = rt::guard(ret);
        string::op_add_assign_i8_ptr(ret, c"_".as_ptr());
        string::op_add_assign_i8_ptr(
            ret,
            if (*info).param.callback_v8_data {
                c"v8data".as_ptr() as *const [i8; 7]
            } else {
                c"rawptr".as_ptr() as *const [i8; 7]
            } as *const i8,
        );
        _name.forget();
    }
}

pub unsafe fn gtest_MicrotaskQueueTest_EvalGenerator_(ret: *mut ParamGenerator_MicrotaskQueueTestConfig) {
    ValueArray_2dd0::to_ParamGenerator_MicrotaskQueueTestConfig_MicrotaskQueueTestConfig(
        ret,
        &Values_e1a6(
            MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: false },
            MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: true },
            MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: false },
            MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: true },
        ),
    );
}

pub static gtest_MicrotaskQueueTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_MicrotaskQueueTest_dummy_() {
    *gtest_MicrotaskQueueTest_dummy_.p() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, string);
        ParameterizedTestSuiteInfo_MicrotaskQueueTest::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_MicrotaskQueueTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    string::ctor_0(t_1.p(), c"MicrotaskQueueTest".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_3.live()
                        },
                        756,
                    );
                    t_2.live()
                },
            ),
            {
                string::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                t_4.live()
            },
            Some(gtest_MicrotaskQueueTest_EvalGenerator_),
            Some(gtest_MicrotaskQueueTest_EvalGenerateName_),
            c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
            756,
        )
    };
}

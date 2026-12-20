// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/shared-heap-unittest.cc

use crate::instance_types;
use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_internal::GB;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_6433_f6433, __Cr_unique_ptr_a019_aa019,
    __Cr_unique_ptr_e90c_ae90c, make_unique_T_712, unique_ptr_0a4d, unique_ptr_0d3f, unique_ptr_0d4a, unique_ptr_0ebf,
    unique_ptr_109b, unique_ptr_15a4, unique_ptr_29e9, unique_ptr_2ab6, unique_ptr_2d2c, unique_ptr_2f17,
    unique_ptr_3034, unique_ptr_3047, unique_ptr_30fb, unique_ptr_3c41, unique_ptr_3ce9, unique_ptr_4899,
    unique_ptr_4f26, unique_ptr_5237, unique_ptr_5b32, unique_ptr_6e48, unique_ptr_72bc, unique_ptr_7f43,
    unique_ptr_8434, unique_ptr_88b0, unique_ptr_8a6f, unique_ptr_9ef7, unique_ptr_ConcurrentThread_StateWithHandle,
    unique_ptr_DeathTest, unique_ptr_a42a, unique_ptr_a44f, unique_ptr_b19a, unique_ptr_b65d, unique_ptr_bc58,
    unique_ptr_c13a, unique_ptr_c440, unique_ptr_cdea, unique_ptr_d50d, unique_ptr_d842, unique_ptr_d8df,
    unique_ptr_e443, unique_ptr_f234,
};
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, __Cr_optional_695cf, __optional_move_base_HandleScope_0,
    __optional_move_base_IsolateWrapper_0,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    vector_1232, vector_1f53, vector_8754, vector_Handle_FixedArray, vector_c4de, vector_e6d1, vector_f8b4, vector_f940,
};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{HeapObjectSizeTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_cba87};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, NEW_SPACE, SHARED_TRUSTED_SPACE, TRUSTED_SPACE, allocation_type,
    garbage_collection_reason, garbage_collector, kMaxRegularHeapObjectSize, kTaggedSize,
};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::heap::parked_scope::{ParkedScope, ParkingSemaphore, ParkingThread};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::PumpMessageLoop;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, TrustedFixedArray, kDefaultMode};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::IsTrustedByteArray_Tagged_HeapObject;
use crate::src::objects::objects::kVariableSizeSentinel;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::value_type::{CanonicalTypeIndex, TypeIndex};
use crate::test_::common::noop_bytecode_verifier::NoOpBytecodeVerifier;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_1acb, make_unique_26d5, make_unique_2e35, make_unique_336d, make_unique_79e8,
    make_unique_SharedMapSpaceAllocationThread_0, make_unique_SharedOldSpaceAllocationThread_0, make_unique_b613,
    make_unique_b727, make_unique_ce7a, make_unique_e5df,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_usize, CmpHelperGT_GCEpoch_GCEpoch,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_0a85, GetTypeId_8589, GetTypeId_SharedHeapNoClientsTest, GetTypeId_TestJSSharedMemoryWithIsolate,
    GetTypeId_af5f, GetTypeId_cf03, GetTypeId_d391, GetTypeId_f95c,
};
use crate::test_::unittests::heap::heap_utils::{
    InvokeMajorGC, InvokeMinorGC, ManualGCScope, WithHeapInternals_TestJSSharedMemoryWithIsolate,
};
use crate::test_::unittests::test_utils::{
    IsolateWrapper, TestJSSharedMemoryWithNativeContext, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithIsolateMixin_SharedHeapEmptyTestPlatform, WithIsolateMixin_TestJSSharedMemoryWithPlatform,
    WithIsolateScopeMixin, WithJSSharedMemoryFeatureFlagsMixin_Test, kNoCounters,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_280e, SuiteApiResolver_49f8, SuiteApiResolver_65dd,
    SuiteApiResolver_6d26, SuiteApiResolver_TestJSSharedMemoryWithIsolate, SuiteApiResolver_e031, TestFactoryBase,
    TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapNoClientsTest {
    pub base: WithDefaultPlatformMixin<WithJSSharedMemoryFeatureFlagsMixin_Test>,
    pub shared_space_isolate_: *mut Isolate,
    pub shared_space_isolate_wrapper: __Cr_optional_695cf<IsolateWrapper, __optional_move_base_IsolateWrapper_0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapNoClientsTest_vtable {
    pub destroy: unsafe fn(*mut SharedHeapNoClientsTest),
    pub delete: unsafe fn(*mut SharedHeapNoClientsTest),
    pub SetUp: unsafe fn(*mut SharedHeapNoClientsTest),
    pub TearDown: unsafe fn(*mut SharedHeapNoClientsTest),
    pub TestBody: unsafe fn(*mut SharedHeapNoClientsTest),
    pub Setup: unsafe fn(*mut SharedHeapNoClientsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapNoClientsTest_VTABLE: rt::Const<(rt::VTable<SharedHeapNoClientsTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedHeapNoClientsTest_vtable {
            destroy: SharedHeapNoClientsTest::dtor,
            delete: |p0| unsafe {
                SharedHeapNoClientsTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SharedHeapNoClientsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<WithJSSharedMemoryFeatureFlagsMixin_Test>::v8_ctor_49523(
            this as *mut WithDefaultPlatformMixin<WithJSSharedMemoryFeatureFlagsMixin_Test>,
        );
        *(this as *mut *const rt::Table) = &raw const SharedHeapNoClientsTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_space_isolate_wrapper =
            __Cr_optional_695cf::<IsolateWrapper, __optional_move_base_IsolateWrapper_0>::__Cr_new_5e35f();
        __Cr_optional_695cf::<IsolateWrapper, __optional_move_base_IsolateWrapper_0>::emplace_CountersMode_0(
            &raw mut (*this).shared_space_isolate_wrapper,
            &mut kNoCounters,
        );
        (*this).shared_space_isolate_ = IsolateWrapper::i_isolate(__Cr_optional_695cf::<
            IsolateWrapper,
            __optional_move_base_IsolateWrapper_0,
        >::__Cr_op_arrow_85e75(
            &raw mut (*this).shared_space_isolate_wrapper
        ));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const SharedHeapNoClientsTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_space_isolate_ = std::ptr::null_mut::<Isolate>();
        __Cr_optional_695cf::<IsolateWrapper, __optional_move_base_IsolateWrapper_0>::__Cr_dtor_87558(
            &raw mut (*this).shared_space_isolate_wrapper,
        );
        WithDefaultPlatformMixin::<WithJSSharedMemoryFeatureFlagsMixin_Test>::v8_dtor_10a4d(
            this as *mut WithDefaultPlatformMixin<WithJSSharedMemoryFeatureFlagsMixin_Test>,
        );
    }

    #[inline]
    pub unsafe fn i_shared_space_isolate(this: *mut Self) -> *mut Isolate { (*this).shared_space_isolate_ }
}

pub const kDefaultNumIterations: i32 = 2000;

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_d415d(
    callback: SharedTrustedSpaceAllocationThread_Run_Lambda,
) {
    rt::local!(isolate_wrapper, IsolateWrapper);
    IsolateWrapper::ctor(isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    SharedTrustedSpaceAllocationThread_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_8542e(
    callback: SharedLargeOldSpaceAllocationThread_Run_Lambda,
) {
    rt::local!(isolate_wrapper, IsolateWrapper);
    IsolateWrapper::ctor(isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    SharedLargeOldSpaceAllocationThread_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_82361(
    callback: SharedTrustedLargeObjectSpaceAllocationThread_Run_Lambda,
) {
    rt::local!(isolate_wrapper, IsolateWrapper);
    IsolateWrapper::ctor(isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    SharedTrustedLargeObjectSpaceAllocationThread_Run_Lambda::call(
        &raw const callback,
        client_isolate,
        i_client_isolate,
    );
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_202b3(
    callback: TrustedToSharedTrustedPointerOnClient_Run_Lambda,
) {
    rt::local!(isolate_wrapper, IsolateWrapper);
    IsolateWrapper::ctor(isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    TrustedToSharedTrustedPointerOnClient_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_83f0d(
    callback: SharedMapSpaceAllocationThread_Run_Lambda,
) {
    rt::local!(isolate_wrapper, IsolateWrapper);
    IsolateWrapper::ctor(isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    SharedMapSpaceAllocationThread_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_677ca(callback: AllocateInSharedHeap_Lambda) {
    rt::local!(isolate_wrapper, IsolateWrapper);
    IsolateWrapper::ctor(isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    AllocateInSharedHeap_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_03403(
    callback: SharedOldSpaceAllocationThread_Run_Lambda,
) {
    rt::local!(isolate_wrapper, IsolateWrapper);
    IsolateWrapper::ctor(isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    SharedOldSpaceAllocationThread_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_18552(
    callback: SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_TestBody_Lambda,
) {
    rt::local!(isolate_wrapper, IsolateWrapper);
    IsolateWrapper::ctor(isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_TestBody_Lambda::call(
        &raw const callback,
        client_isolate,
        i_client_isolate,
    );
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_fb09c(
    callback: PrepareSharedCanonicalTypeThread_Run_Lambda,
) {
    rt::local!(isolate_wrapper, IsolateWrapper);
    IsolateWrapper::ctor(isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    PrepareSharedCanonicalTypeThread_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedOldSpaceAllocationThread {
    pub base: ParkingThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedOldSpaceAllocationThread_vtable {
    pub destroy: unsafe fn(*mut SharedOldSpaceAllocationThread),
    pub delete: unsafe fn(*mut SharedOldSpaceAllocationThread),
    pub Run: unsafe fn(*mut SharedOldSpaceAllocationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SharedOldSpaceAllocationThread),
    pub Dispatch: unsafe fn(*mut SharedOldSpaceAllocationThread),
}

pub static SharedOldSpaceAllocationThread_VTABLE: rt::Const<(rt::VTable<SharedOldSpaceAllocationThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedOldSpaceAllocationThread_vtable {
            destroy: SharedOldSpaceAllocationThread::dtor,
            delete: |p0| unsafe {
                SharedOldSpaceAllocationThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: SharedOldSpaceAllocationThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl SharedOldSpaceAllocationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"SharedOldSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedOldSpaceAllocationThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_03403(SharedOldSpaceAllocationThread_Run_Lambda {
            _empty: 0,
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedOldSpaceAllocationThread_Run_Lambda {
    pub _empty: u8,
}

impl SharedOldSpaceAllocationThread_Run_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        client_isolate: *mut crate::include::v8_isolate::Isolate,
        i_client_isolate: *mut Isolate,
    ) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        for _ in 0..kDefaultNumIterations {
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                10,
                allocation_type::kSharedOld,
                AllocationHint::new(),
            );
        }
        InvokeMajorGC(i_client_isolate);
        PumpMessageLoop(V8::GetCurrentPlatform(), client_isolate, message_loop_behavior::kDoNotWait);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_vtable {
        destroy: SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_56db0(
            Isolate::main_thread_local_isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
            SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_test_info_() {
    *SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c440);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationInSharedOldSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_c440::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test>>(
                    TestFactoryImpl::<SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test>::internal_new_ad051(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        let mut threads = vector_c4de::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        for _ in 0..kThreads {
            let mut thread = make_unique_SharedOldSpaceAllocationThread_0();
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_c4de::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        ParkingThread::ParkedJoinAll_184c(parked, &raw const threads);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test {
    pub base: WithHeapInternals_TestJSSharedMemoryWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test),
    pub delete: unsafe fn(*mut SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test_vtable {
        destroy: SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithHeapInternals_TestJSSharedMemoryWithIsolate::internal_ctor_447a8(
            this as *mut WithHeapInternals_TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(
            Isolate::is_shared_space_isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>
                )
            ),
            V8_Fatal,
            c"i_isolate()->is_shared_space_isolate()"
        );
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        WithHeapInternals_TestJSSharedMemoryWithIsolate::SimulateFullSpace(Heap::shared_trusted_space(
            WithHeapInternals_TestJSSharedMemoryWithIsolate::heap(
                this as *const WithHeapInternals_TestJSSharedMemoryWithIsolate,
            ),
        ) as *mut PagedSpace);
        WithHeapInternals_TestJSSharedMemoryWithIsolate::SetForceGCOnNextAllocation(
            this as *mut WithHeapInternals_TestJSSharedMemoryWithIsolate,
            true,
        );
        let initial_gc_count = Heap::gc_count(WithHeapInternals_TestJSSharedMemoryWithIsolate::heap(
            this as *const WithHeapInternals_TestJSSharedMemoryWithIsolate,
        ));
        let array = DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
                Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                )) as *mut FactoryBase<Factory>,
                16,
                allocation_type::kSharedTrusted,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            BaseSpace::identity(BasePage::owner(MemoryChunk::Metadata(
                MemoryChunk::FromHeapObject::<TrustedByteArray>(array.internal_op_deref_const_6bcd5()),
            ))),
            SHARED_TRUSTED_SPACE,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"MemoryChunk::FromHeapObject(*array)->Metadata()->owner()->identity() == SHARED_TRUSTED_SPACE"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_GCEpoch_GCEpoch(
                &raw mut gtest_ar,
                c"heap()->gc_count()".as_ptr(),
                c"initial_gc_count".as_ptr(),
                &Heap::gc_count(WithHeapInternals_TestJSSharedMemoryWithIsolate::heap(
                    this as *const WithHeapInternals_TestJSSharedMemoryWithIsolate,
                )),
                &raw const initial_gc_count,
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
                        c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test_test_info_() {
    *SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5237);
        string::ctor_0(t_1.p(), c"SharedHeapTestWithInternals".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"AllocationGCInSharedTrustedSpaceOnMainIsolate".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 108);
            t_2.live()
        }, GetTypeId_cf03(), SuiteApiResolver::<WithHeapInternals_TestJSSharedMemoryWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 108), SuiteApiResolver::<WithHeapInternals_TestJSSharedMemoryWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 108), unique_ptr_5237::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test>>(TestFactoryImpl::<SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test>::internal_new_5327b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithHeapInternals_TestJSSharedMemoryWithIsolate::internal_dtor_61e9f(
            this as *mut WithHeapInternals_TestJSSharedMemoryWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpaceAllocationThread {
    pub base: ParkingThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpaceAllocationThread_vtable {
    pub destroy: unsafe fn(*mut SharedTrustedSpaceAllocationThread),
    pub delete: unsafe fn(*mut SharedTrustedSpaceAllocationThread),
    pub Run: unsafe fn(*mut SharedTrustedSpaceAllocationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SharedTrustedSpaceAllocationThread),
    pub Dispatch: unsafe fn(*mut SharedTrustedSpaceAllocationThread),
}

pub static SharedTrustedSpaceAllocationThread_VTABLE: rt::Const<(
    rt::VTable<SharedTrustedSpaceAllocationThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedTrustedSpaceAllocationThread_vtable {
        destroy: SharedTrustedSpaceAllocationThread::dtor,
        delete: |p0| unsafe {
            SharedTrustedSpaceAllocationThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: SharedTrustedSpaceAllocationThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl SharedTrustedSpaceAllocationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"SharedTrustedSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedTrustedSpaceAllocationThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_d415d(SharedTrustedSpaceAllocationThread_Run_Lambda {
            _empty: 0,
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpaceAllocationThread_Run_Lambda {
    pub _empty: u8,
}

impl SharedTrustedSpaceAllocationThread_Run_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        client_isolate: *mut crate::include::v8_isolate::Isolate,
        i_client_isolate: *mut Isolate,
    ) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        for _ in 0..2000i32 {
            FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                10,
                allocation_type::kSharedTrusted,
            );
        }
        InvokeMajorGC(i_client_isolate);
        PumpMessageLoop(V8::GetCurrentPlatform(), client_isolate, message_loop_behavior::kDoNotWait);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_vtable {
        destroy: SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_b244c(
            Isolate::main_thread_local_isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
            SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_test_info_() {
    *SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8434);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationInSharedTrustedSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                151,
            ),
            unique_ptr_8434::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test,
                >::internal_new_479a5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        let mut threads = vector_f8b4::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        for _ in 0..kThreads {
            let mut thread = make_unique_79e8();
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_f8b4::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        ParkingThread::ParkedJoinAll_93ca(parked, &raw const threads);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeOldSpaceAllocationThread {
    pub base: ParkingThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeOldSpaceAllocationThread_vtable {
    pub destroy: unsafe fn(*mut SharedLargeOldSpaceAllocationThread),
    pub delete: unsafe fn(*mut SharedLargeOldSpaceAllocationThread),
    pub Run: unsafe fn(*mut SharedLargeOldSpaceAllocationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SharedLargeOldSpaceAllocationThread),
    pub Dispatch: unsafe fn(*mut SharedLargeOldSpaceAllocationThread),
}

pub static SharedLargeOldSpaceAllocationThread_VTABLE: rt::Const<(
    rt::VTable<SharedLargeOldSpaceAllocationThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedLargeOldSpaceAllocationThread_vtable {
        destroy: SharedLargeOldSpaceAllocationThread::dtor,
        delete: |p0| unsafe {
            SharedLargeOldSpaceAllocationThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: SharedLargeOldSpaceAllocationThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl SharedLargeOldSpaceAllocationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"SharedOldSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedLargeOldSpaceAllocationThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_8542e(SharedLargeOldSpaceAllocationThread_Run_Lambda {
            _empty: 0,
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeOldSpaceAllocationThread_Run_Lambda {
    pub _empty: u8,
}

impl SharedLargeOldSpaceAllocationThread_Run_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        client_isolate: *mut crate::include::v8_isolate::Isolate,
        i_client_isolate: *mut Isolate,
    ) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        let kNumIterations: i32 = 50;
        for _ in 0..kNumIterations {
            let _inner_scope = rt::scoped(HandleScope::new(i_client_isolate));
            let fixed_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                    (kMaxRegularHeapObjectSize / kTaggedSize) as u32,
                    allocation_type::kSharedOld,
                    AllocationHint::new(),
                ),
            );
            rt::check!(
                BasePage::is_large(BasePage::FromHeapObject_Isolate_ptr(
                    i_client_isolate,
                    fixed_array.internal_op_deref_const_6bcd5().base
                )),
                V8_Fatal,
                c"BasePage::FromHeapObject(i_client_isolate, *fixed_array) ->is_large()"
            );
        }
        InvokeMajorGC(i_client_isolate);
        PumpMessageLoop(V8::GetCurrentPlatform(), client_isolate, message_loop_behavior::kDoNotWait);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_vtable {
        destroy: SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_5016b(
            Isolate::main_thread_local_isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
            SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_test_info_() {
    *SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ebf);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationInSharedLargeOldSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    200,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                200,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                200,
            ),
            unique_ptr_0ebf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test,
                >::internal_new_1c34d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        let mut threads = vector_f940::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        for _ in 0..kThreads {
            let mut thread = make_unique_336d();
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_f940::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        ParkingThread::ParkedJoinAll_2f18(parked, &raw const threads);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpaceAllocationThread {
    pub base: ParkingThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpaceAllocationThread_vtable {
    pub destroy: unsafe fn(*mut SharedTrustedLargeObjectSpaceAllocationThread),
    pub delete: unsafe fn(*mut SharedTrustedLargeObjectSpaceAllocationThread),
    pub Run: unsafe fn(*mut SharedTrustedLargeObjectSpaceAllocationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SharedTrustedLargeObjectSpaceAllocationThread),
    pub Dispatch: unsafe fn(*mut SharedTrustedLargeObjectSpaceAllocationThread),
}

pub static SharedTrustedLargeObjectSpaceAllocationThread_VTABLE: rt::Const<(
    rt::VTable<SharedTrustedLargeObjectSpaceAllocationThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedTrustedLargeObjectSpaceAllocationThread_vtable {
        destroy: SharedTrustedLargeObjectSpaceAllocationThread::dtor,
        delete: |p0| unsafe {
            SharedTrustedLargeObjectSpaceAllocationThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: SharedTrustedLargeObjectSpaceAllocationThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl SharedTrustedLargeObjectSpaceAllocationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"SharedTrustedLargeObjectSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedTrustedLargeObjectSpaceAllocationThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_82361(
            SharedTrustedLargeObjectSpaceAllocationThread_Run_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpaceAllocationThread_Run_Lambda {
    pub _empty: u8,
}

impl SharedTrustedLargeObjectSpaceAllocationThread_Run_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        client_isolate: *mut crate::include::v8_isolate::Isolate,
        i_client_isolate: *mut Isolate,
    ) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        let kNumIterations: i32 = 50;
        for _ in 0..kNumIterations {
            let _inner_scope = rt::scoped(HandleScope::new(i_client_isolate));
            let fixed_array = DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
                    Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                    kMaxRegularHeapObjectSize as u32,
                    allocation_type::kSharedTrusted,
                ),
            );
            rt::check!(
                BasePage::is_large(BasePage::FromHeapObject_Isolate_ptr(
                    i_client_isolate,
                    fixed_array.internal_op_deref_const_6bcd5().base
                )),
                V8_Fatal,
                c"BasePage::FromHeapObject(i_client_isolate, *fixed_array) ->is_large()"
            );
        }
        InvokeMajorGC(i_client_isolate);
        PumpMessageLoop(V8::GetCurrentPlatform(), client_isolate, message_loop_behavior::kDoNotWait);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_vtable {
        destroy: SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_8fe7b(
            Isolate::main_thread_local_isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
            SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_test_info_() {
    *SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_72bc);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationInSharedTrustedLargeObjectSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                249,
            ),
            unique_ptr_72bc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test,
                >::internal_new_1378d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        let mut threads = vector_1232::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        for _ in 0..kThreads {
            let mut thread = make_unique_b613();
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_1232::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        ParkingThread::ParkedJoinAll_240d(parked, &raw const threads);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_TrustedToSharedTrustedPointer_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_TrustedToSharedTrustedPointer_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointer_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointer_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointer_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointer_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointer_Test),
    pub Setup:
        unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_TrustedToSharedTrustedPointer_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_TrustedToSharedTrustedPointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_TrustedToSharedTrustedPointer_Test_vtable {
        destroy: SharedHeapTest_TrustedToSharedTrustedPointer_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_TrustedToSharedTrustedPointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_TrustedToSharedTrustedPointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_TrustedToSharedTrustedPointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_TrustedToSharedTrustedPointer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool = DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
                factory as *mut FactoryBase<Factory>,
                0,
                allocation_type::kTrusted,
            ),
        );
        let handler_table = DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
                factory as *mut FactoryBase<Factory>,
                3,
                allocation_type::kSharedTrusted,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            BaseSpace::identity(BasePage::owner(MemoryChunk::Metadata(
                MemoryChunk::FromHeapObject::<TrustedByteArray>(handler_table.internal_op_deref_const_6bcd5()),
            ))),
            SHARED_TRUSTED_SPACE,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"MemoryChunk::FromHeapObject(*handler_table) ->Metadata() ->owner() ->identity() == SHARED_TRUSTED_SPACE"
        );
        // Use random bytes here since we don't ever run the bytecode.
        let kRawBytesSize = size_of::<[u8; 4]>() as i32;
        let kFrameSize: i32 = 32;
        let kParameterCount: u16 = 2;
        let kMaxArguments: u16 = 0;
        let bc =
            FactoryBase::<Factory>::internal_NewBytecodeArray_i32_u8_ptr_i32_u16_u16_DirectHandle_TrustedFixe_d8286(
                factory as *mut FactoryBase<Factory>,
                kRawBytesSize,
                SharedHeapTest_TrustedToSharedTrustedPointer_Test_TestBody_kRawBytes.p() as *const u8,
                kFrameSize,
                kParameterCount,
                kMaxArguments,
                constant_pool,
                handler_table,
            );
        // We still need to verify the bytecode, otherwise the bytecode array won't
        // be published (be sandbox-accessible), causing the GC to be surprised. We
        // use a no-op verifier here since this test uses invalid bytecode.
        NoOpBytecodeVerifier::Verify(
            IsolateForSandbox::new_Isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
            bc,
        );
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            BaseSpace::identity(BasePage::owner(MemoryChunk::Metadata(MemoryChunk::FromHeapObject::<BytecodeArray>(
                bc.internal_op_deref_const_a21ff(),
            )))),
            TRUSTED_SPACE,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"MemoryChunk::FromHeapObject(*bc)->Metadata()->owner()->identity() == TRUSTED_SPACE"
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            isolate,
        );
    }
}

pub static SharedHeapTest_TrustedToSharedTrustedPointer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_TrustedToSharedTrustedPointer_Test_test_info_() {
    *SharedHeapTest_TrustedToSharedTrustedPointer_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e90c_ae90c);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrustedToSharedTrustedPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                268,
            ),
            __Cr_unique_ptr_e90c_ae90c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedHeapTest_TrustedToSharedTrustedPointer_Test>>(
                    TestFactoryImpl::<SharedHeapTest_TrustedToSharedTrustedPointer_Test>::internal_new_9c75c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_TrustedToSharedTrustedPointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

/// Use random bytes here since we don't ever run the bytecode.
pub static SharedHeapTest_TrustedToSharedTrustedPointer_Test_TestBody_kRawBytes: rt::Const<[u8; 4]> =
    rt::Const::new([1, 2, 3, 4]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedToSharedTrustedPointerOnClient {
    pub base: ParkingThread,
    pub sema_ready_: *mut ParkingSemaphore,
    pub sema_done_: *mut ParkingSemaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedToSharedTrustedPointerOnClient_vtable {
    pub destroy: unsafe fn(*mut TrustedToSharedTrustedPointerOnClient),
    pub delete: unsafe fn(*mut TrustedToSharedTrustedPointerOnClient),
    pub Run: unsafe fn(*mut TrustedToSharedTrustedPointerOnClient),
    pub NotifyStartedAndDispatch: unsafe fn(*mut TrustedToSharedTrustedPointerOnClient),
    pub Dispatch: unsafe fn(*mut TrustedToSharedTrustedPointerOnClient),
}

pub static TrustedToSharedTrustedPointerOnClient_VTABLE: rt::Const<(
    rt::VTable<TrustedToSharedTrustedPointerOnClient_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrustedToSharedTrustedPointerOnClient_vtable {
        destroy: TrustedToSharedTrustedPointerOnClient::dtor,
        delete: |p0| unsafe {
            TrustedToSharedTrustedPointerOnClient::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: TrustedToSharedTrustedPointerOnClient::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl TrustedToSharedTrustedPointerOnClient {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, sem_ready: *mut ParkingSemaphore, sema_done: *mut ParkingSemaphore) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"TrustedToSharedTrustedPointerOnClient".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const TrustedToSharedTrustedPointerOnClient_VTABLE.0.0.slots as *const rt::Table;
        (*this).sema_ready_ = sem_ready;
        (*this).sema_done_ = sema_done;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_202b3(
            TrustedToSharedTrustedPointerOnClient_Run_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedToSharedTrustedPointerOnClient_Run_Lambda {
    pub this_: *mut TrustedToSharedTrustedPointerOnClient,
}

impl TrustedToSharedTrustedPointerOnClient_Run_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        client_isolate: *mut crate::include::v8_isolate::Isolate,
        i_client_isolate: *mut Isolate,
    ) {
        let factory = Isolate::factory(i_client_isolate);
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        let keep_alive_bc: DirectHandle<BytecodeArray> = {
            let mut nested_scope = HandleScope::new(i_client_isolate);
            let _nested_scope = rt::guard(&raw mut nested_scope);
            let constant_pool = DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
                    factory as *mut FactoryBase<Factory>,
                    0,
                    allocation_type::kTrusted,
                ),
            );
            let handler_table = DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
                    factory as *mut FactoryBase<Factory>,
                    3,
                    allocation_type::kSharedTrusted,
                ),
            );
            let _cmp = base_CmpEQImpl_T_T_424_cba87(
                BaseSpace::identity(BasePage::owner(MemoryChunk::Metadata(MemoryChunk::FromHeapObject::<
                    TrustedByteArray,
                >(
                    handler_table.internal_op_deref_const_6bcd5(),
                )))),
                SHARED_TRUSTED_SPACE,
            );
            rt::check!(_cmp, V8_Fatal, c"MemoryChunk::FromHeapObject(*handler_table) ->Metadata() ->owner() ->identity() == SHARED_TRUSTED_SPACE");
            // Use random bytes here since we don't ever run the bytecode.
            let kRawBytesSize = size_of::<[u8; 4]>() as i32;
            let kFrameSize: i32 = 32;
            let kParameterCount: u16 = 2;
            let kMaxArguments: u16 = 0;
            let bc =
                FactoryBase::<Factory>::internal_NewBytecodeArray_i32_u8_ptr_i32_u16_u16_DirectHandle_TrustedFixe_d8286(
                    factory as *mut FactoryBase<Factory>,
                    kRawBytesSize,
                    TrustedToSharedTrustedPointerOnClient_Run_Lambda_call_kRawBytes.p() as *const u8,
                    kFrameSize,
                    kParameterCount,
                    kMaxArguments,
                    constant_pool,
                    handler_table,
                );
            DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(HandleScope::internal_CloseAndEscape_T_254_d0f9d::<
                BytecodeArray,
            >(&raw mut nested_scope, bc))
        };
        Semaphore::Signal((*(*this).this_).sema_ready_ as *mut Semaphore);
        ParkingSemaphore::ParkedWait_LocalIsolate_ptr(
            (*(*this).this_).sema_done_,
            Isolate::main_thread_local_isolate(i_client_isolate),
        );
        let handler_table =
            BytecodeArray::handler_table(keep_alive_bc.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        rt::check!(
            IsTrustedByteArray_Tagged_HeapObject(handler_table.base),
            V8_Fatal,
            c"IsTrustedByteArray(handler_table)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                handler_table.op_arrow() as *const TrustedFixedArrayBase,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"handler_table->length().value() == 3u");
        PumpMessageLoop(V8::GetCurrentPlatform(), client_isolate, message_loop_behavior::kDoNotWait);
    }
}

/// Use random bytes here since we don't ever run the bytecode.
pub static TrustedToSharedTrustedPointerOnClient_Run_Lambda_call_kRawBytes: rt::Const<[u8; 4]> =
    rt::Const::new([1, 2, 3, 4]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test_vtable {
        destroy: SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut threads = vector_1f53::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        rt::local!(sema_ready, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_ready, 0);
        let _sema_ready = rt::guard(sema_ready);
        rt::local!(sema_done, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_done, 0);
        let _sema_done = rt::guard(sema_done);
        for _ in 0..kThreads {
            let mut thread = make_unique_1acb(sema_ready, sema_done);
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_1f53::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        let local_isolate = Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
            WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        ));
        for _ in 0..kThreads {
            ParkingSemaphore::ParkedWait_LocalIsolate_ptr(sema_ready, local_isolate);
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            ),
        );
        for _ in 0..kThreads {
            Semaphore::Signal(sema_done as *mut Semaphore);
        }
        ParkingThread::ParkedJoinAll_7977(local_isolate, &raw const threads);
    }
}

pub static SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test_test_info_() {
    *SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c41);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrustedToSharedTrustedPointerOnClient".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    364,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                364,
            ),
            unique_ptr_3c41::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test,
                >::internal_new_fcdcf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMapSpaceAllocationThread {
    pub base: ParkingThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMapSpaceAllocationThread_vtable {
    pub destroy: unsafe fn(*mut SharedMapSpaceAllocationThread),
    pub delete: unsafe fn(*mut SharedMapSpaceAllocationThread),
    pub Run: unsafe fn(*mut SharedMapSpaceAllocationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SharedMapSpaceAllocationThread),
    pub Dispatch: unsafe fn(*mut SharedMapSpaceAllocationThread),
}

pub static SharedMapSpaceAllocationThread_VTABLE: rt::Const<(rt::VTable<SharedMapSpaceAllocationThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedMapSpaceAllocationThread_vtable {
            destroy: SharedMapSpaceAllocationThread::dtor,
            delete: |p0| unsafe {
                SharedMapSpaceAllocationThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: SharedMapSpaceAllocationThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl SharedMapSpaceAllocationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"SharedMapSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedMapSpaceAllocationThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_83f0d(SharedMapSpaceAllocationThread_Run_Lambda {
            _empty: 0,
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMapSpaceAllocationThread_Run_Lambda {
    pub _empty: u8,
}

impl SharedMapSpaceAllocationThread_Run_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        client_isolate: *mut crate::include::v8_isolate::Isolate,
        i_client_isolate: *mut Isolate,
    ) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        for _ in 0..kDefaultNumIterations {
            Factory::NewContextlessMap(
                Isolate::factory(i_client_isolate),
                instance_types::NATIVE_CONTEXT_TYPE,
                kVariableSizeSentinel,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kSharedMap,
            );
        }
        InvokeMajorGC(i_client_isolate);
        PumpMessageLoop(V8::GetCurrentPlatform(), client_isolate, message_loop_behavior::kDoNotWait);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_vtable {
        destroy: SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_b183a(
            Isolate::main_thread_local_isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
            SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_test_info_() {
    *SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_30fb);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationInSharedMapSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    419,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                419,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                419,
            ),
            unique_ptr_30fb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test>>(
                    TestFactoryImpl::<SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test>::internal_new_b1397(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        let mut threads = vector_e6d1::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        for _ in 0..kThreads {
            let mut thread = make_unique_SharedMapSpaceAllocationThread_0();
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_e6d1::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        ParkingThread::ParkedJoinAll_0a68(parked, &raw const threads);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test {
    pub base: SharedHeapNoClientsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test),
    pub delete: unsafe fn(*mut SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test),
    pub SetUp: unsafe fn(*mut SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test),
    pub TearDown: unsafe fn(*mut SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test),
    pub TestBody: unsafe fn(*mut SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test_vtable {
        destroy: SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapNoClientsTest::ctor(this as *mut SharedHeapNoClientsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Set a "current isolate" so we can access pointer tables etc during GC.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(SharedHeapNoClientsTest::i_shared_space_isolate(
            this as *mut SharedHeapNoClientsTest,
        )));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(
            SharedHeapNoClientsTest::i_shared_space_isolate(this as *mut SharedHeapNoClientsTest),
        ));
        InvokeMajorGC(SharedHeapNoClientsTest::i_shared_space_isolate(this as *mut SharedHeapNoClientsTest));
    }
}

pub static SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test_test_info_() {
    *SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ab6);
        string::ctor_0(t_1.p(), c"SharedHeapNoClientsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedCollectionWithoutClients".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    435,
                );
                t_2.live()
            },
            GetTypeId_SharedHeapNoClientsTest(),
            SuiteApiResolver::<SharedHeapNoClientsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                435,
            ),
            SuiteApiResolver::<SharedHeapNoClientsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                435,
            ),
            unique_ptr_2ab6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test>,
                >(TestFactoryImpl::<
                    SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test,
                >::internal_new_45a7d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapNoClientsTest_SharedCollectionWithoutClients_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedHeapNoClientsTest::dtor(this as *mut SharedHeapNoClientsTest); }
}

pub unsafe fn AllocateInSharedHeap(iterations: i32) {
    local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_677ca(AllocateInSharedHeap_Lambda { iterations });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateInSharedHeap_Lambda {
    pub iterations: i32,
}

impl AllocateInSharedHeap_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        client_isolate: *mut crate::include::v8_isolate::Isolate,
        i_client_isolate: *mut Isolate,
    ) {
        let _outer_scope = rt::scoped(HandleScope::new(i_client_isolate));
        let mut arrays_in_handles = vector_Handle_FixedArray::new();
        let _arrays_in_handles = rt::guard(&raw mut arrays_in_handles);
        let kKeptAliveInHandle: i32 = 1000;
        let kKeptAliveInHeap: i32 = 100;
        let arrays_in_heap = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                kKeptAliveInHeap as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        for i in 0..kDefaultNumIterations.wrapping_mul((*this).iterations) {
            let mut scope = HandleScope::new(i_client_isolate);
            let _scope = rt::guard(&raw mut scope);
            let array = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                100,
                allocation_type::kSharedOld,
                AllocationHint::new(),
            );
            if i < kKeptAliveInHandle {
                // Keep some of those arrays alive across GCs through handles.
                vector_Handle_FixedArray::__Cr_push_back_T_780bf(
                    &raw mut arrays_in_handles,
                    HandleScope::internal_CloseAndEscape_T_254_d0f9d::<FixedArray>(&raw mut scope, array),
                );
            }
            if i < kKeptAliveInHeap {
                // Keep some of those arrays alive across GCs through client heap
                // references.
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    arrays_in_heap.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(array.internal_op_deref_const_a21ff().base.base),
                    kDefaultMode,
                );
            }
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                100,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
        }
        let mut begin_1 = vector_Handle_FixedArray::begin(&raw mut arrays_in_handles);
        let end_1 = vector_Handle_FixedArray::end(&raw mut arrays_in_handles);
        while !__Cr_op_eq_T_T_bc68b::<Handle<FixedArray>>(begin_1, end_1) {
            let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(*begin_1.op_deref());
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                )),
                100,
            );
            rt::check!(_cmp, V8_Fatal, c"array->length().value() == 100u");
            __wrap_iter::<*mut Handle<FixedArray>>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        for i in 0..kKeptAliveInHeap {
            let array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    arrays_in_heap.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                    array.op_arrow() as *const FixedArrayBase
                )),
                100,
            );
            rt::check!(_cmp, V8_Fatal, c"array->length().value() == 100u");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_SharedCollectionWithOneClient_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_SharedCollectionWithOneClient_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_SharedCollectionWithOneClient_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_SharedCollectionWithOneClient_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_SharedCollectionWithOneClient_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_SharedCollectionWithOneClient_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_SharedCollectionWithOneClient_Test),
    pub Setup:
        unsafe fn(*mut SharedHeapTest_SharedCollectionWithOneClient_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_SharedCollectionWithOneClient_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_SharedCollectionWithOneClient_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_SharedCollectionWithOneClient_Test_vtable {
        destroy: SharedHeapTest_SharedCollectionWithOneClient_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_SharedCollectionWithOneClient_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_SharedCollectionWithOneClient_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_SharedCollectionWithOneClient_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_SharedCollectionWithOneClient_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<usize>::Set_usize(&raw mut (*v8_flags.p()).max_old_space_size, 8);
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_78234(
            Isolate::main_thread_local_isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
            SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static SharedHeapTest_SharedCollectionWithOneClient_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_SharedCollectionWithOneClient_Test_test_info_() {
    *SharedHeapTest_SharedCollectionWithOneClient_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a4d);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedCollectionWithOneClient".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    482,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                482,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                482,
            ),
            unique_ptr_0a4d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedHeapTest_SharedCollectionWithOneClient_Test>>(
                    TestFactoryImpl::<SharedHeapTest_SharedCollectionWithOneClient_Test>::internal_new_f185e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_SharedCollectionWithOneClient_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SharedHeapTest_SharedCollectionWithOneClient_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { AllocateInSharedHeap(100); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFixedArrayAllocationThread {
    pub base: ParkingThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFixedArrayAllocationThread_vtable {
    pub destroy: unsafe fn(*mut SharedFixedArrayAllocationThread),
    pub delete: unsafe fn(*mut SharedFixedArrayAllocationThread),
    pub Run: unsafe fn(*mut SharedFixedArrayAllocationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SharedFixedArrayAllocationThread),
    pub Dispatch: unsafe fn(*mut SharedFixedArrayAllocationThread),
}

pub static SharedFixedArrayAllocationThread_VTABLE: rt::Const<(rt::VTable<SharedFixedArrayAllocationThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedFixedArrayAllocationThread_vtable {
            destroy: SharedFixedArrayAllocationThread::dtor,
            delete: |p0| unsafe {
                SharedFixedArrayAllocationThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: SharedFixedArrayAllocationThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl SharedFixedArrayAllocationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"SharedFixedArrayAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedFixedArrayAllocationThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { AllocateInSharedHeap(5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_SharedCollectionWithMultipleClients_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_SharedCollectionWithMultipleClients_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_SharedCollectionWithMultipleClients_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_SharedCollectionWithMultipleClients_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_SharedCollectionWithMultipleClients_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_SharedCollectionWithMultipleClients_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_SharedCollectionWithMultipleClients_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTest_SharedCollectionWithMultipleClients_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_SharedCollectionWithMultipleClients_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_SharedCollectionWithMultipleClients_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_SharedCollectionWithMultipleClients_Test_vtable {
        destroy: SharedHeapTest_SharedCollectionWithMultipleClients_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_SharedCollectionWithMultipleClients_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_SharedCollectionWithMultipleClients_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_SharedCollectionWithMultipleClients_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_SharedCollectionWithMultipleClients_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<usize>::Set_usize(&raw mut (*v8_flags.p()).max_old_space_size, 8);
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_69526(
            Isolate::main_thread_local_isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
            SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static SharedHeapTest_SharedCollectionWithMultipleClients_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_SharedCollectionWithMultipleClients_Test_test_info_() {
    *SharedHeapTest_SharedCollectionWithMultipleClients_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c13a);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedCollectionWithMultipleClients".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    499,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                499,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                499,
            ),
            unique_ptr_c13a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedHeapTest_SharedCollectionWithMultipleClients_Test>>(
                    TestFactoryImpl::<SharedHeapTest_SharedCollectionWithMultipleClients_Test>::internal_new_0c015(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_SharedCollectionWithMultipleClients_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SharedHeapTest_SharedCollectionWithMultipleClients_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        let mut threads = vector_8754::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        for _ in 0..kThreads {
            let mut thread = make_unique_ce7a();
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_8754::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        ParkingThread::ParkedJoinAll_752e(parked, &raw const threads);
    }
}

// *
// The following two classes implement a recurring pattern for testing the
// shared heap: two isolates (main and client), used respectively by the main
// thread and a concurrent thread, that execute arbitrary fragments of code
// (shown below in angular brackets) and synchronize in the following way
// using parked semaphores:
//
//     main thread                    concurrent thread
// ---------------------------------------------------------------
//       <SETUP>
//          |
//     start thread ----------\
//          |                  \---------> <SETUP>
//          |                                 |
//          |                  /-------- signal ready
//    wait for ready <--------/               |
//      <EXECUTE>                             |
//    signal execute ---------\               |
//          |                  \-----> wait for execute
//          |                             <EXECUTE>
//          |                  /------ signal complete
//   wait for complete <------/               |
//          |                                 |
//     <COMPLETE>                        <COMPLETE>
//          |                  /----------- exit
//     join thread <----------/
//     <TEARDOWN>
//
// Both threads allocate an arbitrary state object on their stack, which
// may contain information that is shared between the executed fragments
// of code.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThread<State> {
    pub base: ParkingThread,
    pub i_client_isolate_: *mut Isolate,
    pub state_: *mut State,
    pub sema_ready_: *mut Semaphore,
    pub sema_execute_start_: *mut Semaphore,
    pub sema_execute_complete_: *mut Semaphore,
    pub setup_callback_: Option<unsafe fn(*mut ConcurrentThread<State>)>,
    pub execute_callback_: Option<unsafe fn(*mut ConcurrentThread<State>)>,
    pub complete_callback_: Option<unsafe fn(*mut ConcurrentThread<State>)>,
    pub wait_while_parked_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThread_vtable<State> {
    pub destroy: unsafe fn(*mut ConcurrentThread<State>),
    pub delete: unsafe fn(*mut ConcurrentThread<State>),
    pub Run: unsafe fn(*mut ConcurrentThread<State>),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentThread<State>),
    pub Dispatch: unsafe fn(*mut ConcurrentThread<State>),
}

pub static ConcurrentThread_StateWithHandle_VTABLE: rt::Const<(rt::VTable<ConcurrentThread_vtable<StateWithHandle>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentThread_vtable::<StateWithHandle> {
            destroy: ConcurrentThread::<StateWithHandle>::local_dtor_fbd06,
            delete: |p0| unsafe {
                ConcurrentThread::<StateWithHandle>::local_dtor_fbd06(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentThread::<StateWithHandle>::local_Run_ed573,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl ConcurrentThread<StateWithHandle> {
    #[inline]
    pub unsafe fn local_dtor_fbd06(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn local_ctor_bool_Semaphore_ptr_Semaphore_ptr_Semaphore_ptr_b7ac6(
        this: *mut Self,
        wait_while_parked: bool,
        sema_ready: *mut Semaphore,
        sema_execute_start: *mut Semaphore,
        sema_execute_complete: *mut Semaphore,
    ) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"ConcurrentThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentThread_StateWithHandle_VTABLE.0.0.slots as *const rt::Table;
        (*this).i_client_isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).state_ = std::ptr::null_mut::<StateWithHandle>();
        (*this).sema_ready_ = sema_ready;
        (*this).sema_execute_start_ = sema_execute_start;
        (*this).sema_execute_complete_ = sema_execute_complete;
        (*this).setup_callback_ = None;
        (*this).execute_callback_ = None;
        (*this).complete_callback_ = None;
        (*this).wait_while_parked_ = wait_while_parked;
    }

    #[inline]
    pub unsafe fn local_Run_ed573(this: *mut Self) {
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        (*this).i_client_isolate_ = IsolateWrapper::i_isolate(isolate_wrapper);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(IsolateWrapper::isolate(isolate_wrapper)));
        // Allocate the state on the stack, so that handles, direct handles or raw
        // pointers are stack-allocated.
        let mut state = StateWithHandle::new();
        let _state = rt::guard(&raw mut state);
        (*this).state_ = &raw mut state;
        if (*this).setup_callback_.is_some() {
            rt::known((*this).setup_callback_)(this);
        }
        if !(*this).sema_ready_.is_null() {
            Semaphore::Signal((*this).sema_ready_);
        }
        if !(*this).sema_execute_start_.is_null() {
            if (*this).wait_while_parked_ {
                // Park and wait.
                LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_e3a66(
                    Isolate::main_thread_local_isolate((*this).i_client_isolate_),
                    ConcurrentThread_Run_Lambda::<StateWithHandle> { this_: this },
                );
            } else {
                // Do not park, but enter a safepoint every now and then.
                let timeout = TimeDelta::FromMilliseconds(100);
                loop {
                    LocalHeap::Safepoint(LocalIsolate::heap(Isolate::main_thread_local_isolate(
                        (*this).i_client_isolate_,
                    )));
                    if Semaphore::WaitFor((*this).sema_execute_start_, &raw const timeout) {
                        break;
                    }
                }
            }
        }
        if (*this).execute_callback_.is_some() {
            rt::known((*this).execute_callback_)(this);
        }
        if !(*this).sema_execute_complete_.is_null() {
            Semaphore::Signal((*this).sema_execute_complete_);
        }
        if (*this).complete_callback_.is_some() {
            rt::known((*this).complete_callback_)(this);
        }
        (*this).i_client_isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).state_ = std::ptr::null_mut::<StateWithHandle>();
    }
}

pub static ConcurrentThread_StateWithRawPointer_VTABLE: rt::Const<(
    rt::VTable<ConcurrentThread_vtable<StateWithRawPointer>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentThread_vtable::<StateWithRawPointer> {
        destroy: ConcurrentThread::<StateWithRawPointer>::local_dtor_81e17,
        delete: |p0| unsafe {
            ConcurrentThread::<StateWithRawPointer>::local_dtor_81e17(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ConcurrentThread::<StateWithRawPointer>::local_Run_79d20,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl ConcurrentThread<StateWithRawPointer> {
    #[inline]
    pub unsafe fn local_dtor_81e17(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn local_ctor_bool_Semaphore_ptr_Semaphore_ptr_Semaphore_ptr_141d5(
        this: *mut Self,
        wait_while_parked: bool,
        sema_ready: *mut Semaphore,
        sema_execute_start: *mut Semaphore,
        sema_execute_complete: *mut Semaphore,
    ) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"ConcurrentThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentThread_StateWithRawPointer_VTABLE.0.0.slots as *const rt::Table;
        (*this).i_client_isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).state_ = std::ptr::null_mut::<StateWithRawPointer>();
        (*this).sema_ready_ = sema_ready;
        (*this).sema_execute_start_ = sema_execute_start;
        (*this).sema_execute_complete_ = sema_execute_complete;
        (*this).setup_callback_ = None;
        (*this).execute_callback_ = None;
        (*this).complete_callback_ = None;
        (*this).wait_while_parked_ = wait_while_parked;
    }

    #[inline]
    pub unsafe fn local_Run_79d20(this: *mut Self) {
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        (*this).i_client_isolate_ = IsolateWrapper::i_isolate(isolate_wrapper);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(IsolateWrapper::isolate(isolate_wrapper)));
        // Allocate the state on the stack, so that handles, direct handles or raw
        // pointers are stack-allocated.
        let mut state = StateWithRawPointer::new();
        let _state = rt::guard(&raw mut state);
        (*this).state_ = &raw mut state;
        if (*this).setup_callback_.is_some() {
            rt::known((*this).setup_callback_)(this);
        }
        if !(*this).sema_ready_.is_null() {
            Semaphore::Signal((*this).sema_ready_);
        }
        if !(*this).sema_execute_start_.is_null() {
            if (*this).wait_while_parked_ {
                // Park and wait.
                LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_05077(
                    Isolate::main_thread_local_isolate((*this).i_client_isolate_),
                    ConcurrentThread_Run_Lambda::<StateWithRawPointer> { this_: this },
                );
            } else {
                // Do not park, but enter a safepoint every now and then.
                let timeout = TimeDelta::FromMilliseconds(100);
                loop {
                    LocalHeap::Safepoint(LocalIsolate::heap(Isolate::main_thread_local_isolate(
                        (*this).i_client_isolate_,
                    )));
                    if Semaphore::WaitFor((*this).sema_execute_start_, &raw const timeout) {
                        break;
                    }
                }
            }
        }
        if (*this).execute_callback_.is_some() {
            rt::known((*this).execute_callback_)(this);
        }
        if !(*this).sema_execute_complete_.is_null() {
            Semaphore::Signal((*this).sema_execute_complete_);
        }
        if (*this).complete_callback_.is_some() {
            rt::known((*this).complete_callback_)(this);
        }
        (*this).i_client_isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).state_ = std::ptr::null_mut::<StateWithRawPointer>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThread_Run_Lambda<State> {
    pub this_: *mut ConcurrentThread<State>,
}

impl<State: Copy> ConcurrentThread_Run_Lambda<State> {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::Wait((*(*this).this_).sema_execute_start_); }
}

impl<State: Copy> ConcurrentThread<State> {
    #[inline]
    pub unsafe fn i_client_isolate(this: *const Self) -> *mut Isolate { (*this).i_client_isolate_ }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut State { (*this).state_ }

    #[inline]
    pub unsafe fn with_setup(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).setup_callback_ = callback;
    }

    #[inline]
    pub unsafe fn with_execute(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).execute_callback_ = callback;
    }

    #[inline]
    pub unsafe fn with_complete(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).complete_callback_ = callback;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestBase<State, const WAIT_WHILE_PARKED: bool> {
    pub base: TestJSSharedMemoryWithNativeContext,
    pub state_: *mut State,
    pub thread_: __Cr_unique_ptr_3dab3<ConcurrentThread<State>, __Cr_default_delete_b7b17<ConcurrentThread<State>>>,
    pub sema_ready_: Semaphore,
    pub sema_execute_start_: Semaphore,
    pub sema_execute_complete_: Semaphore,
    pub setup_callback_: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub execute_callback_: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub complete_callback_: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub teardown_callback_: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestBase_vtable<State, const WAIT_WHILE_PARKED: bool> {
    pub destroy: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub delete: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub SetUp: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub TearDown: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub TestBody: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub Setup: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleUnparked_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestBase_vtable<StateWithHandle, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestBase_vtable::<StateWithHandle, false> {
        destroy: SharedHeapTestBase::<StateWithHandle, false>::local_dtor_07d95,
        delete: |p0| unsafe {
            SharedHeapTestBase::<StateWithHandle, false>::local_dtor_07d95(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestBase<StateWithHandle, false> {
    #[inline]
    pub unsafe fn local_dtor_07d95(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).sema_execute_complete_);
        Semaphore::dtor(&raw mut (*this).sema_execute_start_);
        Semaphore::dtor(&raw mut (*this).sema_ready_);
        unique_ptr_ConcurrentThread_StateWithHandle::__Cr_dtor_798ef(&raw mut (*this).thread_);
        TestJSSharedMemoryWithNativeContext::internal_dtor_4ca7a(this as *mut TestJSSharedMemoryWithNativeContext);
    }

    #[inline]
    pub unsafe fn local_ctor_d353d(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::internal_ctor_0fb5c(this as *mut TestJSSharedMemoryWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_VTABLE.0.0.slots as *const rt::Table;
        (*this).state_ = std::ptr::null_mut::<StateWithHandle>();
        (*this).thread_ = make_unique_e5df(
            false,
            &raw mut (*this).sema_ready_,
            &raw mut (*this).sema_execute_start_,
            &raw mut (*this).sema_execute_complete_,
        );
        Semaphore::ctor(&raw mut (*this).sema_ready_, 0);
        Semaphore::ctor(&raw mut (*this).sema_execute_start_, 0);
        Semaphore::ctor(&raw mut (*this).sema_execute_complete_, 0);
        (*this).setup_callback_ = None;
        (*this).execute_callback_ = None;
        (*this).complete_callback_ = None;
        (*this).teardown_callback_ = None;
    }
}

pub static SharedHeapTestStateWithHandleParked_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestBase_vtable<StateWithHandle, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestBase_vtable::<StateWithHandle, true> {
        destroy: SharedHeapTestBase::<StateWithHandle, true>::local_dtor_2aa92,
        delete: |p0| unsafe {
            SharedHeapTestBase::<StateWithHandle, true>::local_dtor_2aa92(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestBase<StateWithHandle, true> {
    #[inline]
    pub unsafe fn local_dtor_2aa92(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).sema_execute_complete_);
        Semaphore::dtor(&raw mut (*this).sema_execute_start_);
        Semaphore::dtor(&raw mut (*this).sema_ready_);
        unique_ptr_ConcurrentThread_StateWithHandle::__Cr_dtor_798ef(&raw mut (*this).thread_);
        TestJSSharedMemoryWithNativeContext::internal_dtor_4ca7a(this as *mut TestJSSharedMemoryWithNativeContext);
    }

    #[inline]
    pub unsafe fn local_ctor_0f9e6(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::internal_ctor_0fb5c(this as *mut TestJSSharedMemoryWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_VTABLE.0.0.slots as *const rt::Table;
        (*this).state_ = std::ptr::null_mut::<StateWithHandle>();
        (*this).thread_ = make_unique_e5df(
            true,
            &raw mut (*this).sema_ready_,
            &raw mut (*this).sema_execute_start_,
            &raw mut (*this).sema_execute_complete_,
        );
        Semaphore::ctor(&raw mut (*this).sema_ready_, 0);
        Semaphore::ctor(&raw mut (*this).sema_execute_start_, 0);
        Semaphore::ctor(&raw mut (*this).sema_execute_complete_, 0);
        (*this).setup_callback_ = None;
        (*this).execute_callback_ = None;
        (*this).complete_callback_ = None;
        (*this).teardown_callback_ = None;
    }
}

pub static SharedHeapTestStateWithRawPointerUnparked_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestBase_vtable<StateWithRawPointer, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestBase_vtable::<StateWithRawPointer, false> {
        destroy: SharedHeapTestBase::<StateWithRawPointer, false>::local_dtor_b0654,
        delete: |p0| unsafe {
            SharedHeapTestBase::<StateWithRawPointer, false>::local_dtor_b0654(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestBase<StateWithRawPointer, false> {
    #[inline]
    pub unsafe fn local_dtor_b0654(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).sema_execute_complete_);
        Semaphore::dtor(&raw mut (*this).sema_execute_start_);
        Semaphore::dtor(&raw mut (*this).sema_ready_);
        unique_ptr_3047::__Cr_dtor_798ef(&raw mut (*this).thread_);
        TestJSSharedMemoryWithNativeContext::internal_dtor_4ca7a(this as *mut TestJSSharedMemoryWithNativeContext);
    }

    #[inline]
    pub unsafe fn local_ctor_be650(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::internal_ctor_0fb5c(this as *mut TestJSSharedMemoryWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_VTABLE.0.0.slots as *const rt::Table;
        (*this).state_ = std::ptr::null_mut::<StateWithRawPointer>();
        (*this).thread_ = make_unique_2e35(
            false,
            &raw mut (*this).sema_ready_,
            &raw mut (*this).sema_execute_start_,
            &raw mut (*this).sema_execute_complete_,
        );
        Semaphore::ctor(&raw mut (*this).sema_ready_, 0);
        Semaphore::ctor(&raw mut (*this).sema_execute_start_, 0);
        Semaphore::ctor(&raw mut (*this).sema_execute_complete_, 0);
        (*this).setup_callback_ = None;
        (*this).execute_callback_ = None;
        (*this).complete_callback_ = None;
        (*this).teardown_callback_ = None;
    }
}

pub static SharedHeapTestStateWithRawPointerParked_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestBase_vtable<StateWithRawPointer, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestBase_vtable::<StateWithRawPointer, true> {
        destroy: SharedHeapTestBase::<StateWithRawPointer, true>::local_dtor_217e2,
        delete: |p0| unsafe {
            SharedHeapTestBase::<StateWithRawPointer, true>::local_dtor_217e2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestBase<StateWithRawPointer, true> {
    #[inline]
    pub unsafe fn local_dtor_217e2(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).sema_execute_complete_);
        Semaphore::dtor(&raw mut (*this).sema_execute_start_);
        Semaphore::dtor(&raw mut (*this).sema_ready_);
        unique_ptr_3047::__Cr_dtor_798ef(&raw mut (*this).thread_);
        TestJSSharedMemoryWithNativeContext::internal_dtor_4ca7a(this as *mut TestJSSharedMemoryWithNativeContext);
    }

    #[inline]
    pub unsafe fn local_ctor_c7e1b(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::internal_ctor_0fb5c(this as *mut TestJSSharedMemoryWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_VTABLE.0.0.slots as *const rt::Table;
        (*this).state_ = std::ptr::null_mut::<StateWithRawPointer>();
        (*this).thread_ = make_unique_2e35(
            true,
            &raw mut (*this).sema_ready_,
            &raw mut (*this).sema_execute_start_,
            &raw mut (*this).sema_execute_complete_,
        );
        Semaphore::ctor(&raw mut (*this).sema_ready_, 0);
        Semaphore::ctor(&raw mut (*this).sema_execute_start_, 0);
        Semaphore::ctor(&raw mut (*this).sema_execute_complete_, 0);
        (*this).setup_callback_ = None;
        (*this).execute_callback_ = None;
        (*this).complete_callback_ = None;
        (*this).teardown_callback_ = None;
    }
}

impl<const WAIT_WHILE_PARKED: bool> SharedHeapTestBase<StateWithHandle, WAIT_WHILE_PARKED> {
    #[inline]
    pub unsafe fn local_Interact_c6365(this: *mut Self) {
        // Allocate the state on the stack, so that handles, direct handles or raw
        // pointers are stack-allocated.
        let mut state = StateWithHandle::new();
        let _state = rt::guard(&raw mut state);
        (*this).state_ = &raw mut state;
        if (*this).setup_callback_.is_some() {
            rt::known((*this).setup_callback_)(this);
        }
        rt::check!(Thread::Start(Self::thread(this) as *mut Thread), V8_Fatal, c"thread()->Start()");
        Semaphore::Wait(&raw mut (*this).sema_ready_);
        if (*this).execute_callback_.is_some() {
            rt::known((*this).execute_callback_)(this);
        }
        Semaphore::Signal(&raw mut (*this).sema_execute_start_);
        Semaphore::Wait(&raw mut (*this).sema_execute_complete_);
        if (*this).complete_callback_.is_some() {
            rt::known((*this).complete_callback_)(this);
        }
        ParkingThread::ParkedJoin_LocalIsolate_ptr(
            Self::thread(this) as *mut ParkingThread,
            Isolate::main_thread_local_isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
        );
        if (*this).teardown_callback_.is_some() {
            rt::known((*this).teardown_callback_)(this);
        }
        (*this).state_ = std::ptr::null_mut::<StateWithHandle>();
    }
}

impl<const WAIT_WHILE_PARKED: bool> SharedHeapTestBase<StateWithRawPointer, WAIT_WHILE_PARKED> {
    #[inline]
    pub unsafe fn local_Interact_5d8a5(this: *mut Self) {
        // Allocate the state on the stack, so that handles, direct handles or raw
        // pointers are stack-allocated.
        let mut state = StateWithRawPointer::new();
        let _state = rt::guard(&raw mut state);
        (*this).state_ = &raw mut state;
        if (*this).setup_callback_.is_some() {
            rt::known((*this).setup_callback_)(this);
        }
        rt::check!(Thread::Start(Self::thread(this) as *mut Thread), V8_Fatal, c"thread()->Start()");
        Semaphore::Wait(&raw mut (*this).sema_ready_);
        if (*this).execute_callback_.is_some() {
            rt::known((*this).execute_callback_)(this);
        }
        Semaphore::Signal(&raw mut (*this).sema_execute_start_);
        Semaphore::Wait(&raw mut (*this).sema_execute_complete_);
        if (*this).complete_callback_.is_some() {
            rt::known((*this).complete_callback_)(this);
        }
        ParkingThread::ParkedJoin_LocalIsolate_ptr(
            Self::thread(this) as *mut ParkingThread,
            Isolate::main_thread_local_isolate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                ),
            ),
        );
        if (*this).teardown_callback_.is_some() {
            rt::known((*this).teardown_callback_)(this);
        }
        (*this).state_ = std::ptr::null_mut::<StateWithRawPointer>();
    }
}

impl<State: Copy, const WAIT_WHILE_PARKED: bool> SharedHeapTestBase<State, WAIT_WHILE_PARKED> {
    #[inline]
    pub unsafe fn thread(this: *const Self) -> *mut ConcurrentThread<State> { (*this).thread_.get() }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut State { (*this).state_ }

    #[inline]
    pub unsafe fn with_setup(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).setup_callback_ = callback;
    }

    #[inline]
    pub unsafe fn with_execute(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).execute_callback_ = callback;
    }

    #[inline]
    pub unsafe fn with_complete(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).complete_callback_ = callback;
    }

    #[inline]
    pub unsafe fn with_teardown(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).teardown_callback_ = callback;
    }
}

// Testing the shared heap using ordinary (indirect) handles.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateWithHandle {
    pub scope: __Cr_optional_695cf<HandleScope, __optional_move_base_HandleScope_0>,
    pub handle: Handle<FixedArray>,
    pub weak: Global<crate::include::v8_data::FixedArray>,
}

impl rt::Destroy for StateWithHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateWithHandle) { StateWithHandle::dtor(this) }
}

impl StateWithHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            scope: __Cr_optional_695cf::<HandleScope, __optional_move_base_HandleScope_0>::__Cr_new_5e35f(),
            handle: Handle::<FixedArray>::new(),
            weak: Global::<crate::include::v8_data::FixedArray>::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global::<crate::include::v8_data::FixedArray>::dtor(&raw mut (*this).weak);
        __Cr_optional_695cf::<HandleScope, __optional_move_base_HandleScope_0>::__Cr_dtor_bd3fb(&raw mut (*this).scope);
    }
}

pub unsafe fn AllocateWithHandle<const N: u32, const ALLOCATION: u8>(
    mut isolate: *mut Isolate,
    state: *mut StateWithHandle,
) {
    // Install a handle scope.
    __Cr_optional_695cf::<HandleScope, __optional_move_base_HandleScope_0>::__Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_c93bd(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        N,
        ALLOCATION,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase::<crate::include::v8_data::FixedArray>::v8_Reset_Isolate_ptr_T_465_379b9(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase::<crate::include::v8_data::FixedArray>::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn InvokeGC(space: AllocationSpace, isolate: *mut Isolate) {
    if space == NEW_SPACE {
        InvokeMinorGC(isolate);
    } else {
        InvokeMajorGC(isolate);
    }
}

pub unsafe fn ToEachTheirOwnWithHandle_71bc(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
    let thread = SharedHeapTestBase::<StateWithHandle, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, false>::with_setup(
        test,
        ToEachTheirOwnWithHandle_71bc_Lambda_753::local_to_fn_const_dcbf3(&ToEachTheirOwnWithHandle_71bc_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_71bc_Lambda_757::local_to_fn_const_5fe75(&ToEachTheirOwnWithHandle_71bc_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_execute(
        test,
        ToEachTheirOwnWithHandle_71bc_Lambda_763::local_to_fn_const_8d5d1(&ToEachTheirOwnWithHandle_71bc_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_71bc_Lambda_766::local_to_fn_const_445fa(&ToEachTheirOwnWithHandle_71bc_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_complete(
        test,
        ToEachTheirOwnWithHandle_71bc_Lambda_768::local_to_fn_const_1aa56(&ToEachTheirOwnWithHandle_71bc_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_71bc_Lambda_773::local_to_fn_const_538aa(&ToEachTheirOwnWithHandle_71bc_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_71bc_Lambda_780::local_to_fn_const_774d2(&ToEachTheirOwnWithHandle_71bc_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, false>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_96be(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
    let thread = SharedHeapTestBase::<StateWithHandle, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, false>::with_setup(
        test,
        ToEachTheirOwnWithHandle_96be_Lambda_753::local_to_fn_const_8184e(&ToEachTheirOwnWithHandle_96be_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_96be_Lambda_757::local_to_fn_const_ba8a5(&ToEachTheirOwnWithHandle_96be_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_execute(
        test,
        ToEachTheirOwnWithHandle_96be_Lambda_763::local_to_fn_const_924f2(&ToEachTheirOwnWithHandle_96be_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_96be_Lambda_766::local_to_fn_const_e8382(&ToEachTheirOwnWithHandle_96be_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_complete(
        test,
        ToEachTheirOwnWithHandle_96be_Lambda_768::local_to_fn_const_3c299(&ToEachTheirOwnWithHandle_96be_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_96be_Lambda_773::local_to_fn_const_91e41(&ToEachTheirOwnWithHandle_96be_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_96be_Lambda_780::local_to_fn_const_04b6b(&ToEachTheirOwnWithHandle_96be_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, false>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_22b2(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
    let thread = SharedHeapTestBase::<StateWithHandle, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, false>::with_setup(
        test,
        ToEachTheirOwnWithHandle_22b2_Lambda_753::local_to_fn_const_4a98c(&ToEachTheirOwnWithHandle_22b2_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_22b2_Lambda_757::local_to_fn_const_cee2f(&ToEachTheirOwnWithHandle_22b2_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_execute(
        test,
        ToEachTheirOwnWithHandle_22b2_Lambda_763::local_to_fn_const_8b305(&ToEachTheirOwnWithHandle_22b2_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_22b2_Lambda_766::local_to_fn_const_05c6c(&ToEachTheirOwnWithHandle_22b2_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_complete(
        test,
        ToEachTheirOwnWithHandle_22b2_Lambda_768::local_to_fn_const_cfda8(&ToEachTheirOwnWithHandle_22b2_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_22b2_Lambda_773::local_to_fn_const_b2b0d(&ToEachTheirOwnWithHandle_22b2_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_22b2_Lambda_780::local_to_fn_const_b7d76(&ToEachTheirOwnWithHandle_22b2_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, false>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_eb4c(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
    let thread = SharedHeapTestBase::<StateWithHandle, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, false>::with_setup(
        test,
        ToEachTheirOwnWithHandle_eb4c_Lambda_753::local_to_fn_const_f24b4(&ToEachTheirOwnWithHandle_eb4c_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_eb4c_Lambda_757::local_to_fn_const_67ffa(&ToEachTheirOwnWithHandle_eb4c_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_execute(
        test,
        ToEachTheirOwnWithHandle_eb4c_Lambda_763::local_to_fn_const_11977(&ToEachTheirOwnWithHandle_eb4c_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_eb4c_Lambda_766::local_to_fn_const_b6e29(&ToEachTheirOwnWithHandle_eb4c_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_complete(
        test,
        ToEachTheirOwnWithHandle_eb4c_Lambda_768::local_to_fn_const_58352(&ToEachTheirOwnWithHandle_eb4c_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_eb4c_Lambda_773::local_to_fn_const_ae1f5(&ToEachTheirOwnWithHandle_eb4c_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_eb4c_Lambda_780::local_to_fn_const_da6e8(&ToEachTheirOwnWithHandle_eb4c_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, false>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_d1ce(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
    let thread = SharedHeapTestBase::<StateWithHandle, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, false>::with_setup(
        test,
        ToEachTheirOwnWithHandle_d1ce_Lambda_753::local_to_fn_const_e78b8(&ToEachTheirOwnWithHandle_d1ce_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_d1ce_Lambda_757::local_to_fn_const_13848(&ToEachTheirOwnWithHandle_d1ce_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_execute(
        test,
        ToEachTheirOwnWithHandle_d1ce_Lambda_763::local_to_fn_const_bc254(&ToEachTheirOwnWithHandle_d1ce_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_d1ce_Lambda_766::local_to_fn_const_1a018(&ToEachTheirOwnWithHandle_d1ce_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_complete(
        test,
        ToEachTheirOwnWithHandle_d1ce_Lambda_768::local_to_fn_const_8a5c7(&ToEachTheirOwnWithHandle_d1ce_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_d1ce_Lambda_773::local_to_fn_const_4576e(&ToEachTheirOwnWithHandle_d1ce_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_d1ce_Lambda_780::local_to_fn_const_5b683(&ToEachTheirOwnWithHandle_d1ce_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, false>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_e770(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
    let thread = SharedHeapTestBase::<StateWithHandle, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, false>::with_setup(
        test,
        ToEachTheirOwnWithHandle_e770_Lambda_753::local_to_fn_const_366ea(&ToEachTheirOwnWithHandle_e770_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_e770_Lambda_757::local_to_fn_const_fc243(&ToEachTheirOwnWithHandle_e770_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_execute(
        test,
        ToEachTheirOwnWithHandle_e770_Lambda_763::local_to_fn_const_175fa(&ToEachTheirOwnWithHandle_e770_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_e770_Lambda_766::local_to_fn_const_19e49(&ToEachTheirOwnWithHandle_e770_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_complete(
        test,
        ToEachTheirOwnWithHandle_e770_Lambda_768::local_to_fn_const_74ea7(&ToEachTheirOwnWithHandle_e770_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_e770_Lambda_773::local_to_fn_const_b1d6a(&ToEachTheirOwnWithHandle_e770_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, false>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_e770_Lambda_780::local_to_fn_const_3272f(&ToEachTheirOwnWithHandle_e770_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, false>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_ed4b(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
    let thread = SharedHeapTestBase::<StateWithHandle, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, true>::with_setup(
        test,
        ToEachTheirOwnWithHandle_ed4b_Lambda_753::local_to_fn_const_21380(&ToEachTheirOwnWithHandle_ed4b_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_ed4b_Lambda_757::local_to_fn_const_3731d(&ToEachTheirOwnWithHandle_ed4b_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_execute(
        test,
        ToEachTheirOwnWithHandle_ed4b_Lambda_763::local_to_fn_const_433e0(&ToEachTheirOwnWithHandle_ed4b_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_ed4b_Lambda_766::local_to_fn_const_ac6f1(&ToEachTheirOwnWithHandle_ed4b_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_complete(
        test,
        ToEachTheirOwnWithHandle_ed4b_Lambda_768::local_to_fn_const_c051a(&ToEachTheirOwnWithHandle_ed4b_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_ed4b_Lambda_773::local_to_fn_const_a5a6d(&ToEachTheirOwnWithHandle_ed4b_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_ed4b_Lambda_780::local_to_fn_const_0371a(&ToEachTheirOwnWithHandle_ed4b_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, true>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_db25(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
    let thread = SharedHeapTestBase::<StateWithHandle, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, true>::with_setup(
        test,
        ToEachTheirOwnWithHandle_db25_Lambda_753::local_to_fn_const_8dde7(&ToEachTheirOwnWithHandle_db25_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_db25_Lambda_757::local_to_fn_const_a1bfa(&ToEachTheirOwnWithHandle_db25_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_execute(
        test,
        ToEachTheirOwnWithHandle_db25_Lambda_763::local_to_fn_const_f59c2(&ToEachTheirOwnWithHandle_db25_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_db25_Lambda_766::local_to_fn_const_f379a(&ToEachTheirOwnWithHandle_db25_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_complete(
        test,
        ToEachTheirOwnWithHandle_db25_Lambda_768::local_to_fn_const_fb09a(&ToEachTheirOwnWithHandle_db25_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_db25_Lambda_773::local_to_fn_const_5f9ea(&ToEachTheirOwnWithHandle_db25_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_db25_Lambda_780::local_to_fn_const_a41ca(&ToEachTheirOwnWithHandle_db25_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, true>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_35b3(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
    let thread = SharedHeapTestBase::<StateWithHandle, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, true>::with_setup(
        test,
        ToEachTheirOwnWithHandle_35b3_Lambda_753::local_to_fn_const_7c213(&ToEachTheirOwnWithHandle_35b3_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_35b3_Lambda_757::local_to_fn_const_f0b89(&ToEachTheirOwnWithHandle_35b3_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_execute(
        test,
        ToEachTheirOwnWithHandle_35b3_Lambda_763::local_to_fn_const_750eb(&ToEachTheirOwnWithHandle_35b3_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_35b3_Lambda_766::local_to_fn_const_06696(&ToEachTheirOwnWithHandle_35b3_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_complete(
        test,
        ToEachTheirOwnWithHandle_35b3_Lambda_768::local_to_fn_const_70754(&ToEachTheirOwnWithHandle_35b3_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_35b3_Lambda_773::local_to_fn_const_000b6(&ToEachTheirOwnWithHandle_35b3_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_35b3_Lambda_780::local_to_fn_const_7d218(&ToEachTheirOwnWithHandle_35b3_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, true>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_ff69(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
    let thread = SharedHeapTestBase::<StateWithHandle, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, true>::with_setup(
        test,
        ToEachTheirOwnWithHandle_ff69_Lambda_753::local_to_fn_const_2c436(&ToEachTheirOwnWithHandle_ff69_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_ff69_Lambda_757::local_to_fn_const_bf728(&ToEachTheirOwnWithHandle_ff69_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_execute(
        test,
        ToEachTheirOwnWithHandle_ff69_Lambda_763::local_to_fn_const_c13f8(&ToEachTheirOwnWithHandle_ff69_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_ff69_Lambda_766::local_to_fn_const_8059b(&ToEachTheirOwnWithHandle_ff69_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_complete(
        test,
        ToEachTheirOwnWithHandle_ff69_Lambda_768::local_to_fn_const_e16c1(&ToEachTheirOwnWithHandle_ff69_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_ff69_Lambda_773::local_to_fn_const_32994(&ToEachTheirOwnWithHandle_ff69_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_ff69_Lambda_780::local_to_fn_const_d6539(&ToEachTheirOwnWithHandle_ff69_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, true>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_44c1(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
    let thread = SharedHeapTestBase::<StateWithHandle, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, true>::with_setup(
        test,
        ToEachTheirOwnWithHandle_44c1_Lambda_753::local_to_fn_const_0af25(&ToEachTheirOwnWithHandle_44c1_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_44c1_Lambda_757::local_to_fn_const_32ccd(&ToEachTheirOwnWithHandle_44c1_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_execute(
        test,
        ToEachTheirOwnWithHandle_44c1_Lambda_763::local_to_fn_const_6741e(&ToEachTheirOwnWithHandle_44c1_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_44c1_Lambda_766::local_to_fn_const_72097(&ToEachTheirOwnWithHandle_44c1_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_complete(
        test,
        ToEachTheirOwnWithHandle_44c1_Lambda_768::local_to_fn_const_95abd(&ToEachTheirOwnWithHandle_44c1_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_44c1_Lambda_773::local_to_fn_const_a287c(&ToEachTheirOwnWithHandle_44c1_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_44c1_Lambda_780::local_to_fn_const_22013(&ToEachTheirOwnWithHandle_44c1_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, true>::local_Interact_c6365(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_b614(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
    let thread = SharedHeapTestBase::<StateWithHandle, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, true>::with_setup(
        test,
        ToEachTheirOwnWithHandle_b614_Lambda_753::local_to_fn_const_ef6ee(&ToEachTheirOwnWithHandle_b614_Lambda_753 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        ToEachTheirOwnWithHandle_b614_Lambda_757::local_to_fn_const_495c6(&ToEachTheirOwnWithHandle_b614_Lambda_757 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_execute(
        test,
        ToEachTheirOwnWithHandle_b614_Lambda_763::local_to_fn_const_f0940(&ToEachTheirOwnWithHandle_b614_Lambda_763 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        ToEachTheirOwnWithHandle_b614_Lambda_766::local_to_fn_const_288f8(&ToEachTheirOwnWithHandle_b614_Lambda_766 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_complete(
        test,
        ToEachTheirOwnWithHandle_b614_Lambda_768::local_to_fn_const_c00c4(&ToEachTheirOwnWithHandle_b614_Lambda_768 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        ToEachTheirOwnWithHandle_b614_Lambda_773::local_to_fn_const_4db6c(&ToEachTheirOwnWithHandle_b614_Lambda_773 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    SharedHeapTestBase::<StateWithHandle, true>::with_teardown(
        test,
        ToEachTheirOwnWithHandle_b614_Lambda_780::local_to_fn_const_6e0a1(&ToEachTheirOwnWithHandle_b614_Lambda_780 {
            _empty: 0,
            _of: std::marker::PhantomData,
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, true>::local_Interact_c6365(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_Lambda_753<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithHandle_db25_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, true>, 1, 2>;

pub type ToEachTheirOwnWithHandle_44c1_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, true>, 0, 1>;

pub type ToEachTheirOwnWithHandle_71bc_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, false>, 1, 1>;

pub type ToEachTheirOwnWithHandle_35b3_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, true>, 5, 1>;

pub type ToEachTheirOwnWithHandle_d1ce_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, false>, 0, 1>;

pub type ToEachTheirOwnWithHandle_22b2_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, false>, 5, 1>;

pub type ToEachTheirOwnWithHandle_ed4b_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, true>, 1, 1>;

pub type ToEachTheirOwnWithHandle_e770_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, false>, 0, 2>;

pub type ToEachTheirOwnWithHandle_96be_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, false>, 1, 2>;

pub type ToEachTheirOwnWithHandle_eb4c_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, false>, 5, 2>;

pub type ToEachTheirOwnWithHandle_b614_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, true>, 0, 2>;

pub type ToEachTheirOwnWithHandle_ff69_Lambda_753 =
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, true>, 5, 2>;

impl ToEachTheirOwnWithHandle_eb4c_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_a2f89(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f24b4(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_a2f89)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_0d7fa(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_e78b8(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_0d7fa)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_c0403(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_dcbf3(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_c0403)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_86a5a(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_8184e(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_86a5a)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_262e4(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_366ea(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_262e4)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_19071(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_4a98c(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_19071)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandle_Lambda_753<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithHandle, N>) {
        AllocateWithHandle::<10, ALLOCATION>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            ),
            SharedHeapTestBase::<StateWithHandle, N>::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_f0b70(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_2c436(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_f0b70)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_90ead(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_0af25(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_90ead)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_539e2(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_7c213(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_539e2)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_9df81(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_21380(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_9df81)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_f1745(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_8dde7(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_f1745)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_753 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_5681d(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_ef6ee(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_5681d)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_Lambda_757<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithHandle_22b2_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, false>, 5, 1>;

pub type ToEachTheirOwnWithHandle_eb4c_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, false>, 5, 2>;

pub type ToEachTheirOwnWithHandle_ed4b_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, true>, 1, 1>;

pub type ToEachTheirOwnWithHandle_db25_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, true>, 1, 2>;

pub type ToEachTheirOwnWithHandle_71bc_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, false>, 1, 1>;

pub type ToEachTheirOwnWithHandle_35b3_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, true>, 5, 1>;

pub type ToEachTheirOwnWithHandle_96be_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, false>, 1, 2>;

pub type ToEachTheirOwnWithHandle_ff69_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, true>, 5, 2>;

pub type ToEachTheirOwnWithHandle_d1ce_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, false>, 0, 1>;

pub type ToEachTheirOwnWithHandle_b614_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, true>, 0, 2>;

pub type ToEachTheirOwnWithHandle_44c1_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, true>, 0, 1>;

pub type ToEachTheirOwnWithHandle_e770_Lambda_757 =
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, false>, 0, 2>;

impl ToEachTheirOwnWithHandle_22b2_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_7b10f(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_cee2f(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_7b10f)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_09e7c(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_5fe75(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_09e7c)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_0dd9c(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_67ffa(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_0dd9c)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_33dc2(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_13848(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_33dc2)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_1d522(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_ba8a5(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_1d522)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_79890(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_fc243(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_79890)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandle_Lambda_757<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread<StateWithHandle>) {
        AllocateWithHandle::<20, ALLOCATION>(
            ConcurrentThread::<StateWithHandle>::i_client_isolate(thread),
            ConcurrentThread::<StateWithHandle>::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_2b018(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_32ccd(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_2b018)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_b40e7(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_3731d(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_b40e7)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_b2df3(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_495c6(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_b2df3)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_6af23(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_a1bfa(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_6af23)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_9e8c2(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_bf728(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_9e8c2)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_757 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_d45fb(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f0b89(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_d45fb)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_Lambda_763<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithHandle_ed4b_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, true>, 1, 1>;

pub type ToEachTheirOwnWithHandle_35b3_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, true>, 5, 1>;

pub type ToEachTheirOwnWithHandle_96be_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, false>, 1, 2>;

pub type ToEachTheirOwnWithHandle_eb4c_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, false>, 5, 2>;

pub type ToEachTheirOwnWithHandle_d1ce_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, false>, 0, 1>;

pub type ToEachTheirOwnWithHandle_ff69_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, true>, 5, 2>;

pub type ToEachTheirOwnWithHandle_b614_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, true>, 0, 2>;

pub type ToEachTheirOwnWithHandle_71bc_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, false>, 1, 1>;

pub type ToEachTheirOwnWithHandle_db25_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, true>, 1, 2>;

pub type ToEachTheirOwnWithHandle_44c1_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, true>, 0, 1>;

pub type ToEachTheirOwnWithHandle_e770_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, false>, 0, 2>;

pub type ToEachTheirOwnWithHandle_22b2_Lambda_763 =
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, false>, 5, 1>;

impl ToEachTheirOwnWithHandle_e770_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_b863a(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_175fa(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_b863a)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_0c8d1(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_bc254(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_0c8d1)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_c7bf5(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_11977(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_c7bf5)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_68112(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_8b305(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_68112)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_b1cf2(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_924f2(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_b1cf2)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_30e7a(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_8d5d1(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_30e7a)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandle_Lambda_763<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithHandle, N>) {
        InvokeGC(
            SPACE,
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            ),
        );
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_672bf(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f0940(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_672bf)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_29c34(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f59c2(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_29c34)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_0c600(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_c13f8(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_0c600)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_26218(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_750eb(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_26218)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_f4c9a(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_433e0(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_f4c9a)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_763 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_e97ee(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_6741e(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_e97ee)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_Lambda_766<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithHandle_eb4c_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, false>, 5, 2>;

pub type ToEachTheirOwnWithHandle_ed4b_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, true>, 1, 1>;

pub type ToEachTheirOwnWithHandle_71bc_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, false>, 1, 1>;

pub type ToEachTheirOwnWithHandle_e770_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, false>, 0, 2>;

pub type ToEachTheirOwnWithHandle_d1ce_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, false>, 0, 1>;

pub type ToEachTheirOwnWithHandle_35b3_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, true>, 5, 1>;

pub type ToEachTheirOwnWithHandle_96be_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, false>, 1, 2>;

pub type ToEachTheirOwnWithHandle_22b2_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, false>, 5, 1>;

pub type ToEachTheirOwnWithHandle_ff69_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, true>, 5, 2>;

pub type ToEachTheirOwnWithHandle_44c1_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, true>, 0, 1>;

pub type ToEachTheirOwnWithHandle_db25_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, true>, 1, 2>;

pub type ToEachTheirOwnWithHandle_b614_Lambda_766 =
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, true>, 0, 2>;

impl ToEachTheirOwnWithHandle_d1ce_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_19dac(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_1a018(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_19dac)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_f27a7(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b6e29(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_f27a7)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_ba04d(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_05c6c(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_ba04d)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_6a331(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_19e49(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_6a331)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_6a0f7(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_e8382(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_6a0f7)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_899dc(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_445fa(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_899dc)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandle_Lambda_766<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread<StateWithHandle>) {
        InvokeGC(SPACE, ConcurrentThread::<StateWithHandle>::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_4622c(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_ac6f1(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_4622c)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_44f20(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_06696(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_44f20)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_0aa0d(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f379a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_0aa0d)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_aab1c(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_72097(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_aab1c)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_a6d7e(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_288f8(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_a6d7e)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_766 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_67b55(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_8059b(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_67b55)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_Lambda_768<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithHandle_35b3_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, true>, 5, 1>;

pub type ToEachTheirOwnWithHandle_22b2_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, false>, 5, 1>;

pub type ToEachTheirOwnWithHandle_d1ce_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, false>, 0, 1>;

pub type ToEachTheirOwnWithHandle_71bc_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, false>, 1, 1>;

pub type ToEachTheirOwnWithHandle_96be_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, false>, 1, 2>;

pub type ToEachTheirOwnWithHandle_e770_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, false>, 0, 2>;

pub type ToEachTheirOwnWithHandle_ed4b_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, true>, 1, 1>;

pub type ToEachTheirOwnWithHandle_db25_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, true>, 1, 2>;

pub type ToEachTheirOwnWithHandle_b614_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, true>, 0, 2>;

pub type ToEachTheirOwnWithHandle_eb4c_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, false>, 5, 2>;

pub type ToEachTheirOwnWithHandle_44c1_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, true>, 0, 1>;

pub type ToEachTheirOwnWithHandle_ff69_Lambda_768 =
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, true>, 5, 2>;

impl ToEachTheirOwnWithHandle_96be_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_8e609(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_3c299(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_8e609)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_46ea4(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_8a5c7(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_46ea4)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_755e9(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_1aa56(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_755e9)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_463cb(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_58352(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_463cb)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_1c0e8(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_cfda8(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_1c0e8)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_7b8c0(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_74ea7(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_7b8c0)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandle_Lambda_768<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithHandle, N>) {
        // The handle should keep the fixed array from being reclaimed.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestBase::<StateWithHandle, N>::state(test)).weak.base.base.IsEmpty(),
                ),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        770,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test->state()->weak.IsEmpty()".as_ptr(),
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
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_6afbc(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_fb09a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_6afbc)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_d2c8b(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_e16c1(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_d2c8b)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_06dca(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_c00c4(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_06dca)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_1f51b(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_95abd(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_1f51b)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_586ab(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_70754(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_586ab)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_768 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_daa9a(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_c051a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_daa9a)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_Lambda_773<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithHandle_44c1_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, true>, 0, 1>;

pub type ToEachTheirOwnWithHandle_d1ce_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, false>, 0, 1>;

pub type ToEachTheirOwnWithHandle_ed4b_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, true>, 1, 1>;

pub type ToEachTheirOwnWithHandle_35b3_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, true>, 5, 1>;

pub type ToEachTheirOwnWithHandle_96be_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, false>, 1, 2>;

pub type ToEachTheirOwnWithHandle_db25_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, true>, 1, 2>;

pub type ToEachTheirOwnWithHandle_b614_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, true>, 0, 2>;

pub type ToEachTheirOwnWithHandle_e770_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, false>, 0, 2>;

pub type ToEachTheirOwnWithHandle_22b2_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, false>, 5, 1>;

pub type ToEachTheirOwnWithHandle_eb4c_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, false>, 5, 2>;

pub type ToEachTheirOwnWithHandle_71bc_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, false>, 1, 1>;

pub type ToEachTheirOwnWithHandle_ff69_Lambda_773 =
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, true>, 5, 2>;

impl ToEachTheirOwnWithHandle_22b2_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_ce914(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b2b0d(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_ce914)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_926b8(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_538aa(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_926b8)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_f2d21(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b1d6a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_f2d21)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_083ab(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_ae1f5(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_083ab)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_b232a(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_4576e(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_b232a)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_074e4(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_91e41(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_074e4)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandle_Lambda_773<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread<StateWithHandle>) {
        // The handle should keep the fixed array from being reclaimed.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread::<StateWithHandle>::state(thread)).weak.base.base.IsEmpty(),
                ),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        775,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->state()->weak.IsEmpty()".as_ptr(),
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
        __Cr___optional_destruct_base_85709::<HandleScope>::__Cr_reset_39bc5(
            &raw mut (*ConcurrentThread::<StateWithHandle>::state(thread)).scope.base.base.base.base.base.base,
        ); // Deallocate the handle scope.
        InvokeGC(SPACE, ConcurrentThread::<StateWithHandle>::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_ee601(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_000b6(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_ee601)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_8b4f7(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_a287c(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_8b4f7)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_e884c(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_a5a6d(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_e884c)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_bfe8a(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_5f9ea(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_bfe8a)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_9c309(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_4db6c(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_9c309)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_773 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithHandle_ptr_6350e(
        thread: *mut ConcurrentThread<StateWithHandle>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_32994(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithHandle>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithHandle_ptr_6350e)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_Lambda_780<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithHandle_eb4c_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, false>, 5, 2>;

pub type ToEachTheirOwnWithHandle_22b2_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, false>, 5, 1>;

pub type ToEachTheirOwnWithHandle_35b3_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, true>, 5, 1>;

pub type ToEachTheirOwnWithHandle_d1ce_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, false>, 0, 1>;

pub type ToEachTheirOwnWithHandle_ff69_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, true>, 5, 2>;

pub type ToEachTheirOwnWithHandle_ed4b_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, true>, 1, 1>;

pub type ToEachTheirOwnWithHandle_96be_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, false>, 1, 2>;

pub type ToEachTheirOwnWithHandle_b614_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, true>, 0, 2>;

pub type ToEachTheirOwnWithHandle_44c1_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, true>, 0, 1>;

pub type ToEachTheirOwnWithHandle_e770_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, false>, 0, 2>;

pub type ToEachTheirOwnWithHandle_db25_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, true>, 1, 2>;

pub type ToEachTheirOwnWithHandle_71bc_Lambda_780 =
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, false>, 1, 1>;

impl ToEachTheirOwnWithHandle_22b2_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_da3eb(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b7d76(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_da3eb)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_1fda4(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_04b6b(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_1fda4)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_2d6a5(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_da6e8(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_2d6a5)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_fa835(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_774d2(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_fa835)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_2e351(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_3272f(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_2e351)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_f08d3(
        test: *mut SharedHeapTestBase<StateWithHandle, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_5b683(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleUnparked_ptr_f08d3)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandle_Lambda_780<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithHandle, N>) {
        __Cr___optional_destruct_base_85709::<HandleScope>::__Cr_reset_39bc5(
            &raw mut (*SharedHeapTestBase::<StateWithHandle, N>::state(test)).scope.base.base.base.base.base.base,
        ); // Deallocate the handle scope.
        InvokeGC(
            SPACE,
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            ),
        );
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_39206(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_22013(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_39206)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_5fc4f(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_6e0a1(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_5fc4f)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_bc201(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_0371a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_bc201)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_c93b0(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_7d218(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_c93b0)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_c408c(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_d6539(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_c408c)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_780 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithHandleParked_ptr_cfe86(
        test: *mut SharedHeapTestBase<StateWithHandle, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_a41ca(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithHandleParked_ptr_cfe86)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test_vtable {
        destroy: SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_ctor_0f9e6(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_db25(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test_test_info_() {
    *SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d842);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnOldOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_d842::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test,
                >::internal_new_e4c08());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_dtor_2aa92(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test_vtable {
        destroy: SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_ctor_0f9e6(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_ed4b(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test_test_info_() {
    *SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f26);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnOldYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_4f26::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test,
                >::internal_new_83f37());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_dtor_2aa92(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test_vtable {
        destroy: SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_ctor_0f9e6(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_ff69(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test_test_info_() {
    *SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e443);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnSharedOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_e443::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test,
                >::internal_new_d668d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_dtor_2aa92(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test_vtable {
        destroy: SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_ctor_0f9e6(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_35b3(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test_test_info_() {
    *SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4899);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnSharedYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_4899::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test,
                >::internal_new_9010a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_dtor_2aa92(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test_vtable {
        destroy: SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_ctor_0f9e6(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_b614(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test_test_info_() {
    *SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cdea);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnYoungOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_cdea::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test,
                >::internal_new_44536());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_dtor_2aa92(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test_vtable {
        destroy: SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_ctor_0f9e6(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_44c1(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

pub static SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test_test_info_() {
    *SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7f43);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnYoungYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_7f43::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test,
                >::internal_new_6762c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::local_dtor_2aa92(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test_vtable {
        destroy: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_ctor_d353d(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_96be(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test_test_info_() {
    *SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a6f);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnOldOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_8a6f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test,
                >::internal_new_35988());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_dtor_07d95(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test_vtable {
        destroy: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_ctor_d353d(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_71bc(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test_test_info_() {
    *SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d8df);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnOldYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_d8df::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test,
                >::internal_new_bf4b6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_dtor_07d95(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test_vtable {
        destroy: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_ctor_d353d(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_eb4c(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test_test_info_() {
    *SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ef7);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnSharedOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_9ef7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test,
                >::internal_new_f41807864e8e7ec4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_dtor_07d95(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test_vtable {
        destroy: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_ctor_d353d(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_22b2(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test_test_info_() {
    *SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a019_aa019);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnSharedYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            __Cr_unique_ptr_a019_aa019::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test,
                >::internal_new_1e780());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_dtor_07d95(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test_vtable {
        destroy: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_ctor_d353d(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_e770(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test_test_info_() {
    *SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_88b0);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnYoungOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_88b0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test,
                >::internal_new_b55e0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_dtor_07d95(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test_vtable {
        destroy: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_ctor_d353d(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_d1ce(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

pub static SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test_test_info_() {
    *SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f234);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnYoungYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_f234::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test,
                >::internal_new_13b48());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::local_dtor_07d95(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
    }
}

// Testing the shared heap using raw pointers.
// This works only with conservative stack scanning.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateWithRawPointer {
    pub ptr: usize,
    pub weak: Global<crate::include::v8_data::FixedArray>,
}

impl rt::Destroy for StateWithRawPointer {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateWithRawPointer) { StateWithRawPointer::dtor(this) }
}

impl StateWithRawPointer {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: 0, weak: Global::<crate::include::v8_data::FixedArray>::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global::<crate::include::v8_data::FixedArray>::dtor(&raw mut (*this).weak); }
}

pub unsafe fn AllocateWithRawPointer<const N: u32, const ALLOCATION: u8>(
    isolate: *mut Isolate,
    state: *mut StateWithRawPointer,
) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            N,
            ALLOCATION,
            AllocationHint::new(),
        ),
    );
    (*state).ptr = h.internal_op_deref_const_6bcd5().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase::<crate::include::v8_data::FixedArray>::v8_Reset_Isolate_ptr_T_465_379b9(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase::<crate::include::v8_data::FixedArray>::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_0279(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, false>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_0279_Lambda_831::local_to_fn_const_be7b3(
            &ToEachTheirOwnWithRawPointer_0279_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_0279_Lambda_836::local_to_fn_const_670fd(
            &ToEachTheirOwnWithRawPointer_0279_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_0279_Lambda_842::local_to_fn_const_f64bc(
            &ToEachTheirOwnWithRawPointer_0279_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_0279_Lambda_845::local_to_fn_const_f71b0(
            &ToEachTheirOwnWithRawPointer_0279_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_0279_Lambda_847::local_to_fn_const_60bc2(
            &ToEachTheirOwnWithRawPointer_0279_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_0279_Lambda_853::local_to_fn_const_60e70(
            &ToEachTheirOwnWithRawPointer_0279_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_0279_Lambda_861::local_to_fn_const_0a9f4(
            &ToEachTheirOwnWithRawPointer_0279_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, false>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_b2ed(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, false>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_831::local_to_fn_const_a7792(
            &ToEachTheirOwnWithRawPointer_b2ed_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_836::local_to_fn_const_52b8f(
            &ToEachTheirOwnWithRawPointer_b2ed_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_842::local_to_fn_const_f78be(
            &ToEachTheirOwnWithRawPointer_b2ed_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_845::local_to_fn_const_e83f5(
            &ToEachTheirOwnWithRawPointer_b2ed_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_847::local_to_fn_const_1a24f(
            &ToEachTheirOwnWithRawPointer_b2ed_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_853::local_to_fn_const_a9863(
            &ToEachTheirOwnWithRawPointer_b2ed_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_861::local_to_fn_const_dd607(
            &ToEachTheirOwnWithRawPointer_b2ed_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, false>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_7745(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, false>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_7745_Lambda_831::local_to_fn_const_563a1(
            &ToEachTheirOwnWithRawPointer_7745_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_7745_Lambda_836::local_to_fn_const_66459(
            &ToEachTheirOwnWithRawPointer_7745_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_7745_Lambda_842::local_to_fn_const_a1d30(
            &ToEachTheirOwnWithRawPointer_7745_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_7745_Lambda_845::local_to_fn_const_32233(
            &ToEachTheirOwnWithRawPointer_7745_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_7745_Lambda_847::local_to_fn_const_9605a(
            &ToEachTheirOwnWithRawPointer_7745_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_7745_Lambda_853::local_to_fn_const_8b2b7(
            &ToEachTheirOwnWithRawPointer_7745_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_7745_Lambda_861::local_to_fn_const_b70eb(
            &ToEachTheirOwnWithRawPointer_7745_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, false>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_6187(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, false>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_6187_Lambda_831::local_to_fn_const_d1a65(
            &ToEachTheirOwnWithRawPointer_6187_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_6187_Lambda_836::local_to_fn_const_36871(
            &ToEachTheirOwnWithRawPointer_6187_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_6187_Lambda_842::local_to_fn_const_03970(
            &ToEachTheirOwnWithRawPointer_6187_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_6187_Lambda_845::local_to_fn_const_993bc(
            &ToEachTheirOwnWithRawPointer_6187_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_6187_Lambda_847::local_to_fn_const_eb44a(
            &ToEachTheirOwnWithRawPointer_6187_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_6187_Lambda_853::local_to_fn_const_a6ab1(
            &ToEachTheirOwnWithRawPointer_6187_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_6187_Lambda_861::local_to_fn_const_173d4(
            &ToEachTheirOwnWithRawPointer_6187_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, false>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_e081(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, false>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_e081_Lambda_831::local_to_fn_const_5a95a(
            &ToEachTheirOwnWithRawPointer_e081_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_e081_Lambda_836::local_to_fn_const_1dcc9(
            &ToEachTheirOwnWithRawPointer_e081_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_e081_Lambda_842::local_to_fn_const_6146b(
            &ToEachTheirOwnWithRawPointer_e081_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_e081_Lambda_845::local_to_fn_const_f9bfe(
            &ToEachTheirOwnWithRawPointer_e081_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_e081_Lambda_847::local_to_fn_const_e7d76(
            &ToEachTheirOwnWithRawPointer_e081_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_e081_Lambda_853::local_to_fn_const_b1e67(
            &ToEachTheirOwnWithRawPointer_e081_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_e081_Lambda_861::local_to_fn_const_d8537(
            &ToEachTheirOwnWithRawPointer_e081_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, false>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_1df1(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, false>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, false>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_831::local_to_fn_const_b43e3(
            &ToEachTheirOwnWithRawPointer_1df1_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_836::local_to_fn_const_ba4f0(
            &ToEachTheirOwnWithRawPointer_1df1_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_842::local_to_fn_const_6a422(
            &ToEachTheirOwnWithRawPointer_1df1_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_845::local_to_fn_const_9fa31(
            &ToEachTheirOwnWithRawPointer_1df1_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_847::local_to_fn_const_4c2c8(
            &ToEachTheirOwnWithRawPointer_1df1_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_853::local_to_fn_const_5658a(
            &ToEachTheirOwnWithRawPointer_1df1_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, false>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_861::local_to_fn_const_73c9a(
            &ToEachTheirOwnWithRawPointer_1df1_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, false>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_9e55(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, true>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_831::local_to_fn_const_9f30a(
            &ToEachTheirOwnWithRawPointer_9e55_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_836::local_to_fn_const_bcd27(
            &ToEachTheirOwnWithRawPointer_9e55_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_842::local_to_fn_const_fdf58(
            &ToEachTheirOwnWithRawPointer_9e55_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_845::local_to_fn_const_f9c2d(
            &ToEachTheirOwnWithRawPointer_9e55_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_847::local_to_fn_const_f789a(
            &ToEachTheirOwnWithRawPointer_9e55_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_853::local_to_fn_const_77306(
            &ToEachTheirOwnWithRawPointer_9e55_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_861::local_to_fn_const_bbf23(
            &ToEachTheirOwnWithRawPointer_9e55_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, true>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_2ba7(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, true>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_831::local_to_fn_const_d7e02(
            &ToEachTheirOwnWithRawPointer_2ba7_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_836::local_to_fn_const_22ad7(
            &ToEachTheirOwnWithRawPointer_2ba7_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_842::local_to_fn_const_1701b(
            &ToEachTheirOwnWithRawPointer_2ba7_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_845::local_to_fn_const_3b7ed(
            &ToEachTheirOwnWithRawPointer_2ba7_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_847::local_to_fn_const_519e1(
            &ToEachTheirOwnWithRawPointer_2ba7_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_853::local_to_fn_const_4049b(
            &ToEachTheirOwnWithRawPointer_2ba7_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_861::local_to_fn_const_ef6f3(
            &ToEachTheirOwnWithRawPointer_2ba7_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, true>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_ddb3(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, true>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_831::local_to_fn_const_b6203(
            &ToEachTheirOwnWithRawPointer_ddb3_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_836::local_to_fn_const_05e3e(
            &ToEachTheirOwnWithRawPointer_ddb3_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_842::local_to_fn_const_c5434(
            &ToEachTheirOwnWithRawPointer_ddb3_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_845::local_to_fn_const_fe670(
            &ToEachTheirOwnWithRawPointer_ddb3_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_847::local_to_fn_const_32e85(
            &ToEachTheirOwnWithRawPointer_ddb3_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_853::local_to_fn_const_71b04(
            &ToEachTheirOwnWithRawPointer_ddb3_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_861::local_to_fn_const_b4f24(
            &ToEachTheirOwnWithRawPointer_ddb3_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, true>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_4528(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, true>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_4528_Lambda_831::local_to_fn_const_fcae6(
            &ToEachTheirOwnWithRawPointer_4528_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_4528_Lambda_836::local_to_fn_const_dbca7(
            &ToEachTheirOwnWithRawPointer_4528_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_4528_Lambda_842::local_to_fn_const_38d13(
            &ToEachTheirOwnWithRawPointer_4528_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_4528_Lambda_845::local_to_fn_const_7ec3f(
            &ToEachTheirOwnWithRawPointer_4528_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_4528_Lambda_847::local_to_fn_const_502a7(
            &ToEachTheirOwnWithRawPointer_4528_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_4528_Lambda_853::local_to_fn_const_efdb0(
            &ToEachTheirOwnWithRawPointer_4528_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_4528_Lambda_861::local_to_fn_const_a0259(
            &ToEachTheirOwnWithRawPointer_4528_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, true>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_8a0d(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, true>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_831::local_to_fn_const_3d0ea(
            &ToEachTheirOwnWithRawPointer_8a0d_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_836::local_to_fn_const_b061a(
            &ToEachTheirOwnWithRawPointer_8a0d_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_842::local_to_fn_const_bf7d9(
            &ToEachTheirOwnWithRawPointer_8a0d_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_845::local_to_fn_const_ce3d1(
            &ToEachTheirOwnWithRawPointer_8a0d_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_847::local_to_fn_const_90340(
            &ToEachTheirOwnWithRawPointer_8a0d_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_853::local_to_fn_const_91683(
            &ToEachTheirOwnWithRawPointer_8a0d_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_861::local_to_fn_const_f2663(
            &ToEachTheirOwnWithRawPointer_8a0d_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, true>::local_Interact_5d8a5(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_1487(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, true>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, true>::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_1487_Lambda_831::local_to_fn_const_cfa8c(
            &ToEachTheirOwnWithRawPointer_1487_Lambda_831 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_1487_Lambda_836::local_to_fn_const_15f46(
            &ToEachTheirOwnWithRawPointer_1487_Lambda_836 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_1487_Lambda_842::local_to_fn_const_ef282(
            &ToEachTheirOwnWithRawPointer_1487_Lambda_842 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_1487_Lambda_845::local_to_fn_const_5a513(
            &ToEachTheirOwnWithRawPointer_1487_Lambda_845 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_1487_Lambda_847::local_to_fn_const_7591b(
            &ToEachTheirOwnWithRawPointer_1487_Lambda_847 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_1487_Lambda_853::local_to_fn_const_f687e(
            &ToEachTheirOwnWithRawPointer_1487_Lambda_853 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    SharedHeapTestBase::<StateWithRawPointer, true>::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_1487_Lambda_861::local_to_fn_const_2933c(
            &ToEachTheirOwnWithRawPointer_1487_Lambda_861 { _empty: 0, _of: std::marker::PhantomData },
        ),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, true>::local_Interact_5d8a5(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_Lambda_831<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithRawPointer_8a0d_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, true>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_6187_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, false>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_0279_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, false>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_ddb3_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, true>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_e081_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, false>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_b2ed_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, false>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_4528_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, true>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_1df1_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, false>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_1487_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, true>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_7745_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, false>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_2ba7_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, true>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_9e55_Lambda_831 =
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, true>, 1, 1>;

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_4212c(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_a7792(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_4212c)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_77aec(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b43e3(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_77aec)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_609da(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_be7b3(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_609da)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_34260(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_5a95a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_34260)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_7a5a7(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_d1a65(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_7a5a7)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_019e9(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_563a1(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_019e9)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointer_Lambda_831<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithRawPointer, N>) {
        AllocateWithRawPointer::<10, ALLOCATION>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            ),
            SharedHeapTestBase::<StateWithRawPointer, N>::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_fb90d(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b6203(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_fb90d)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_39f38(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_9f30a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_39f38)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_73c30(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_d7e02(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_73c30)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_221fd(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_3d0ea(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_221fd)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_fd9e8(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_fcae6(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_fd9e8)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_831 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_51edc(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_cfa8c(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_51edc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_Lambda_836<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithRawPointer_8a0d_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, true>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_6187_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, false>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_1df1_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, false>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_ddb3_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, true>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_b2ed_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, false>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_4528_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, true>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_0279_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, false>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_e081_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, false>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_9e55_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, true>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_2ba7_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, true>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_7745_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, false>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_1487_Lambda_836 =
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, true>, 0, 2>;

impl ToEachTheirOwnWithRawPointer_0279_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_2b4d1(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_670fd(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_2b4d1)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_04263(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_ba4f0(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_04263)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_9062e(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_66459(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_9062e)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_1d6f4(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_1dcc9(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_1d6f4)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_dca6c(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_36871(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_dca6c)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_e3fb7(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_52b8f(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_e3fb7)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointer_Lambda_836<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread<StateWithRawPointer>) {
        AllocateWithRawPointer::<20, ALLOCATION>(
            ConcurrentThread::<StateWithRawPointer>::i_client_isolate(thread),
            ConcurrentThread::<StateWithRawPointer>::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_5e8f3(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_bcd27(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_5e8f3)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_1ae40(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_15f46(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_1ae40)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_0466b(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_22ad7(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_0466b)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_c8be9(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_05e3e(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_c8be9)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_6ab78(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_dbca7(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_6ab78)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_836 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_76869(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b061a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_76869)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_Lambda_842<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithRawPointer_8a0d_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, true>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_2ba7_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, true>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_0279_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, false>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_1487_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, true>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_4528_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, true>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_b2ed_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, false>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_e081_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, false>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_1df1_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, false>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_9e55_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, true>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_ddb3_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, true>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_7745_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, false>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_6187_Lambda_842 =
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, false>, 5, 2>;

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_9310d(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f78be(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_9310d)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_6fd77(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_6146b(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_6fd77)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_98778(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_a1d30(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_98778)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_b2bcd(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_6a422(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_b2bcd)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_96dbc(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_03970(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_96dbc)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_084f1(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f64bc(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_084f1)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointer_Lambda_842<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithRawPointer, N>) {
        InvokeGC(
            SPACE,
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            ),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_b0ef1(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_bf7d9(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_b0ef1)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_bf832(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_c5434(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_bf832)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_e5ed9(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_fdf58(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_e5ed9)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_2b661(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_38d13(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_2b661)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_311d3(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_1701b(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_311d3)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_842 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_b5846(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_ef282(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_b5846)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_Lambda_845<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithRawPointer_e081_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, false>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_9e55_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, true>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_b2ed_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, false>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_6187_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, false>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_ddb3_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, true>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_1487_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, true>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_7745_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, false>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_1df1_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, false>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_8a0d_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, true>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_4528_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, true>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_2ba7_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, true>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_0279_Lambda_845 =
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, false>, 1, 1>;

impl ToEachTheirOwnWithRawPointer_6187_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_efc1f(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_993bc(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_efc1f)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_96cbf(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f9bfe(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_96cbf)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_bde5d(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_9fa31(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_bde5d)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_6b86f(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f71b0(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_6b86f)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_75281(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_32233(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_75281)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_1b28b(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_e83f5(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_1b28b)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointer_Lambda_845<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread<StateWithRawPointer>) {
        InvokeGC(SPACE, ConcurrentThread::<StateWithRawPointer>::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_2ccd2(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_ce3d1(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_2ccd2)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_87364(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_fe670(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_87364)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_340cb(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_7ec3f(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_340cb)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_719ab(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_3b7ed(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_719ab)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_239de(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f9c2d(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_239de)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_845 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_85633(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_5a513(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_85633)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_Lambda_847<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithRawPointer_2ba7_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, true>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_1487_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, true>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_ddb3_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, true>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_9e55_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, true>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_4528_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, true>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_e081_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, false>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_1df1_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, false>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_8a0d_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, true>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_0279_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, false>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_6187_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, false>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_b2ed_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, false>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_7745_Lambda_847 =
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, false>, 5, 1>;

impl ToEachTheirOwnWithRawPointer_0279_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_0b1b9(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_60bc2(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_0b1b9)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_94d7a(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_4c2c8(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_94d7a)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_4b2b9(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_eb44a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_4b2b9)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_68549(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_e7d76(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_68549)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_f00c5(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_1a24f(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_f00c5)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_74db4(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_9605a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_74db4)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointer_Lambda_847<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithRawPointer, N>) {
        // With conservative stack scanning, the raw pointer should keep the fixed
        // array from being reclaimed.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestBase::<StateWithRawPointer, N>::state(test)).weak.base.base.IsEmpty(),
                ),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        850,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test->state()->weak.IsEmpty()".as_ptr(),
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
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_2942a(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_7591b(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_2942a)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_84d23(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f789a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_84d23)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_645aa(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_90340(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_645aa)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_64175(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_32e85(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_64175)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_3b7de(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_502a7(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_3b7de)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_847 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_fe094(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_519e1(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_fe094)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_Lambda_853<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithRawPointer_8a0d_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, true>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_2ba7_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, true>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_1487_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, true>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_1df1_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, false>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_4528_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, true>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_e081_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, false>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_6187_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, false>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_7745_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, false>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_b2ed_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, false>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_ddb3_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, true>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_9e55_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, true>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_0279_Lambda_853 =
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, false>, 1, 1>;

impl ToEachTheirOwnWithRawPointer_7745_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_0a5d0(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_8b2b7(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_0a5d0)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_d0905(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_60e70(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_d0905)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_eae1b(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b1e67(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_eae1b)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_e18e6(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_a6ab1(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_e18e6)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_baec9(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_5658a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_baec9)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_48458(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_a9863(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_48458)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointer_Lambda_853<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread<StateWithRawPointer>) {
        // With conservative stack scanning, the raw pointer should keep the fixed
        // array from being reclaimed.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread::<StateWithRawPointer>::state(thread)).weak.base.base.IsEmpty(),
                ),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        856,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->state()->weak.IsEmpty()".as_ptr(),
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
        InvokeGC(SPACE, ConcurrentThread::<StateWithRawPointer>::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_f9f4c(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_71b04(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_f9f4c)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_84974(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_efdb0(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_84974)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_03e4b(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f687e(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_03e4b)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_21fba(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_91683(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_21fba)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_87540(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_4049b(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_87540)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_853 {
    #[inline]
    pub unsafe fn local___invoke_ConcurrentThread_StateWithRawPointer_ptr_142d5(
        thread: *mut ConcurrentThread<StateWithRawPointer>,
    ) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_77306(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConcurrentThread<StateWithRawPointer>)> {
        Some(Self::local___invoke_ConcurrentThread_StateWithRawPointer_ptr_142d5)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_Lambda_861<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

pub type ToEachTheirOwnWithRawPointer_6187_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, false>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_e081_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, false>, 0, 1>;

pub type ToEachTheirOwnWithRawPointer_1df1_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, false>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_b2ed_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, false>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_0279_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, false>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_ddb3_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, true>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_9e55_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, true>, 1, 1>;

pub type ToEachTheirOwnWithRawPointer_1487_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, true>, 0, 2>;

pub type ToEachTheirOwnWithRawPointer_2ba7_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, true>, 1, 2>;

pub type ToEachTheirOwnWithRawPointer_7745_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, false>, 5, 1>;

pub type ToEachTheirOwnWithRawPointer_4528_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, true>, 5, 2>;

pub type ToEachTheirOwnWithRawPointer_8a0d_Lambda_861 =
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, true>, 0, 1>;

impl ToEachTheirOwnWithRawPointer_0279_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_82e06(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_0a9f4(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_82e06)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_a554e(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_73c9a(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_a554e)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_a134d(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_dd607(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_a134d)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_4c884(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_173d4(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_4c884)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_a2701(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b70eb(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_a2701)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_aa05c(
        test: *mut SharedHeapTestBase<StateWithRawPointer, false>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_d8537(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerUnparked_ptr_aa05c)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointer_Lambda_861<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithRawPointer, N>) {
        InvokeGC(
            SPACE,
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            ),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_bd541(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_bbf23(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_bd541)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_917ce(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_b4f24(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_917ce)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_4926f(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_2933c(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_4926f)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_612a9(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_f2663(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_612a9)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_107cf(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_a0259(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_107cf)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_861 {
    #[inline]
    pub unsafe fn local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_d1685(
        test: *mut SharedHeapTestBase<StateWithRawPointer, true>,
    ) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn local_to_fn_const_ef6f3(
        this: *const Self,
    ) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::local___invoke_SharedHeapTestStateWithRawPointerParked_ptr_d1685)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_ctor_c7e1b(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_2ba7(this as *mut SharedHeapTestBase<StateWithRawPointer, true>);
    }
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a42a);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnOldOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_a42a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test,
                >::internal_new_1967f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_dtor_217e2(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_ctor_c7e1b(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_9e55(this as *mut SharedHeapTestBase<StateWithRawPointer, true>);
    }
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ce9);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnOldYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_3ce9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test,
                >::internal_new_eaee6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_dtor_217e2(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_ctor_c7e1b(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_4528(this as *mut SharedHeapTestBase<StateWithRawPointer, true>);
    }
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3034);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnSharedOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_3034::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test,
                >::internal_new_ddfcf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_dtor_217e2(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_ctor_c7e1b(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_ddb3(this as *mut SharedHeapTestBase<StateWithRawPointer, true>);
    }
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_15a4);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnSharedYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_15a4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test,
                >::internal_new_e9643());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_dtor_217e2(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_ctor_c7e1b(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_1487(this as *mut SharedHeapTestBase<StateWithRawPointer, true>);
    }
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d4a);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnYoungOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_0d4a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test,
                >::internal_new_55c74());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_dtor_217e2(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_ctor_c7e1b(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_8a0d(this as *mut SharedHeapTestBase<StateWithRawPointer, true>);
    }
}

pub static SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b19a);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnYoungYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_b19a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test,
                >::internal_new_6538c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::local_dtor_217e2(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_ctor_be650(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_b2ed(this as *mut SharedHeapTestBase<StateWithRawPointer, false>);
    }
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d3f);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnOldOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_0d3f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test,
                >::internal_new_53a09());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_dtor_b0654(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_ctor_be650(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_0279(this as *mut SharedHeapTestBase<StateWithRawPointer, false>);
    }
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b32);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnOldYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_5b32::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test,
                >::internal_new_236f6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_dtor_b0654(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_ctor_be650(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_6187(this as *mut SharedHeapTestBase<StateWithRawPointer, false>);
    }
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e48);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnSharedOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_6e48::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test,
                >::internal_new_51897());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_dtor_b0654(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_ctor_be650(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_7745(this as *mut SharedHeapTestBase<StateWithRawPointer, false>);
    }
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d2c);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnSharedYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_2d2c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test,
                >::internal_new_0a1ff());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_dtor_b0654(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_ctor_be650(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_1df1(this as *mut SharedHeapTestBase<StateWithRawPointer, false>);
    }
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6433_f6433);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnYoungOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            __Cr_unique_ptr_6433_f6433::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test,
                >::internal_new_842db());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_dtor_b0654(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test_vtable {
        destroy: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_ctor_be650(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_e081(this as *mut SharedHeapTestBase<StateWithRawPointer, false>);
    }
}

pub static SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test_test_info_() {
    *SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc58);
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToEachTheirOwnYoungYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_bc58::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test,
                >::internal_new_148da());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::local_dtor_b0654(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateExternalMemoryWorkerThread {
    pub base: ParkingThread,
    pub sema_done_: *mut ParkingSemaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateExternalMemoryWorkerThread_vtable {
    pub destroy: unsafe fn(*mut UpdateExternalMemoryWorkerThread),
    pub delete: unsafe fn(*mut UpdateExternalMemoryWorkerThread),
    pub Run: unsafe fn(*mut UpdateExternalMemoryWorkerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut UpdateExternalMemoryWorkerThread),
    pub Dispatch: unsafe fn(*mut UpdateExternalMemoryWorkerThread),
}

pub static UpdateExternalMemoryWorkerThread_VTABLE: rt::Const<(rt::VTable<UpdateExternalMemoryWorkerThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UpdateExternalMemoryWorkerThread_vtable {
            destroy: UpdateExternalMemoryWorkerThread::dtor,
            delete: |p0| unsafe {
                UpdateExternalMemoryWorkerThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: UpdateExternalMemoryWorkerThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl UpdateExternalMemoryWorkerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, sema_done: *mut ParkingSemaphore) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"UpdateExternalMemoryWorkerThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const UpdateExternalMemoryWorkerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).sema_done_ = sema_done;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let client = IsolateWrapper::isolate(isolate_wrapper);
        let i_client = client as *mut Isolate;
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(client));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            let shared_heap = Isolate::heap(Isolate::shared_space_isolate(i_client));
            Heap::UpdateExternalMemory(shared_heap, UpdateExternalMemoryWorkerThread_Run_kAllocatedSize);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_usize_usize(
                    &raw mut gtest_ar,
                    c"shared_heap->external_memory()".as_ptr(),
                    c"static_cast<uint64_t>(kAllocatedSize)".as_ptr(),
                    &Heap::external_memory(shared_heap),
                    &(UpdateExternalMemoryWorkerThread_Run_kAllocatedSize as usize),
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
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            896,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            Heap::UpdateExternalMemory(shared_heap, -(GB as isize));
        }
        Semaphore::Signal((*this).sema_done_ as *mut Semaphore);
    }
}

pub const UpdateExternalMemoryWorkerThread_Run_kAllocatedSize: isize = GB as isize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test_vtable {
        destroy: SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(sema_done, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_done, 0);
        let _sema_done = rt::guard(sema_done);
        let mut thread = make_unique_26d5(sema_done);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
        let local_isolate = Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
            WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        ));
        ParkingSemaphore::ParkedWait_LocalIsolate_ptr(sema_done, local_isolate);
        ParkingThread::ParkedJoin_LocalIsolate_ptr(thread.op_arrow() as *mut ParkingThread, local_isolate);
    }
}

pub static SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test_test_info_() {
    *SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_109b);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UpdateExternalMemoryWorkerIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    908,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                908,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                908,
            ),
            unique_ptr_109b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test>>(
                    TestFactoryImpl::<SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test>::internal_new_18a71(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_vtable {
        destroy: SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        );
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let source = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            10,
            allocation_type::kSharedOld,
            AllocationHint::new(),
        );
        let value = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            10,
            allocation_type::kSharedOld,
            AllocationHint::new(),
        );
        // Start incremental marking (shared GC) on the main isolate.
        Heap::StartIncrementalMarking(
            Isolate::heap(isolate),
            Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kNoFlags),
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            garbage_collector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        // Setup client isolate and run the write barrier.
        local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_18552(
            SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_TestBody_Lambda {
                raw_source: source.internal_op_deref_const_a21ff(),
                raw_value: value.internal_op_deref_const_a21ff(),
            },
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            isolate,
        );
    }
}

pub static SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_test_info_() {
    *SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b65d);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierForRange_SharedHeapMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    919,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                919,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                919,
            ),
            unique_ptr_b65d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test,
                >::internal_new_eb2be());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_TestBody_Lambda {
    pub raw_source: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    pub raw_value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
}

impl SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        client_isolate: *mut crate::include::v8_isolate::Isolate,
        i_client_isolate: *mut Isolate,
    ) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        // Perform a raw store. The write barrier will be triggered manually.
        let slot = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
            (*this).raw_source.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            0,
        );
        slot.store(Tagged_Object::new_TaggedImpl_1_usize((*this).raw_value.base.base));
        // Assert that object and value are still unmarked before the write barrier.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(Isolate::heap(i_client_isolate)))
                        .base
                        .internal_IsUnmarked_Tagged_HeapObject_const_18954((*this).raw_value.base),
                ),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        945,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_client_isolate->heap()->marking_state()->IsUnmarked(raw_value)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(Isolate::heap(i_client_isolate)))
                        .base
                        .internal_IsUnmarked_Tagged_HeapObject_const_18954((*this).raw_source.base),
                ),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        947,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_client_isolate->heap()->marking_state()->IsUnmarked(raw_source)".as_ptr(),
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
        // Invoke the range write barrier on the client isolate.
        WriteBarrier::ForRange_CompressedObjectSlot(
            Isolate::heap(i_client_isolate),
            (*this).raw_source.base,
            slot,
            slot.base.internal_op_add_u32_const_c2153(1),
        );
        // The range write barrier should unconditionally mark the value.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(Isolate::heap(i_client_isolate)))
                        .base
                        .internal_IsMarked_Tagged_HeapObject_const_70ed4((*this).raw_value.base),
                ),
                expected_result: true,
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        954,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_client_isolate->heap()->marking_state()->IsMarked(raw_value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

/// The index the shared rtts array is grown to up front, and the larger one the
/// blocking thread asks for so that it has to grow the array again.
pub const kPreparedTypeIndex: u32 = 8;

pub const kBlockingTypeIndex: u32 = 4096;

/// Runs into wasm_shared_canonical_types_mutex_ through production code, while
/// the main thread holds it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareSharedCanonicalTypeThread {
    pub base: ParkingThread,
    pub sema_mutex_held_: *mut Semaphore,
    pub sema_done_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareSharedCanonicalTypeThread_vtable {
    pub destroy: unsafe fn(*mut PrepareSharedCanonicalTypeThread),
    pub delete: unsafe fn(*mut PrepareSharedCanonicalTypeThread),
    pub Run: unsafe fn(*mut PrepareSharedCanonicalTypeThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut PrepareSharedCanonicalTypeThread),
    pub Dispatch: unsafe fn(*mut PrepareSharedCanonicalTypeThread),
}

pub static PrepareSharedCanonicalTypeThread_VTABLE: rt::Const<(rt::VTable<PrepareSharedCanonicalTypeThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrepareSharedCanonicalTypeThread_vtable {
            destroy: PrepareSharedCanonicalTypeThread::dtor,
            delete: |p0| unsafe {
                PrepareSharedCanonicalTypeThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: PrepareSharedCanonicalTypeThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl PrepareSharedCanonicalTypeThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, sema_mutex_held: *mut Semaphore, sema_done: *mut Semaphore) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"PrepareSharedCanonicalTypeThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const PrepareSharedCanonicalTypeThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).sema_mutex_held_ = sema_mutex_held;
        (*this).sema_done_ = sema_done;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_fb09c(PrepareSharedCanonicalTypeThread_Run_Lambda {
            this_: this,
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareSharedCanonicalTypeThread_Run_Lambda {
    pub this_: *mut PrepareSharedCanonicalTypeThread,
}

impl PrepareSharedCanonicalTypeThread_Run_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        client_isolate: *mut crate::include::v8_isolate::Isolate,
        i_client_isolate: *mut Isolate,
    ) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        // Only start once the main thread holds the mutex, so that this call
        // is guaranteed to block on it.
        Semaphore::Wait((*(*this).this_).sema_mutex_held_);
        TypeCanonicalizer::PrepareForCanonicalTypeId(
            i_client_isolate,
            CanonicalTypeIndex { base: TypeIndex { index: kBlockingTypeIndex } },
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
        );
        Semaphore::Signal((*(*this).this_).sema_done_);
    }
}

/// Fails the process if the interaction below does not finish. The deadlocked
/// threads cannot report anything themselves, and a hung test would otherwise
/// only be caught by the test runner's global timeout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadlockWatchdogThread {
    pub base: Thread,
    pub sema_done_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadlockWatchdogThread_vtable {
    pub destroy: unsafe fn(*mut DeadlockWatchdogThread),
    pub delete: unsafe fn(*mut DeadlockWatchdogThread),
    pub Run: unsafe fn(*mut DeadlockWatchdogThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut DeadlockWatchdogThread),
    pub Dispatch: unsafe fn(*mut DeadlockWatchdogThread),
}

impl rt::Destroy for DeadlockWatchdogThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeadlockWatchdogThread) { DeadlockWatchdogThread::dtor(this) }
}

pub static DeadlockWatchdogThread_VTABLE: rt::Const<(rt::VTable<DeadlockWatchdogThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeadlockWatchdogThread_vtable {
            destroy: DeadlockWatchdogThread::dtor,
            delete: |p0| unsafe {
                DeadlockWatchdogThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: DeadlockWatchdogThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl DeadlockWatchdogThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, sema_done: *mut Semaphore) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"DeadlockWatchdogThread".as_ptr(), 0));
        (*this).base.vptr = &raw const DeadlockWatchdogThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).sema_done_ = sema_done;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        if !Semaphore::WaitFor((*this).sema_done_, &TimeDelta::FromSeconds(30)) {
            rt::fatal!(V8_Fatal, c"deadlock: an isolate blocked on wasm_shared_canonical_types_mutex_ never reached a safepoint, so the shared GC could not complete");
        }
    }
}

/// Regression test for b/538572369: wasm_shared_canonical_types_mutex_ is held
/// across shared-heap allocations in PrepareForCanonicalTypeId and
/// CreateMapForType, so it has to be acquired in a parked state. A client
/// isolate blocked on it without parking never reaches the safepoint that a
/// concurrent shared GC waits for, and both threads hang.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test),
    pub delete: unsafe fn(*mut SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test),
    pub SetUp: unsafe fn(*mut SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test),
    pub TearDown: unsafe fn(*mut SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test),
    pub TestBody: unsafe fn(*mut SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test),
    pub Setup: unsafe fn(
        *mut SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test_vtable {
        destroy: SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for b/538572369: wasm_shared_canonical_types_mutex_ is held
        // across shared-heap allocations in PrepareForCanonicalTypeId and
        // CreateMapForType, so it has to be acquired in a parked state. A client
        // isolate blocked on it without parking never reaches the safepoint that a
        // concurrent shared GC waits for, and both threads hang.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        );
        rt::check!(Isolate::is_shared_space_isolate(isolate), V8_Fatal, c"isolate->is_shared_space_isolate()");
        let local_isolate = Isolate::main_thread_local_isolate(isolate);
        // Grow the shared rtts array once, so that the background thread's request
        // for a larger index gets past the fast path and has to take the mutex.
        TypeCanonicalizer::PrepareForCanonicalTypeId(
            isolate,
            CanonicalTypeIndex { base: TypeIndex { index: kPreparedTypeIndex } },
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
        );
        rt::local!(sema_mutex_held, Semaphore);
        Semaphore::ctor(sema_mutex_held, 0);
        let _sema_mutex_held = rt::guard(sema_mutex_held);
        rt::local!(sema_done, Semaphore);
        Semaphore::ctor(sema_done, 0);
        let _sema_done = rt::guard(sema_done);
        let mut blocker = make_unique_b727(sema_mutex_held, sema_done);
        let _blocker = rt::guard(&raw mut blocker);
        rt::check!(Thread::Start(&raw mut (*blocker.op_arrow()).base.base.base), V8_Fatal, c"blocker->Start()");
        rt::local!(watchdog, DeadlockWatchdogThread);
        DeadlockWatchdogThread::ctor(watchdog, sema_done);
        let _watchdog = rt::guard(watchdog);
        rt::check!(Thread::Start(watchdog as *mut Thread), V8_Fatal, c"watchdog.Start()");
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(Isolate::wasm_shared_canonical_types_mutex(isolate)));
            Semaphore::Signal(sema_mutex_held);
            // There is no way to observe that the other thread is blocked inside
            // base::Mutex::Lock, so give it a moment to get there. Losing this race
            // makes the test pass spuriously, never fail spuriously.
            OS::Sleep(TimeDelta::FromMilliseconds(200));
            // Waits for a global safepoint, which the blocked isolate cannot reach.
            Heap::CollectGarbageShared(
                Isolate::heap(isolate),
                Isolate::main_thread_local_heap(isolate),
                garbage_collection_reason::kTesting,
            );
        }
        ParkingThread::ParkedJoin_LocalIsolate_ptr(blocker.op_arrow() as *mut ParkingThread, local_isolate);
        Thread::Join(watchdog as *mut Thread);
    }
}

pub static SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test_test_info_() {
    *SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f17);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedCanonicalTypesMutexIsSafepointAware".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1024,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1024,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1024,
            ),
            unique_ptr_2f17::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test>,
                >(TestFactoryImpl::<
                    SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test,
                >::internal_new_a5f0e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithEmptySharedHeapFlagsMixin_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithEmptySharedHeapFlagsMixin_Test_vtable {
    pub destroy: unsafe fn(*mut WithEmptySharedHeapFlagsMixin_Test),
    pub delete: unsafe fn(*mut WithEmptySharedHeapFlagsMixin_Test),
    pub SetUp: unsafe fn(*mut WithEmptySharedHeapFlagsMixin_Test),
    pub TearDown: unsafe fn(*mut WithEmptySharedHeapFlagsMixin_Test),
    pub TestBody: unsafe fn(*mut WithEmptySharedHeapFlagsMixin_Test),
    pub Setup: unsafe fn(*mut WithEmptySharedHeapFlagsMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithEmptySharedHeapFlagsMixin_Test_VTABLE: rt::Const<(
    rt::VTable<WithEmptySharedHeapFlagsMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithEmptySharedHeapFlagsMixin_Test_vtable {
        destroy: WithEmptySharedHeapFlagsMixin_Test::dtor,
        delete: |p0| unsafe {
            WithEmptySharedHeapFlagsMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithEmptySharedHeapFlagsMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WithEmptySharedHeapFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).empty_shared_heap, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTest_FlagImplications_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTest_FlagImplications_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapEmptyTest_FlagImplications_Test),
    pub delete: unsafe fn(*mut SharedHeapEmptyTest_FlagImplications_Test),
    pub SetUp: unsafe fn(*mut SharedHeapEmptyTest_FlagImplications_Test),
    pub TearDown: unsafe fn(*mut SharedHeapEmptyTest_FlagImplications_Test),
    pub TestBody: unsafe fn(*mut SharedHeapEmptyTest_FlagImplications_Test),
    pub Setup: unsafe fn(*mut SharedHeapEmptyTest_FlagImplications_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapEmptyTest_FlagImplications_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapEmptyTest_FlagImplications_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapEmptyTest_FlagImplications_Test_vtable {
        destroy: SharedHeapEmptyTest_FlagImplications_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapEmptyTest_FlagImplications_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapEmptyTest_FlagImplications_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapEmptyTest_FlagImplications_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>::internal_ctor_b6621(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapEmptyTest_FlagImplications_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_FlagValue_bool_ref_0((*v8_flags.p()).empty_shared_heap),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        1074,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.empty_shared_heap".as_ptr(),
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
                assertion_result: AssertionResult::new_FlagValue_bool_ref_0((*v8_flags.p()).shared_heap),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        1075,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.shared_heap".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_FlagValue_bool_0(FlagValues::shared_string_table),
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
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        1076,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.shared_string_table".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static SharedHeapEmptyTest_FlagImplications_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SharedHeapEmptyTest_FlagImplications_Test_test_info_() {
    *SharedHeapEmptyTest_FlagImplications_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_29e9);
            string::ctor_0(t_1.p(), c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FlagImplications".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1073,
                    );
                    t_2.live()
                },
                GetTypeId_af5f(),
                SuiteApiResolver_65dd::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                    1073,
                ),
                SuiteApiResolver_65dd::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                    1073,
                ),
                unique_ptr_29e9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedHeapEmptyTest_FlagImplications_Test>>(
                        TestFactoryImpl::<SharedHeapEmptyTest_FlagImplications_Test>::internal_new_f60a5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SharedHeapEmptyTest_FlagImplications_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>::internal_dtor_57407(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTest_EmptySharedHeapPasses_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTest_EmptySharedHeapPasses_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapPasses_Test),
    pub delete: unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapPasses_Test),
    pub SetUp: unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapPasses_Test),
    pub TearDown: unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapPasses_Test),
    pub TestBody: unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapPasses_Test),
    pub Setup:
        unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapPasses_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapEmptyTest_EmptySharedHeapPasses_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapEmptyTest_EmptySharedHeapPasses_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapEmptyTest_EmptySharedHeapPasses_Test_vtable {
        destroy: SharedHeapEmptyTest_EmptySharedHeapPasses_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapEmptyTest_EmptySharedHeapPasses_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapEmptyTest_EmptySharedHeapPasses_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapEmptyTest_EmptySharedHeapPasses_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>::internal_ctor_b6621(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapEmptyTest_EmptySharedHeapPasses_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_SharedHeapEmptyTestPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>,
            )) as *mut FactoryBase<Factory>,
            10,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_SharedHeapEmptyTestPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>,
            )) as *mut FactoryBase<Factory>,
            10,
            allocation_type::kOld,
            AllocationHint::new(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_SharedHeapEmptyTestPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>,
            WithIsolateScopeMixin::<WithIsolateMixin_SharedHeapEmptyTestPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>,
            ),
        );
    }
}

pub static SharedHeapEmptyTest_EmptySharedHeapPasses_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SharedHeapEmptyTest_EmptySharedHeapPasses_Test_test_info_() {
    *SharedHeapEmptyTest_EmptySharedHeapPasses_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a44f);
        string::ctor_0(t_1.p(), c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptySharedHeapPasses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1079,
                );
                t_2.live()
            },
            GetTypeId_af5f(),
            SuiteApiResolver_65dd::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1079,
            ),
            SuiteApiResolver_65dd::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1079,
            ),
            unique_ptr_a44f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedHeapEmptyTest_EmptySharedHeapPasses_Test>>(
                    TestFactoryImpl::<SharedHeapEmptyTest_EmptySharedHeapPasses_Test>::internal_new_2843c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapEmptyTest_EmptySharedHeapPasses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>::internal_dtor_57407(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTest_EmptySharedHeapCrashes_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTest_EmptySharedHeapCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapCrashes_Test),
    pub delete: unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapCrashes_Test),
    pub SetUp: unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapCrashes_Test),
    pub TearDown: unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapCrashes_Test),
    pub TestBody: unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapCrashes_Test),
    pub Setup:
        unsafe fn(*mut SharedHeapEmptyTest_EmptySharedHeapCrashes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapEmptyTest_EmptySharedHeapCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<SharedHeapEmptyTest_EmptySharedHeapCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapEmptyTest_EmptySharedHeapCrashes_Test_vtable {
        destroy: SharedHeapEmptyTest_EmptySharedHeapCrashes_Test::dtor,
        delete: |p0| unsafe {
            SharedHeapEmptyTest_EmptySharedHeapCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedHeapEmptyTest_EmptySharedHeapCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapEmptyTest_EmptySharedHeapCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>::internal_ctor_b6621(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapEmptyTest_EmptySharedHeapCrashes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ i_isolate()->factory()->NewFixedArray(10, AllocationType::kSharedOld); InvokeMajorGC(i_isolate()); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 1091, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                                    Isolate::factory(WithIsolateScopeMixin::<
                                        WithIsolateMixin_SharedHeapEmptyTestPlatform,
                                    >::i_isolate(
                                        this as *const WithIsolateScopeMixin<
                                            WithIsolateMixin_SharedHeapEmptyTestPlatform,
                                        >,
                                    )) as *mut FactoryBase<Factory>,
                                    10,
                                    allocation_type::kSharedOld,
                                    AllocationHint::new(),
                                );
                                WithIsolateScopeMixin::<WithIsolateMixin_SharedHeapEmptyTestPlatform>::InvokeMajorGC(
                                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>,
                                    WithIsolateScopeMixin::<WithIsolateMixin_SharedHeapEmptyTestPlatform>::i_isolate(
                                        this as *const WithIsolateScopeMixin<
                                            WithIsolateMixin_SharedHeapEmptyTestPlatform,
                                        >,
                                    ),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                        1091,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static SharedHeapEmptyTest_EmptySharedHeapCrashes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SharedHeapEmptyTest_EmptySharedHeapCrashes_Test_test_info_() {
    *SharedHeapEmptyTest_EmptySharedHeapCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d50d);
        string::ctor_0(t_1.p(), c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptySharedHeapCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1085,
                );
                t_2.live()
            },
            GetTypeId_af5f(),
            SuiteApiResolver_65dd::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1085,
            ),
            SuiteApiResolver_65dd::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1085,
            ),
            unique_ptr_d50d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedHeapEmptyTest_EmptySharedHeapCrashes_Test>>(
                    TestFactoryImpl::<SharedHeapEmptyTest_EmptySharedHeapCrashes_Test>::internal_new_42296(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapEmptyTest_EmptySharedHeapCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>::internal_dtor_57407(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>);
    }
}

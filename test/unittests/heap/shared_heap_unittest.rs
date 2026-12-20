// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/shared-heap-unittest.cc

use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_internal::GB;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_persistent_handle::{Global_FixedArray, PersistentBase_FixedArray};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag};
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, NEW_SPACE, SHARED_TRUSTED_SPACE, TRUSTED_SPACE, allocation_type,
    garbage_collection_reason, garbage_collector, kMaxRegularHeapObjectSize, kTaggedSize,
};
use crate::src::copies::base::flags::GCFlags;
use crate::src::copies::base::logging::{CmpEQImpl_AllocationSpace_AllocationSpace, CmpEQImpl_u32_u32};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValue_bool, FlagValue_usize, FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_BytecodeArray, DirectHandle_FixedArray, DirectHandle_TrustedByteArray, DirectHandle_TrustedFixedArray,
    HandleScope, Handle_FixedArray,
};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::heap::parked_scope::{ParkedScope, ParkingSemaphore, ParkingThread};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::PumpMessageLoop;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::Cast_FixedArray_Object_Tagged;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::heap_object::IsTrustedByteArray_Tagged_HeapObject;
use crate::src::objects::instance_type::NATIVE_CONTEXT_TYPE;
use crate::src::objects::objects::kVariableSizeSentinel;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::value_type::{CanonicalTypeIndex, TypeIndex};
use crate::test_::common::noop_bytecode_verifier::NoOpBytecodeVerifier;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Handle_FixedArray_ptr, op_eq___wrap_iter_Handle_FixedArray_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_0d0e_712_10d0e, __Cr_make_unique_48da_712_648da, __Cr_make_unique_c1ac_712_7c1ac,
    __Cr_make_unique_e027_712_ee027, __Cr_make_unique_f6bd_712_df6bd, __Cr_unique_ptr_6433_f6433,
    __Cr_unique_ptr_a019_aa019, __Cr_unique_ptr_e90c_ae90c, make_unique_035f, make_unique_0977, make_unique_09c4,
    make_unique_13ea, make_unique_1a76, make_unique_1e97, make_unique_1f0a, make_unique_2208, make_unique_25fe,
    make_unique_2d55, make_unique_2dca, make_unique_3485, make_unique_34e7, make_unique_3a37, make_unique_3fee,
    make_unique_48cc, make_unique_4d85, make_unique_4e9e, make_unique_4ff4, make_unique_50f5, make_unique_5b46,
    make_unique_5e7c, make_unique_6f98, make_unique_74e7, make_unique_7798, make_unique_7cc7, make_unique_8508,
    make_unique_856d, make_unique_95ea, make_unique_9bca, make_unique_SharedMapSpaceAllocationThread_0,
    make_unique_SharedOldSpaceAllocationThread_0, make_unique_a5b3, make_unique_ac67, make_unique_b788,
    make_unique_c04a, make_unique_c36f, make_unique_c750, make_unique_d135, make_unique_d1c6, make_unique_d635,
    make_unique_d9fb, make_unique_dc11, make_unique_de1c, make_unique_e2fa, make_unique_e6f2, make_unique_ea9c,
    unique_ptr_0a4d, unique_ptr_0d3f, unique_ptr_0d4a, unique_ptr_0ebf, unique_ptr_109b, unique_ptr_15a4,
    unique_ptr_29e9, unique_ptr_2ab6, unique_ptr_2d2c, unique_ptr_2f17, unique_ptr_3034, unique_ptr_3047,
    unique_ptr_30fb, unique_ptr_3c41, unique_ptr_3ce9, unique_ptr_4899, unique_ptr_4f26, unique_ptr_5237,
    unique_ptr_5b32, unique_ptr_6e48, unique_ptr_72bc, unique_ptr_7f43, unique_ptr_8434, unique_ptr_88b0,
    unique_ptr_8a6f, unique_ptr_9ef7, unique_ptr_ConcurrentThread_StateWithHandle, unique_ptr_DeathTest,
    unique_ptr_a42a, unique_ptr_a44f, unique_ptr_b19a, unique_ptr_b65d, unique_ptr_bc58, unique_ptr_c13a,
    unique_ptr_c440, unique_ptr_cdea, unique_ptr_d50d, unique_ptr_d842, unique_ptr_d8df, unique_ptr_e443,
    unique_ptr_f234,
};
use crate::test_::unittests::copies::lib::__optional::optional::{
    __optional_destruct_base_HandleScope_0, optional_HandleScope, optional_IsolateWrapper,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_1232, vector_1f53, vector_8754, vector_Handle_FixedArray, vector_c4de, vector_e6d1, vector_f8b4, vector_f940,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_usize, CmpHelperGT_GCEpoch_GCEpoch,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_0a85, GetTypeId_8589, GetTypeId_SharedHeapNoClientsTest, GetTypeId_TestJSSharedMemoryWithIsolate,
    GetTypeId_af5f, GetTypeId_cf03, GetTypeId_d391, GetTypeId_f95c, SuiteApiResolver_280e, SuiteApiResolver_49f8,
    SuiteApiResolver_65dd, SuiteApiResolver_6d26, SuiteApiResolver_SharedHeapNoClientsTest,
    SuiteApiResolver_TestJSSharedMemoryWithIsolate, SuiteApiResolver_e031, SuiteApiResolver_f313,
};
use crate::test_::unittests::heap::heap_utils::{
    InvokeMajorGC, InvokeMinorGC, ManualGCScope, WithHeapInternals_TestJSSharedMemoryWithIsolate,
};
use crate::test_::unittests::test_utils::{
    IsolateWrapper, TestJSSharedMemoryWithIsolate, TestJSSharedMemoryWithNativeContext, TestJSSharedMemoryWithPlatform,
    WithInternalIsolateMixin_38e2, WithIsolateScopeMixin_3d84, WithIsolateScopeMixin_d3d0, kNoCounters,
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
    CodeLocation, TestFactoryBase,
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
    pub base: TestJSSharedMemoryWithPlatform,
    pub shared_space_isolate_: *mut Isolate,
    pub shared_space_isolate_wrapper: optional_IsolateWrapper,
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
        TestJSSharedMemoryWithPlatform::ctor(this as *mut TestJSSharedMemoryWithPlatform);
        *(this as *mut *const rt::Table) = &raw const SharedHeapNoClientsTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_space_isolate_wrapper = optional_IsolateWrapper::new();
        optional_IsolateWrapper::emplace_CountersMode_0(
            &raw mut (*this).shared_space_isolate_wrapper,
            &mut kNoCounters,
        );
        (*this).shared_space_isolate_ =
            IsolateWrapper::i_isolate(optional_IsolateWrapper::op_arrow(&raw mut (*this).shared_space_isolate_wrapper));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const SharedHeapNoClientsTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_space_isolate_ = std::ptr::null_mut::<Isolate>();
        optional_IsolateWrapper::dtor(&raw mut (*this).shared_space_isolate_wrapper);
        TestJSSharedMemoryWithPlatform::dtor(this as *mut TestJSSharedMemoryWithPlatform);
    }

    #[inline]
    pub unsafe fn i_shared_space_isolate(this: *mut Self) -> *mut Isolate { (*this).shared_space_isolate_ }
}

pub const kDefaultNumIterations: i32 = 2000;

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_d415d(
    callback: SharedTrustedSpaceAllocationThread_Run_Lambda,
) {
    let mut isolate_wrapper = rt::room!(IsolateWrapper);
    IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(&raw const isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    SharedTrustedSpaceAllocationThread_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_8542e(
    callback: SharedLargeOldSpaceAllocationThread_Run_Lambda,
) {
    let mut isolate_wrapper = rt::room!(IsolateWrapper);
    IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(&raw const isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    SharedLargeOldSpaceAllocationThread_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_82361(
    callback: SharedTrustedLargeObjectSpaceAllocationThread_Run_Lambda,
) {
    let mut isolate_wrapper = rt::room!(IsolateWrapper);
    IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(&raw const isolate_wrapper);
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
    let mut isolate_wrapper = rt::room!(IsolateWrapper);
    IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(&raw const isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    TrustedToSharedTrustedPointerOnClient_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_83f0d(
    callback: SharedMapSpaceAllocationThread_Run_Lambda,
) {
    let mut isolate_wrapper = rt::room!(IsolateWrapper);
    IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(&raw const isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    SharedMapSpaceAllocationThread_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_677ca(callback: AllocateInSharedHeap_Lambda) {
    let mut isolate_wrapper = rt::room!(IsolateWrapper);
    IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(&raw const isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    AllocateInSharedHeap_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_03403(
    callback: SharedOldSpaceAllocationThread_Run_Lambda,
) {
    let mut isolate_wrapper = rt::room!(IsolateWrapper);
    IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(&raw const isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
    SharedOldSpaceAllocationThread_Run_Lambda::call(&raw const callback, client_isolate, i_client_isolate);
}

pub unsafe fn local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_18552(
    callback: SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_TestBody_Lambda,
) {
    let mut isolate_wrapper = rt::room!(IsolateWrapper);
    IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(&raw const isolate_wrapper);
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
    let mut isolate_wrapper = rt::room!(IsolateWrapper);
    IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, false);
    let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
    let client_isolate = IsolateWrapper::isolate(&raw const isolate_wrapper);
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
            FactoryBase_Factory::NewFixedArray(
                Isolate::factory(i_client_isolate) as *mut FactoryBase_Factory,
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
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_56db0(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_c440::release({
                *t_4.p() = __Cr_make_unique_f6bd_712_df6bd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_ConcurrentAllocationInSharedOldSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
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
            vector_c4de::push_back(&raw mut threads, &raw mut thread);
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
        WithHeapInternals_TestJSSharedMemoryWithIsolate::ctor(
            this as *mut WithHeapInternals_TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(
            Isolate::is_shared_space_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0
            )),
            V8_Fatal,
            c"i_isolate()->is_shared_space_isolate()"
        );
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_d3d0::i_isolate(this as *const WithIsolateScopeMixin_d3d0),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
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
        let array = DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_Factory::NewTrustedByteArray(
            Isolate::factory(WithIsolateScopeMixin_d3d0::i_isolate(this as *const WithIsolateScopeMixin_d3d0))
                as *mut FactoryBase_Factory,
            16,
            allocation_type::kSharedTrusted,
        ));
        let _cmp = CmpEQImpl_AllocationSpace_AllocationSpace(
            BaseSpace::identity(BasePage::owner(MemoryChunk::Metadata(MemoryChunk::FromHeapObject_TrustedByteArray(
                array.op_deref(),
            )))),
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
        string::ctor_0(t_1.p(), c"SharedHeapTestWithInternals".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocationGCInSharedTrustedSpaceOnMainIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            GetTypeId_cf03(),
            SuiteApiResolver_f313::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver_f313::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                108,
            ),
            unique_ptr_5237::release({
                *t_4.p() = make_unique_e2fa();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestWithInternals_AllocationGCInSharedTrustedSpaceOnMainIsolate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithHeapInternals_TestJSSharedMemoryWithIsolate::dtor(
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
            FactoryBase_Factory::NewTrustedByteArray(
                Isolate::factory(i_client_isolate) as *mut FactoryBase_Factory,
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
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_b244c(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                151,
            ),
            unique_ptr_8434::release({
                *t_4.p() = make_unique_74e7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_ConcurrentAllocationInSharedTrustedSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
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
            let mut thread = make_unique_d135();
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_f8b4::push_back(&raw mut threads, &raw mut thread);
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
            let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(i_client_isolate) as *mut FactoryBase_Factory,
                (kMaxRegularHeapObjectSize / kTaggedSize) as u32,
                allocation_type::kSharedOld,
                AllocationHint::new(),
            ));
            rt::check!(
                BasePage::is_large(BasePage::FromHeapObject_Isolate_ptr(i_client_isolate, fixed_array.op_deref().base)),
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
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_5016b(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    200,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                200,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                200,
            ),
            unique_ptr_0ebf::release({
                *t_4.p() = make_unique_2208();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_ConcurrentAllocationInSharedLargeOldSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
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
            let mut thread = make_unique_7cc7();
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_f940::push_back(&raw mut threads, &raw mut thread);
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
            let fixed_array =
                DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_Factory::NewTrustedByteArray(
                    Isolate::factory(i_client_isolate) as *mut FactoryBase_Factory,
                    kMaxRegularHeapObjectSize as u32,
                    allocation_type::kSharedTrusted,
                ));
            rt::check!(
                BasePage::is_large(BasePage::FromHeapObject_Isolate_ptr(i_client_isolate, fixed_array.op_deref().base)),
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
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_8fe7b(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                249,
            ),
            unique_ptr_72bc::release({
                *t_4.p() = make_unique_13ea();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_ConcurrentAllocationInSharedTrustedLargeObjectSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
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
            let mut thread = make_unique_dc11();
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_1232::push_back(&raw mut threads, &raw mut thread);
        }
        ParkingThread::ParkedJoinAll_240d(parked, &raw const threads);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_TrustedToSharedTrustedPointer_Test {
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_TrustedToSharedTrustedPointer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_d3d0::i_isolate(this as *const WithIsolateScopeMixin_d3d0);
        let factory = Isolate::factory(isolate);
        let constant_pool =
            DirectHandle_TrustedFixedArray::new_TrustedFixedArray(FactoryBase_Factory::NewTrustedFixedArray(
                factory as *mut FactoryBase_Factory,
                0,
                allocation_type::kTrusted,
            ));
        let handler_table =
            DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_Factory::NewTrustedByteArray(
                factory as *mut FactoryBase_Factory,
                3,
                allocation_type::kSharedTrusted,
            ));
        let _cmp = CmpEQImpl_AllocationSpace_AllocationSpace(
            BaseSpace::identity(BasePage::owner(MemoryChunk::Metadata(MemoryChunk::FromHeapObject_TrustedByteArray(
                handler_table.op_deref(),
            )))),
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
        let bc = FactoryBase_Factory::NewBytecodeArray(
            factory as *mut FactoryBase_Factory,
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
            IsolateForSandbox::new_Isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
            bc,
        );
        let _cmp = CmpEQImpl_AllocationSpace_AllocationSpace(
            BaseSpace::identity(BasePage::owner(MemoryChunk::Metadata(MemoryChunk::FromHeapObject_BytecodeArray(
                bc.op_deref(),
            )))),
            TRUSTED_SPACE,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"MemoryChunk::FromHeapObject(*bc)->Metadata()->owner()->identity() == TRUSTED_SPACE"
        );
        WithIsolateScopeMixin_d3d0::InvokeMajorGC(this as *mut WithIsolateScopeMixin_d3d0, isolate);
    }
}

pub static SharedHeapTest_TrustedToSharedTrustedPointer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SharedHeapTest_TrustedToSharedTrustedPointer_Test_test_info_() {
    *SharedHeapTest_TrustedToSharedTrustedPointer_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e90c_ae90c);
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                268,
            ),
            __Cr_unique_ptr_e90c_ae90c::release({
                *t_4.p() = make_unique_c04a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_TrustedToSharedTrustedPointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
    }
}

// Use random bytes here since we don't ever run the bytecode.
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
        let mut keep_alive_bc = DirectHandle_BytecodeArray::new();
        {
            let mut nested_scope = HandleScope::new(i_client_isolate);
            let _nested_scope = rt::guard(&raw mut nested_scope);
            let constant_pool =
                DirectHandle_TrustedFixedArray::new_TrustedFixedArray(FactoryBase_Factory::NewTrustedFixedArray(
                    factory as *mut FactoryBase_Factory,
                    0,
                    allocation_type::kTrusted,
                ));
            let handler_table =
                DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_Factory::NewTrustedByteArray(
                    factory as *mut FactoryBase_Factory,
                    3,
                    allocation_type::kSharedTrusted,
                ));
            let _cmp = CmpEQImpl_AllocationSpace_AllocationSpace(
                BaseSpace::identity(BasePage::owner(MemoryChunk::Metadata(
                    MemoryChunk::FromHeapObject_TrustedByteArray(handler_table.op_deref()),
                ))),
                SHARED_TRUSTED_SPACE,
            );
            rt::check!(_cmp, V8_Fatal, c"MemoryChunk::FromHeapObject(*handler_table) ->Metadata() ->owner() ->identity() == SHARED_TRUSTED_SPACE");
            // Use random bytes here since we don't ever run the bytecode.
            let kRawBytesSize = size_of::<[u8; 4]>() as i32;
            let kFrameSize: i32 = 32;
            let kParameterCount: u16 = 2;
            let kMaxArguments: u16 = 0;
            let bc = FactoryBase_Factory::NewBytecodeArray(
                factory as *mut FactoryBase_Factory,
                kRawBytesSize,
                TrustedToSharedTrustedPointerOnClient_Run_Lambda_call_kRawBytes.p() as *const u8,
                kFrameSize,
                kParameterCount,
                kMaxArguments,
                constant_pool,
                handler_table,
            );
            keep_alive_bc = DirectHandle_BytecodeArray::new_BytecodeArray(
                HandleScope::CloseAndEscape_BytecodeArray_Handle(&raw mut nested_scope, bc),
            );
        }
        Semaphore::Signal((*(*this).this_).sema_ready_ as *mut Semaphore);
        ParkingSemaphore::ParkedWait_LocalIsolate_ptr(
            (*(*this).this_).sema_done_,
            Isolate::main_thread_local_isolate(i_client_isolate),
        );
        let handler_table = BytecodeArray::handler_table(keep_alive_bc.op_arrow().op_arrow().op_arrow());
        rt::check!(
            IsTrustedByteArray_Tagged_HeapObject(handler_table.base),
            V8_Fatal,
            c"IsTrustedByteArray(handler_table)"
        );
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
                &raw const (*handler_table.op_arrow()).base.base,
            )),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"handler_table->length().value() == 3u");
        PumpMessageLoop(V8::GetCurrentPlatform(), client_isolate, message_loop_behavior::kDoNotWait);
    }
}

// Use random bytes here since we don't ever run the bytecode.
pub static TrustedToSharedTrustedPointerOnClient_Run_Lambda_call_kRawBytes: rt::Const<[u8; 4]> =
    rt::Const::new([1, 2, 3, 4]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test {
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut threads = vector_1f53::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        rt::large!(sema_ready, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_ready, 0);
        let _sema_ready = rt::guard(sema_ready);
        rt::large!(sema_done, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_done, 0);
        let _sema_done = rt::guard(sema_done);
        for _ in 0..kThreads {
            let mut thread = make_unique_95ea(sema_ready, sema_done);
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_1f53::push_back(&raw mut threads, &raw mut thread);
        }
        let local_isolate = Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
            this as *const WithIsolateScopeMixin_d3d0,
        ));
        for _ in 0..kThreads {
            ParkingSemaphore::ParkedWait_LocalIsolate_ptr(sema_ready, local_isolate);
        }
        WithIsolateScopeMixin_d3d0::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin_d3d0,
            WithIsolateScopeMixin_d3d0::i_isolate(this as *const WithIsolateScopeMixin_d3d0),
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    364,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                364,
            ),
            unique_ptr_3c41::release({
                *t_4.p() = make_unique_ea9c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_TrustedToSharedTrustedPointerOnClient_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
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
                NATIVE_CONTEXT_TYPE,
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
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_b183a(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    419,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                419,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                419,
            ),
            unique_ptr_30fb::release({
                *t_4.p() = make_unique_2dca();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_ConcurrentAllocationInSharedMapSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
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
            vector_e6d1::push_back(&raw mut threads, &raw mut thread);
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
        string::ctor_0(t_1.p(), c"SharedHeapNoClientsTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    435,
                );
                t_2.live()
            },
            GetTypeId_SharedHeapNoClientsTest(),
            SuiteApiResolver_SharedHeapNoClientsTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                435,
            ),
            SuiteApiResolver_SharedHeapNoClientsTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                435,
            ),
            unique_ptr_2ab6::release({
                *t_4.p() = make_unique_4d85();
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
        let arrays_in_heap = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(i_client_isolate) as *mut FactoryBase_Factory,
            kKeptAliveInHeap as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        for i in 0..kDefaultNumIterations.wrapping_mul((*this).iterations) {
            let mut scope = HandleScope::new(i_client_isolate);
            let _scope = rt::guard(&raw mut scope);
            let array = FactoryBase_Factory::NewFixedArray(
                Isolate::factory(i_client_isolate) as *mut FactoryBase_Factory,
                100,
                allocation_type::kSharedOld,
                AllocationHint::new(),
            );
            if i < kKeptAliveInHandle {
                // Keep some of those arrays alive across GCs through handles.
                vector_Handle_FixedArray::__Cr_push_back_Handle_FixedArray_ref_718ee(
                    &raw mut arrays_in_handles,
                    &mut HandleScope::CloseAndEscape_FixedArray_Handle(&raw mut scope, array),
                );
            }
            if i < kKeptAliveInHeap {
                // Keep some of those arrays alive across GCs through client heap
                // references.
                TaggedArrayBase_FixedArray_Object::set(
                    arrays_in_heap.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(array.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
            FactoryBase_Factory::NewFixedArray(
                Isolate::factory(i_client_isolate) as *mut FactoryBase_Factory,
                100,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
        }
        let mut begin_1 = vector_Handle_FixedArray::begin(&raw mut arrays_in_handles);
        let end_1 = vector_Handle_FixedArray::end(&raw mut arrays_in_handles);
        while !op_eq___wrap_iter_Handle_FixedArray_ptr_ref(begin_1, end_1) {
            let array = DirectHandle_FixedArray::new_FixedArray(*begin_1.op_deref());
            let _cmp = CmpEQImpl_u32_u32(
                *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                    &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
                )),
                100,
            );
            rt::check!(_cmp, V8_Fatal, c"array->length().value() == 100u");
            __wrap_iter_Handle_FixedArray_ptr::op_inc(&raw mut begin_1);
        }
        for i in 0..kKeptAliveInHeap {
            let array = Cast_FixedArray_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    arrays_in_heap.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let _cmp = CmpEQImpl_u32_u32(
                *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                    &raw const (*array.op_arrow()).base.base,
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
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_SharedCollectionWithOneClient_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_usize::Set(&raw mut (*v8_flags.p()).max_old_space_size, 8);
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_78234(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    482,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                482,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                482,
            ),
            unique_ptr_0a4d::release({
                *t_4.p() = __Cr_make_unique_c1ac_712_7c1ac();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_SharedCollectionWithOneClient_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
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
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_SharedCollectionWithMultipleClients_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_usize::Set(&raw mut (*v8_flags.p()).max_old_space_size, 8);
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_69526(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    499,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                499,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                499,
            ),
            unique_ptr_c13a::release({
                *t_4.p() = make_unique_c36f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_SharedCollectionWithMultipleClients_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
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
            let mut thread = make_unique_5b46();
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
            vector_8754::push_back(&raw mut threads, &raw mut thread);
        }
        ParkingThread::ParkedJoinAll_752e(parked, &raw const threads);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThread_StateWithHandle {
    pub base: ParkingThread,
    pub i_client_isolate_: *mut Isolate,
    pub state_: *mut StateWithHandle,
    pub sema_ready_: *mut Semaphore,
    pub sema_execute_start_: *mut Semaphore,
    pub sema_execute_complete_: *mut Semaphore,
    pub setup_callback_: Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)>,
    pub execute_callback_: Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)>,
    pub complete_callback_: Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)>,
    pub wait_while_parked_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThread_StateWithHandle_vtable {
    pub destroy: unsafe fn(*mut ConcurrentThread_StateWithHandle),
    pub delete: unsafe fn(*mut ConcurrentThread_StateWithHandle),
    pub Run: unsafe fn(*mut ConcurrentThread_StateWithHandle),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentThread_StateWithHandle),
    pub Dispatch: unsafe fn(*mut ConcurrentThread_StateWithHandle),
}

pub static ConcurrentThread_StateWithHandle_VTABLE: rt::Const<(rt::VTable<ConcurrentThread_StateWithHandle_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentThread_StateWithHandle_vtable {
            destroy: ConcurrentThread_StateWithHandle::dtor,
            delete: |p0| unsafe {
                ConcurrentThread_StateWithHandle::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentThread_StateWithHandle::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl ConcurrentThread_StateWithHandle {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThread_StateWithRawPointer {
    pub base: ParkingThread,
    pub i_client_isolate_: *mut Isolate,
    pub state_: *mut StateWithRawPointer,
    pub sema_ready_: *mut Semaphore,
    pub sema_execute_start_: *mut Semaphore,
    pub sema_execute_complete_: *mut Semaphore,
    pub setup_callback_: Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)>,
    pub execute_callback_: Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)>,
    pub complete_callback_: Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)>,
    pub wait_while_parked_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThread_StateWithRawPointer_vtable {
    pub destroy: unsafe fn(*mut ConcurrentThread_StateWithRawPointer),
    pub delete: unsafe fn(*mut ConcurrentThread_StateWithRawPointer),
    pub Run: unsafe fn(*mut ConcurrentThread_StateWithRawPointer),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentThread_StateWithRawPointer),
    pub Dispatch: unsafe fn(*mut ConcurrentThread_StateWithRawPointer),
}

pub static ConcurrentThread_StateWithRawPointer_VTABLE: rt::Const<(
    rt::VTable<ConcurrentThread_StateWithRawPointer_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentThread_StateWithRawPointer_vtable {
        destroy: ConcurrentThread_StateWithRawPointer::dtor,
        delete: |p0| unsafe {
            ConcurrentThread_StateWithRawPointer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ConcurrentThread_StateWithRawPointer::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl ConcurrentThread_StateWithRawPointer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }
}

impl ConcurrentThread_StateWithHandle {
    #[inline]
    pub unsafe fn ctor(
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
}

impl ConcurrentThread_StateWithRawPointer {
    #[inline]
    pub unsafe fn ctor(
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
}

impl ConcurrentThread_StateWithHandle {
    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut isolate_wrapper = rt::room!(IsolateWrapper);
        IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
        (*this).i_client_isolate_ = IsolateWrapper::i_isolate(&raw const isolate_wrapper);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(IsolateWrapper::isolate(&raw const isolate_wrapper)));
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
                    ConcurrentThread_StateWithHandle_Run_Lambda { this_: this },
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

impl ConcurrentThread_StateWithRawPointer {
    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut isolate_wrapper = rt::room!(IsolateWrapper);
        IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
        (*this).i_client_isolate_ = IsolateWrapper::i_isolate(&raw const isolate_wrapper);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(IsolateWrapper::isolate(&raw const isolate_wrapper)));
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
                    ConcurrentThread_StateWithRawPointer_Run_Lambda { this_: this },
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
pub struct ConcurrentThread_StateWithRawPointer_Run_Lambda {
    pub this_: *mut ConcurrentThread_StateWithRawPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThread_StateWithHandle_Run_Lambda {
    pub this_: *mut ConcurrentThread_StateWithHandle,
}

impl ConcurrentThread_StateWithHandle_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::Wait((*(*this).this_).sema_execute_start_); }
}

impl ConcurrentThread_StateWithRawPointer_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::Wait((*(*this).this_).sema_execute_start_); }
}

impl ConcurrentThread_StateWithHandle {
    #[inline]
    pub unsafe fn i_client_isolate(this: *const Self) -> *mut Isolate { (*this).i_client_isolate_ }
}

impl ConcurrentThread_StateWithRawPointer {
    #[inline]
    pub unsafe fn i_client_isolate(this: *const Self) -> *mut Isolate { (*this).i_client_isolate_ }
}

impl ConcurrentThread_StateWithHandle {
    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut StateWithHandle { (*this).state_ }
}

impl ConcurrentThread_StateWithRawPointer {
    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut StateWithRawPointer { (*this).state_ }
}

impl ConcurrentThread_StateWithHandle {
    #[inline]
    pub unsafe fn with_setup(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).setup_callback_ = callback;
    }
}

impl ConcurrentThread_StateWithRawPointer {
    #[inline]
    pub unsafe fn with_setup(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).setup_callback_ = callback;
    }
}

impl ConcurrentThread_StateWithHandle {
    #[inline]
    pub unsafe fn with_execute(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).execute_callback_ = callback;
    }
}

impl ConcurrentThread_StateWithRawPointer {
    #[inline]
    pub unsafe fn with_execute(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).execute_callback_ = callback;
    }
}

impl ConcurrentThread_StateWithHandle {
    #[inline]
    pub unsafe fn with_complete(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).complete_callback_ = callback;
    }
}

impl ConcurrentThread_StateWithRawPointer {
    #[inline]
    pub unsafe fn with_complete(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).complete_callback_ = callback;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked {
    pub base: TestJSSharedMemoryWithNativeContext,
    pub state_: *mut StateWithHandle,
    pub thread_: unique_ptr_ConcurrentThread_StateWithHandle,
    pub sema_ready_: Semaphore,
    pub sema_execute_start_: Semaphore,
    pub sema_execute_complete_: Semaphore,
    pub setup_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)>,
    pub execute_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)>,
    pub complete_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)>,
    pub teardown_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked),
    pub Setup: unsafe fn(*mut SharedHeapTestStateWithHandleUnparked) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleUnparked_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparked_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparked_vtable {
        destroy: SharedHeapTestStateWithHandleUnparked::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparked::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).sema_execute_complete_);
        Semaphore::dtor(&raw mut (*this).sema_execute_start_);
        Semaphore::dtor(&raw mut (*this).sema_ready_);
        unique_ptr_ConcurrentThread_StateWithHandle::dtor(&raw mut (*this).thread_);
        TestJSSharedMemoryWithNativeContext::dtor(this as *mut TestJSSharedMemoryWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked {
    pub base: TestJSSharedMemoryWithNativeContext,
    pub state_: *mut StateWithHandle,
    pub thread_: unique_ptr_ConcurrentThread_StateWithHandle,
    pub sema_ready_: Semaphore,
    pub sema_execute_start_: Semaphore,
    pub sema_execute_complete_: Semaphore,
    pub setup_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)>,
    pub execute_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)>,
    pub complete_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)>,
    pub teardown_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParked),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParked),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithHandleParked),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithHandleParked),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithHandleParked),
    pub Setup: unsafe fn(*mut SharedHeapTestStateWithHandleParked) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithHandleParked_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParked_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParked_vtable {
        destroy: SharedHeapTestStateWithHandleParked::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParked::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).sema_execute_complete_);
        Semaphore::dtor(&raw mut (*this).sema_execute_start_);
        Semaphore::dtor(&raw mut (*this).sema_ready_);
        unique_ptr_ConcurrentThread_StateWithHandle::dtor(&raw mut (*this).thread_);
        TestJSSharedMemoryWithNativeContext::dtor(this as *mut TestJSSharedMemoryWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked {
    pub base: TestJSSharedMemoryWithNativeContext,
    pub state_: *mut StateWithRawPointer,
    pub thread_: unique_ptr_3047,
    pub sema_ready_: Semaphore,
    pub sema_execute_start_: Semaphore,
    pub sema_execute_complete_: Semaphore,
    pub setup_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)>,
    pub execute_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)>,
    pub complete_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)>,
    pub teardown_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked),
    pub Setup: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerUnparked_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparked_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparked_vtable {
        destroy: SharedHeapTestStateWithRawPointerUnparked::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparked::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).sema_execute_complete_);
        Semaphore::dtor(&raw mut (*this).sema_execute_start_);
        Semaphore::dtor(&raw mut (*this).sema_ready_);
        unique_ptr_3047::dtor(&raw mut (*this).thread_);
        TestJSSharedMemoryWithNativeContext::dtor(this as *mut TestJSSharedMemoryWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked {
    pub base: TestJSSharedMemoryWithNativeContext,
    pub state_: *mut StateWithRawPointer,
    pub thread_: unique_ptr_3047,
    pub sema_ready_: Semaphore,
    pub sema_execute_start_: Semaphore,
    pub sema_execute_complete_: Semaphore,
    pub setup_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)>,
    pub execute_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)>,
    pub complete_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)>,
    pub teardown_callback_: Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_vtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked),
    pub SetUp: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked),
    pub TearDown: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked),
    pub TestBody: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked),
    pub Setup: unsafe fn(*mut SharedHeapTestStateWithRawPointerParked) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapTestStateWithRawPointerParked_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParked_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParked_vtable {
        destroy: SharedHeapTestStateWithRawPointerParked::dtor,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParked::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).sema_execute_complete_);
        Semaphore::dtor(&raw mut (*this).sema_execute_start_);
        Semaphore::dtor(&raw mut (*this).sema_ready_);
        unique_ptr_3047::dtor(&raw mut (*this).thread_);
        TestJSSharedMemoryWithNativeContext::dtor(this as *mut TestJSSharedMemoryWithNativeContext);
    }
}

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::ctor(this as *mut TestJSSharedMemoryWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_VTABLE.0.0.slots as *const rt::Table;
        (*this).state_ = std::ptr::null_mut::<StateWithHandle>();
        (*this).thread_ = make_unique_c750(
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

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::ctor(this as *mut TestJSSharedMemoryWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_VTABLE.0.0.slots as *const rt::Table;
        (*this).state_ = std::ptr::null_mut::<StateWithHandle>();
        (*this).thread_ = make_unique_c750(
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

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::ctor(this as *mut TestJSSharedMemoryWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_VTABLE.0.0.slots as *const rt::Table;
        (*this).state_ = std::ptr::null_mut::<StateWithRawPointer>();
        (*this).thread_ = make_unique_b788(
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

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::ctor(this as *mut TestJSSharedMemoryWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_VTABLE.0.0.slots as *const rt::Table;
        (*this).state_ = std::ptr::null_mut::<StateWithRawPointer>();
        (*this).thread_ = make_unique_b788(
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

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn Interact(this: *mut Self) {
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
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
        );
        if (*this).teardown_callback_.is_some() {
            rt::known((*this).teardown_callback_)(this);
        }
        (*this).state_ = std::ptr::null_mut::<StateWithHandle>();
    }
}

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn Interact(this: *mut Self) {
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
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
        );
        if (*this).teardown_callback_.is_some() {
            rt::known((*this).teardown_callback_)(this);
        }
        (*this).state_ = std::ptr::null_mut::<StateWithHandle>();
    }
}

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn Interact(this: *mut Self) {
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
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
        );
        if (*this).teardown_callback_.is_some() {
            rt::known((*this).teardown_callback_)(this);
        }
        (*this).state_ = std::ptr::null_mut::<StateWithRawPointer>();
    }
}

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn Interact(this: *mut Self) {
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
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
                this as *const WithIsolateScopeMixin_d3d0,
            )),
        );
        if (*this).teardown_callback_.is_some() {
            rt::known((*this).teardown_callback_)(this);
        }
        (*this).state_ = std::ptr::null_mut::<StateWithRawPointer>();
    }
}

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn thread(this: *const Self) -> *mut ConcurrentThread_StateWithHandle { (*this).thread_.get() }
}

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn thread(this: *const Self) -> *mut ConcurrentThread_StateWithHandle { (*this).thread_.get() }
}

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn thread(this: *const Self) -> *mut ConcurrentThread_StateWithRawPointer { (*this).thread_.get() }
}

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn thread(this: *const Self) -> *mut ConcurrentThread_StateWithRawPointer { (*this).thread_.get() }
}

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut StateWithHandle { (*this).state_ }
}

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut StateWithHandle { (*this).state_ }
}

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut StateWithRawPointer { (*this).state_ }
}

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut StateWithRawPointer { (*this).state_ }
}

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn with_setup(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).setup_callback_ = callback;
    }
}

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn with_setup(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).setup_callback_ = callback;
    }
}

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn with_setup(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).setup_callback_ = callback;
    }
}

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn with_setup(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).setup_callback_ = callback;
    }
}

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn with_execute(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).execute_callback_ = callback;
    }
}

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn with_execute(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).execute_callback_ = callback;
    }
}

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn with_execute(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).execute_callback_ = callback;
    }
}

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn with_execute(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).execute_callback_ = callback;
    }
}

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn with_complete(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).complete_callback_ = callback;
    }
}

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn with_complete(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).complete_callback_ = callback;
    }
}

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn with_complete(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).complete_callback_ = callback;
    }
}

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn with_complete(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).complete_callback_ = callback;
    }
}

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn with_teardown(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).teardown_callback_ = callback;
    }
}

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn with_teardown(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).teardown_callback_ = callback;
    }
}

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn with_teardown(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).teardown_callback_ = callback;
    }
}

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn with_teardown(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).teardown_callback_ = callback;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateWithHandle {
    pub scope: optional_HandleScope,
    pub handle: Handle_FixedArray,
    pub weak: Global_FixedArray,
}

impl rt::Destroy for StateWithHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateWithHandle) { StateWithHandle::dtor(this) }
}

impl StateWithHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { scope: optional_HandleScope::new(), handle: Handle_FixedArray::new(), weak: Global_FixedArray::new() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_FixedArray::dtor(&raw mut (*this).weak);
        optional_HandleScope::dtor(&raw mut (*this).scope);
    }
}

pub unsafe fn AllocateWithHandle_1_1_10(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        1,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_1_1_20(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        1,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_1_2_10(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        1,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_1_2_20(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        1,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_5_1_10(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        5,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_5_1_20(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        5,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_5_2_10(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        5,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_5_2_20(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        5,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_0_1_10(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        0,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_0_1_20(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        0,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_0_2_10(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        0,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithHandle_0_2_20(mut isolate: *mut Isolate, state: *mut StateWithHandle) {
    // Install a handle scope.
    optional_HandleScope::emplace_Isolate_ptr_ref_0(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        0,
        AllocationHint::new(),
    );
    let l = Utils::FixedArrayToLocal_Handle_FixedArray((*state).handle);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn InvokeGC(space: AllocationSpace, isolate: *mut Isolate) {
    if space as i32 == NEW_SPACE as i32 {
        InvokeMinorGC(isolate);
    } else {
        InvokeMajorGC(isolate);
    }
}

pub unsafe fn ToEachTheirOwnWithHandle_71bc(test: *mut SharedHeapTestStateWithHandleUnparked) {
    let thread = SharedHeapTestStateWithHandleUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleUnparked::with_setup(
        test,
        ToEachTheirOwnWithHandle_71bc_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_71bc_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_71bc_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_71bc_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_execute(
        test,
        ToEachTheirOwnWithHandle_71bc_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_71bc_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_71bc_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_71bc_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_complete(
        test,
        ToEachTheirOwnWithHandle_71bc_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_71bc_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_71bc_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_71bc_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_71bc_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_71bc_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_96be(test: *mut SharedHeapTestStateWithHandleUnparked) {
    let thread = SharedHeapTestStateWithHandleUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleUnparked::with_setup(
        test,
        ToEachTheirOwnWithHandle_96be_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_96be_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_96be_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_96be_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_execute(
        test,
        ToEachTheirOwnWithHandle_96be_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_96be_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_96be_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_96be_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_complete(
        test,
        ToEachTheirOwnWithHandle_96be_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_96be_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_96be_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_96be_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_96be_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_96be_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_22b2(test: *mut SharedHeapTestStateWithHandleUnparked) {
    let thread = SharedHeapTestStateWithHandleUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleUnparked::with_setup(
        test,
        ToEachTheirOwnWithHandle_22b2_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_22b2_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_22b2_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_22b2_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_execute(
        test,
        ToEachTheirOwnWithHandle_22b2_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_22b2_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_22b2_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_22b2_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_complete(
        test,
        ToEachTheirOwnWithHandle_22b2_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_22b2_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_22b2_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_22b2_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_22b2_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_22b2_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_eb4c(test: *mut SharedHeapTestStateWithHandleUnparked) {
    let thread = SharedHeapTestStateWithHandleUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleUnparked::with_setup(
        test,
        ToEachTheirOwnWithHandle_eb4c_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_eb4c_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_eb4c_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_eb4c_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_execute(
        test,
        ToEachTheirOwnWithHandle_eb4c_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_eb4c_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_eb4c_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_eb4c_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_complete(
        test,
        ToEachTheirOwnWithHandle_eb4c_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_eb4c_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_eb4c_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_eb4c_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_eb4c_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_eb4c_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_d1ce(test: *mut SharedHeapTestStateWithHandleUnparked) {
    let thread = SharedHeapTestStateWithHandleUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleUnparked::with_setup(
        test,
        ToEachTheirOwnWithHandle_d1ce_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_d1ce_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_d1ce_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_d1ce_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_execute(
        test,
        ToEachTheirOwnWithHandle_d1ce_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_d1ce_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_d1ce_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_d1ce_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_complete(
        test,
        ToEachTheirOwnWithHandle_d1ce_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_d1ce_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_d1ce_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_d1ce_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_d1ce_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_d1ce_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_e770(test: *mut SharedHeapTestStateWithHandleUnparked) {
    let thread = SharedHeapTestStateWithHandleUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleUnparked::with_setup(
        test,
        ToEachTheirOwnWithHandle_e770_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_e770_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_e770_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_e770_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_execute(
        test,
        ToEachTheirOwnWithHandle_e770_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_e770_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_e770_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_e770_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_complete(
        test,
        ToEachTheirOwnWithHandle_e770_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_e770_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_e770_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_e770_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleUnparked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_e770_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_e770_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_ed4b(test: *mut SharedHeapTestStateWithHandleParked) {
    let thread = SharedHeapTestStateWithHandleParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleParked::with_setup(
        test,
        ToEachTheirOwnWithHandle_ed4b_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_ed4b_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_ed4b_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_ed4b_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_execute(
        test,
        ToEachTheirOwnWithHandle_ed4b_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_ed4b_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_ed4b_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_ed4b_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_complete(
        test,
        ToEachTheirOwnWithHandle_ed4b_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_ed4b_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_ed4b_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_ed4b_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_ed4b_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_ed4b_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleParked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_db25(test: *mut SharedHeapTestStateWithHandleParked) {
    let thread = SharedHeapTestStateWithHandleParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleParked::with_setup(
        test,
        ToEachTheirOwnWithHandle_db25_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_db25_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_db25_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_db25_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_execute(
        test,
        ToEachTheirOwnWithHandle_db25_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_db25_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_db25_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_db25_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_complete(
        test,
        ToEachTheirOwnWithHandle_db25_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_db25_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_db25_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_db25_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_db25_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_db25_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleParked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_35b3(test: *mut SharedHeapTestStateWithHandleParked) {
    let thread = SharedHeapTestStateWithHandleParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleParked::with_setup(
        test,
        ToEachTheirOwnWithHandle_35b3_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_35b3_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_35b3_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_35b3_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_execute(
        test,
        ToEachTheirOwnWithHandle_35b3_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_35b3_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_35b3_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_35b3_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_complete(
        test,
        ToEachTheirOwnWithHandle_35b3_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_35b3_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_35b3_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_35b3_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_35b3_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_35b3_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleParked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_ff69(test: *mut SharedHeapTestStateWithHandleParked) {
    let thread = SharedHeapTestStateWithHandleParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleParked::with_setup(
        test,
        ToEachTheirOwnWithHandle_ff69_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_ff69_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_ff69_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_ff69_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_execute(
        test,
        ToEachTheirOwnWithHandle_ff69_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_ff69_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_ff69_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_ff69_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_complete(
        test,
        ToEachTheirOwnWithHandle_ff69_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_ff69_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_ff69_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_ff69_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_ff69_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_ff69_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleParked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_44c1(test: *mut SharedHeapTestStateWithHandleParked) {
    let thread = SharedHeapTestStateWithHandleParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleParked::with_setup(
        test,
        ToEachTheirOwnWithHandle_44c1_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_44c1_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_44c1_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_44c1_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_execute(
        test,
        ToEachTheirOwnWithHandle_44c1_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_44c1_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_44c1_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_44c1_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_complete(
        test,
        ToEachTheirOwnWithHandle_44c1_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_44c1_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_44c1_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_44c1_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_44c1_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_44c1_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleParked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithHandle_b614(test: *mut SharedHeapTestStateWithHandleParked) {
    let thread = SharedHeapTestStateWithHandleParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithHandleParked::with_setup(
        test,
        ToEachTheirOwnWithHandle_b614_Lambda_753::to_fn(&ToEachTheirOwnWithHandle_b614_Lambda_753 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_setup(
        thread,
        ToEachTheirOwnWithHandle_b614_Lambda_757::to_fn(&ToEachTheirOwnWithHandle_b614_Lambda_757 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_execute(
        test,
        ToEachTheirOwnWithHandle_b614_Lambda_763::to_fn(&ToEachTheirOwnWithHandle_b614_Lambda_763 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_execute(
        thread,
        ToEachTheirOwnWithHandle_b614_Lambda_766::to_fn(&ToEachTheirOwnWithHandle_b614_Lambda_766 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_complete(
        test,
        ToEachTheirOwnWithHandle_b614_Lambda_768::to_fn(&ToEachTheirOwnWithHandle_b614_Lambda_768 { _empty: 0 }),
    );
    ConcurrentThread_StateWithHandle::with_complete(
        thread,
        ToEachTheirOwnWithHandle_b614_Lambda_773::to_fn(&ToEachTheirOwnWithHandle_b614_Lambda_773 { _empty: 0 }),
    );
    SharedHeapTestStateWithHandleParked::with_teardown(
        test,
        ToEachTheirOwnWithHandle_b614_Lambda_780::to_fn(&ToEachTheirOwnWithHandle_b614_Lambda_780 { _empty: 0 }),
    );
    // Perform the test.
    SharedHeapTestStateWithHandleParked::Interact(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_db25_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_44c1_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_71bc_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_35b3_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_d1ce_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_22b2_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ed4b_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_e770_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_96be_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_eb4c_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_b614_Lambda_753 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ff69_Lambda_753 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        AllocateWithHandle_1_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        AllocateWithHandle_0_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        AllocateWithHandle_5_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        AllocateWithHandle_0_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        AllocateWithHandle_1_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        AllocateWithHandle_5_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_753 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_753 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        AllocateWithHandle_1_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleParked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        AllocateWithHandle_0_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleParked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        AllocateWithHandle_5_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleParked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        AllocateWithHandle_1_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleParked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        AllocateWithHandle_0_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleParked::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_753 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        AllocateWithHandle_5_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithHandleParked::state(test),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_22b2_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_eb4c_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ed4b_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_db25_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_71bc_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_35b3_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_96be_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ff69_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_d1ce_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_b614_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_44c1_Lambda_757 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_e770_Lambda_757 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_5_1_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_5_2_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_1_1_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_1_2_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_0_1_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_0_2_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_757 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_757 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_1_1_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_1_2_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_5_1_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_5_2_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_0_2_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_757 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        AllocateWithHandle_0_1_20(
            ConcurrentThread_StateWithHandle::i_client_isolate(thread),
            ConcurrentThread_StateWithHandle::state(thread),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ed4b_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_35b3_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_96be_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_eb4c_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_d1ce_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ff69_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_b614_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_71bc_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_db25_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_44c1_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_e770_Lambda_763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_22b2_Lambda_763 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithHandle_e770_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_763 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_763 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_763 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_eb4c_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ed4b_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_71bc_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_e770_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_d1ce_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_35b3_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_96be_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_22b2_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ff69_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_44c1_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_db25_Lambda_766 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_b614_Lambda_766 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_766 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_766 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_35b3_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_22b2_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_d1ce_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_71bc_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_96be_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_e770_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ed4b_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_db25_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_b614_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_eb4c_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_44c1_Lambda_768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ff69_Lambda_768 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithHandle_96be_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithHandle_d1ce_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithHandle_71bc_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithHandle_96be_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithHandle_e770_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithHandle_eb4c_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_768 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_768 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithHandle_ed4b_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithHandle_b614_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithHandle_44c1_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithHandle_ff69_Lambda_768 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithHandleParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_44c1_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_d1ce_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ed4b_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_35b3_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_96be_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_db25_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_b614_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_e770_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_22b2_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_eb4c_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_71bc_Lambda_773 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ff69_Lambda_773 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_773 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithHandle) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_773 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithHandle)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithHandle) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithHandle::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*ConcurrentThread_StateWithHandle::state(thread)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, ConcurrentThread_StateWithHandle::i_client_isolate(thread));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_eb4c_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_22b2_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_35b3_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_d1ce_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ff69_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_ed4b_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_96be_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_b614_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_44c1_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_e770_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_db25_Lambda_780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandle_71bc_Lambda_780 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_eb4c_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleUnparked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_22b2_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleUnparked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_d1ce_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleUnparked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_96be_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleUnparked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_e770_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleUnparked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_71bc_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleUnparked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleUnparked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_780 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithHandleParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_780 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithHandleParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandle_35b3_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleParked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_ff69_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleParked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_ed4b_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleParked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_b614_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleParked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_44c1_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleParked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithHandle_db25_Lambda_780 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithHandleParked) {
        __optional_destruct_base_HandleScope_0::reset(
            &raw mut (*SharedHeapTestStateWithHandleParked::state(test)).scope.base.base.base.base.base.base,
        );
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test {
    pub base: SharedHeapTestStateWithHandleParked,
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
        SharedHeapTestStateWithHandleParked::ctor(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_db25(this as *mut SharedHeapTestStateWithHandleParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_d842::release({
                *t_4.p() = make_unique_035f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::dtor(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test {
    pub base: SharedHeapTestStateWithHandleParked,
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
        SharedHeapTestStateWithHandleParked::ctor(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_ed4b(this as *mut SharedHeapTestStateWithHandleParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_4f26::release({
                *t_4.p() = make_unique_4ff4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::dtor(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test {
    pub base: SharedHeapTestStateWithHandleParked,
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
        SharedHeapTestStateWithHandleParked::ctor(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_ff69(this as *mut SharedHeapTestStateWithHandleParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_e443::release({
                *t_4.p() = make_unique_25fe();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::dtor(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test {
    pub base: SharedHeapTestStateWithHandleParked,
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
        SharedHeapTestStateWithHandleParked::ctor(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_35b3(this as *mut SharedHeapTestStateWithHandleParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_4899::release({
                *t_4.p() = make_unique_e6f2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::dtor(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test {
    pub base: SharedHeapTestStateWithHandleParked,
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
        SharedHeapTestStateWithHandleParked::ctor(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_b614(this as *mut SharedHeapTestStateWithHandleParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_cdea::release({
                *t_4.p() = __Cr_make_unique_0d0e_712_10d0e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::dtor(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test {
    pub base: SharedHeapTestStateWithHandleParked,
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
        SharedHeapTestStateWithHandleParked::ctor(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_44c1(this as *mut SharedHeapTestStateWithHandleParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            GetTypeId_f95c(),
            SuiteApiResolver_280e::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver_280e::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_7f43::release({
                *t_4.p() = make_unique_9bca();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::dtor(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test {
    pub base: SharedHeapTestStateWithHandleUnparked,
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
        SharedHeapTestStateWithHandleUnparked::ctor(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_96be(this as *mut SharedHeapTestStateWithHandleUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_8a6f::release({
                *t_4.p() = make_unique_de1c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::dtor(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test {
    pub base: SharedHeapTestStateWithHandleUnparked,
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
        SharedHeapTestStateWithHandleUnparked::ctor(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_71bc(this as *mut SharedHeapTestStateWithHandleUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_d8df::release({
                *t_4.p() = make_unique_0977();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::dtor(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test {
    pub base: SharedHeapTestStateWithHandleUnparked,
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
        SharedHeapTestStateWithHandleUnparked::ctor(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_eb4c(this as *mut SharedHeapTestStateWithHandleUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_9ef7::release({
                *t_4.p() = make_unique_50f5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::dtor(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test {
    pub base: SharedHeapTestStateWithHandleUnparked,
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
        SharedHeapTestStateWithHandleUnparked::ctor(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_22b2(this as *mut SharedHeapTestStateWithHandleUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            __Cr_unique_ptr_a019_aa019::release({
                *t_4.p() = make_unique_8508();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::dtor(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test {
    pub base: SharedHeapTestStateWithHandleUnparked,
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
        SharedHeapTestStateWithHandleUnparked::ctor(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_e770(this as *mut SharedHeapTestStateWithHandleUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_88b0::release({
                *t_4.p() = make_unique_1a76();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::dtor(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test {
    pub base: SharedHeapTestStateWithHandleUnparked,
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
        SharedHeapTestStateWithHandleUnparked::ctor(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithHandle_d1ce(this as *mut SharedHeapTestStateWithHandleUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_8589(),
            SuiteApiResolver_6d26::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver_6d26::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_f234::release({
                *t_4.p() = make_unique_7798();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::dtor(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateWithRawPointer {
    pub ptr: usize,
    pub weak: Global_FixedArray,
}

impl rt::Destroy for StateWithRawPointer {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateWithRawPointer) { StateWithRawPointer::dtor(this) }
}

impl StateWithRawPointer {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: 0, weak: Global_FixedArray::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global_FixedArray::dtor(&raw mut (*this).weak); }
}

pub unsafe fn AllocateWithRawPointer_1_1_10(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        1,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_1_1_20(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        1,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_1_2_10(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        1,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_1_2_20(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        1,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_5_1_10(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        5,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_5_1_20(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        5,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_5_2_10(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        5,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_5_2_20(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        5,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_0_1_10(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        0,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_0_1_20(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        0,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_0_2_10(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        10,
        0,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn AllocateWithRawPointer_0_2_20(isolate: *mut Isolate, state: *mut StateWithRawPointer) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        20,
        0,
        AllocationHint::new(),
    ));
    (*state).ptr = h.op_deref().base.base.ptr();
    let l = Utils::FixedArrayToLocal(h);
    PersistentBase_FixedArray::Reset_FixedArray(
        &raw mut (*state).weak.base,
        isolate as *mut crate::include::v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase_FixedArray::SetWeak(&raw mut (*state).weak.base);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_0279(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerUnparked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_0279_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_0279_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_0279_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_0279_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_0279_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_0279_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_0279_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_0279_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_0279_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_0279_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_0279_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_0279_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_0279_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_0279_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_b2ed(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerUnparked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_b2ed_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_b2ed_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_b2ed_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_b2ed_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_b2ed_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_b2ed_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_b2ed_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_b2ed_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_7745(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerUnparked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_7745_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_7745_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_7745_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_7745_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_7745_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_7745_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_7745_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_7745_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_7745_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_7745_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_7745_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_7745_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_7745_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_7745_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_6187(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerUnparked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_6187_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_6187_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_6187_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_6187_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_6187_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_6187_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_6187_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_6187_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_6187_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_6187_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_6187_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_6187_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_6187_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_6187_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_e081(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerUnparked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_e081_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_e081_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_e081_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_e081_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_e081_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_e081_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_e081_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_e081_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_e081_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_e081_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_e081_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_e081_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_e081_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_e081_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_1df1(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerUnparked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerUnparked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_1df1_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_1df1_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_1df1_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_1df1_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_1df1_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_1df1_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerUnparked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_1df1_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_1df1_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerUnparked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_9e55(test: *mut SharedHeapTestStateWithRawPointerParked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerParked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_9e55_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_9e55_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_9e55_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_9e55_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_9e55_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_9e55_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_9e55_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_9e55_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerParked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_2ba7(test: *mut SharedHeapTestStateWithRawPointerParked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerParked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_2ba7_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_2ba7_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_2ba7_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_2ba7_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_2ba7_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_2ba7_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_2ba7_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_2ba7_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerParked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_ddb3(test: *mut SharedHeapTestStateWithRawPointerParked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerParked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_ddb3_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_ddb3_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_ddb3_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_ddb3_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_ddb3_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_ddb3_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_ddb3_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_ddb3_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerParked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_4528(test: *mut SharedHeapTestStateWithRawPointerParked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerParked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_4528_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_4528_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_4528_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_4528_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_4528_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_4528_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_4528_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_4528_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_4528_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_4528_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_4528_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_4528_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_4528_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_4528_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerParked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_8a0d(test: *mut SharedHeapTestStateWithRawPointerParked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerParked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_8a0d_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_8a0d_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_8a0d_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_8a0d_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_8a0d_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_8a0d_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_8a0d_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_8a0d_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerParked::Interact(test);
}

pub unsafe fn ToEachTheirOwnWithRawPointer_1487(test: *mut SharedHeapTestStateWithRawPointerParked) {
    if !(*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestStateWithRawPointerParked::thread(test);
    // Install all the callbacks.
    SharedHeapTestStateWithRawPointerParked::with_setup(
        test,
        ToEachTheirOwnWithRawPointer_1487_Lambda_831::to_fn(&ToEachTheirOwnWithRawPointer_1487_Lambda_831 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_setup(
        thread,
        ToEachTheirOwnWithRawPointer_1487_Lambda_836::to_fn(&ToEachTheirOwnWithRawPointer_1487_Lambda_836 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_execute(
        test,
        ToEachTheirOwnWithRawPointer_1487_Lambda_842::to_fn(&ToEachTheirOwnWithRawPointer_1487_Lambda_842 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_execute(
        thread,
        ToEachTheirOwnWithRawPointer_1487_Lambda_845::to_fn(&ToEachTheirOwnWithRawPointer_1487_Lambda_845 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_complete(
        test,
        ToEachTheirOwnWithRawPointer_1487_Lambda_847::to_fn(&ToEachTheirOwnWithRawPointer_1487_Lambda_847 {
            _empty: 0,
        }),
    );
    ConcurrentThread_StateWithRawPointer::with_complete(
        thread,
        ToEachTheirOwnWithRawPointer_1487_Lambda_853::to_fn(&ToEachTheirOwnWithRawPointer_1487_Lambda_853 {
            _empty: 0,
        }),
    );
    SharedHeapTestStateWithRawPointerParked::with_teardown(
        test,
        ToEachTheirOwnWithRawPointer_1487_Lambda_861::to_fn(&ToEachTheirOwnWithRawPointer_1487_Lambda_861 {
            _empty: 0,
        }),
    );
    // Perform the test.
    SharedHeapTestStateWithRawPointerParked::Interact(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_8a0d_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_6187_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_0279_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_ddb3_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_e081_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_b2ed_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_4528_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1df1_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1487_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_7745_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_2ba7_Lambda_831 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_9e55_Lambda_831 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        AllocateWithRawPointer_5_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        AllocateWithRawPointer_1_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        AllocateWithRawPointer_0_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        AllocateWithRawPointer_1_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        AllocateWithRawPointer_0_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        AllocateWithRawPointer_5_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerUnparked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_831 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_831 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        AllocateWithRawPointer_0_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerParked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        AllocateWithRawPointer_5_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerParked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        AllocateWithRawPointer_5_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerParked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        AllocateWithRawPointer_0_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerParked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        AllocateWithRawPointer_1_2_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerParked::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_831 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        AllocateWithRawPointer_1_1_10(
            WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0),
            SharedHeapTestStateWithRawPointerParked::state(test),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_8a0d_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_6187_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1df1_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_ddb3_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_b2ed_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_4528_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_0279_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_e081_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_9e55_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_2ba7_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_7745_Lambda_836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1487_Lambda_836 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_5_2_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_0_2_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_1_2_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_1_1_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_0_1_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_5_1_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_836 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_836 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_0_1_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_5_1_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_5_2_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_1_1_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_1_2_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_836 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        AllocateWithRawPointer_0_2_20(
            ConcurrentThread_StateWithRawPointer::i_client_isolate(thread),
            ConcurrentThread_StateWithRawPointer::state(thread),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_8a0d_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_2ba7_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_0279_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1487_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_4528_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_b2ed_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_e081_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1df1_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_9e55_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_ddb3_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_7745_Lambda_842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_6187_Lambda_842 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_842 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_842 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_842 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_e081_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_9e55_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_b2ed_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_6187_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_ddb3_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1487_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_7745_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1df1_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_8a0d_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_4528_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_2ba7_Lambda_845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_0279_Lambda_845 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_845 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_845 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_845 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_2ba7_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1487_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_ddb3_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_9e55_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_4528_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_e081_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1df1_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_8a0d_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_0279_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_6187_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_b2ed_Lambda_847 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_7745_Lambda_847 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithRawPointer_0279_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithRawPointer_6187_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithRawPointer_7745_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerUnparked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_847 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_847 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithRawPointer_4528_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_847 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*SharedHeapTestStateWithRawPointerParked::state(test)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_8a0d_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_2ba7_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1487_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1df1_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_4528_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_e081_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_6187_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_7745_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_b2ed_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_ddb3_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_9e55_Lambda_853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_0279_Lambda_853 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThread_StateWithRawPointer) {
        Self::call(std::ptr::null::<Self>(), thread);
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_853 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThread_StateWithRawPointer)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(2, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThread_StateWithRawPointer) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*ConcurrentThread_StateWithRawPointer::state(thread)).weak.base.base.IsEmpty(),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
        InvokeGC(1, ConcurrentThread_StateWithRawPointer::i_client_isolate(thread));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_6187_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_e081_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1df1_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_b2ed_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_0279_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_ddb3_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_9e55_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_1487_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_2ba7_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_7745_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_4528_Lambda_861 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointer_8a0d_Lambda_861 {
    pub _empty: u8,
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_6187_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_e081_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_1df1_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_b2ed_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_0279_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_7745_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerUnparked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_861 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestStateWithRawPointerParked) {
        Self::call(std::ptr::null::<Self>(), test);
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_861 {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestStateWithRawPointerParked)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointer_ddb3_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_9e55_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_1487_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_2ba7_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_4528_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(2, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

impl ToEachTheirOwnWithRawPointer_8a0d_Lambda_861 {
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestStateWithRawPointerParked) {
        InvokeGC(1, WithIsolateScopeMixin_d3d0::i_isolate(test as *const WithIsolateScopeMixin_d3d0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test {
    pub base: SharedHeapTestStateWithRawPointerParked,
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
        SharedHeapTestStateWithRawPointerParked::ctor(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_2ba7(this as *mut SharedHeapTestStateWithRawPointerParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_a42a::release({
                *t_4.p() = make_unique_d1c6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::dtor(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test {
    pub base: SharedHeapTestStateWithRawPointerParked,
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
        SharedHeapTestStateWithRawPointerParked::ctor(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_9e55(this as *mut SharedHeapTestStateWithRawPointerParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_3ce9::release({
                *t_4.p() = make_unique_09c4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::dtor(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test {
    pub base: SharedHeapTestStateWithRawPointerParked,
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
        SharedHeapTestStateWithRawPointerParked::ctor(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_4528(this as *mut SharedHeapTestStateWithRawPointerParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_3034::release({
                *t_4.p() = make_unique_3fee();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::dtor(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test {
    pub base: SharedHeapTestStateWithRawPointerParked,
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
        SharedHeapTestStateWithRawPointerParked::ctor(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_ddb3(this as *mut SharedHeapTestStateWithRawPointerParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_15a4::release({
                *t_4.p() = __Cr_make_unique_48da_712_648da();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::dtor(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test {
    pub base: SharedHeapTestStateWithRawPointerParked,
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
        SharedHeapTestStateWithRawPointerParked::ctor(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_1487(this as *mut SharedHeapTestStateWithRawPointerParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_0d4a::release({
                *t_4.p() = make_unique_5e7c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::dtor(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test {
    pub base: SharedHeapTestStateWithRawPointerParked,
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
        SharedHeapTestStateWithRawPointerParked::ctor(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_8a0d(this as *mut SharedHeapTestStateWithRawPointerParked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            GetTypeId_0a85(),
            SuiteApiResolver_49f8::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver_49f8::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            unique_ptr_b19a::release({
                *t_4.p() = __Cr_make_unique_e027_712_ee027();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::dtor(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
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
        SharedHeapTestStateWithRawPointerUnparked::ctor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_b2ed(this as *mut SharedHeapTestStateWithRawPointerUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_0d3f::release({
                *t_4.p() = make_unique_ac67();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::dtor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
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
        SharedHeapTestStateWithRawPointerUnparked::ctor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_0279(this as *mut SharedHeapTestStateWithRawPointerUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_5b32::release({
                *t_4.p() = make_unique_1e97();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnOldYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::dtor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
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
        SharedHeapTestStateWithRawPointerUnparked::ctor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_6187(this as *mut SharedHeapTestStateWithRawPointerUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_6e48::release({
                *t_4.p() = make_unique_a5b3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::dtor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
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
        SharedHeapTestStateWithRawPointerUnparked::ctor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_7745(this as *mut SharedHeapTestStateWithRawPointerUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_2d2c::release({
                *t_4.p() = make_unique_2d55();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnSharedYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::dtor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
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
        SharedHeapTestStateWithRawPointerUnparked::ctor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_1df1(this as *mut SharedHeapTestStateWithRawPointerUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            __Cr_unique_ptr_6433_f6433::release({
                *t_4.p() = make_unique_34e7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::dtor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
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
        SharedHeapTestStateWithRawPointerUnparked::ctor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ToEachTheirOwnWithRawPointer_e081(this as *mut SharedHeapTestStateWithRawPointerUnparked);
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
        string::ctor_0(t_1.p(), c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_d391(),
            SuiteApiResolver_e031::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver_e031::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_bc58::release({
                *t_4.p() = make_unique_4e9e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparked_ToEachTheirOwnYoungYoung_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::dtor(this as *mut SharedHeapTestStateWithRawPointerUnparked);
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
        let mut isolate_wrapper = rt::room!(IsolateWrapper);
        IsolateWrapper::ctor(&raw mut isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
        let client = IsolateWrapper::isolate(&raw const isolate_wrapper);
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
            Heap::UpdateExternalMemory(shared_heap, -UpdateExternalMemoryWorkerThread_Run_kAllocatedSize);
        }
        Semaphore::Signal((*this).sema_done_ as *mut Semaphore);
    }
}

pub const UpdateExternalMemoryWorkerThread_Run_kAllocatedSize: isize = GB as isize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test {
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(sema_done, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_done, 0);
        let _sema_done = rt::guard(sema_done);
        let mut thread = make_unique_d635(sema_done);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
        let local_isolate = Isolate::main_thread_local_isolate(WithIsolateScopeMixin_d3d0::i_isolate(
            this as *const WithIsolateScopeMixin_d3d0,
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    908,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                908,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                908,
            ),
            unique_ptr_109b::release({
                *t_4.p() = make_unique_6f98();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_UpdateExternalMemoryWorkerIsolate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test {
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_d3d0::i_isolate(this as *const WithIsolateScopeMixin_d3d0);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let source = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            10,
            allocation_type::kSharedOld,
            AllocationHint::new(),
        );
        let value = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            10,
            allocation_type::kSharedOld,
            AllocationHint::new(),
        );
        // Start incremental marking (shared GC) on the main isolate.
        Heap::StartIncrementalMarking(
            Isolate::heap(isolate),
            GCFlags::new_GCFlag(gc_flag::kNoFlags),
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            garbage_collector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        // Setup client isolate and run the write barrier.
        local_SetupClientIsolateAndRunCallback_Lambda_Lambda_57_18552(
            SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_TestBody_Lambda {
                raw_source: source.op_deref(),
                raw_value: value.op_deref(),
            },
        );
        WithIsolateScopeMixin_d3d0::InvokeMajorGC(this as *mut WithIsolateScopeMixin_d3d0, isolate);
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    919,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                919,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                919,
            ),
            unique_ptr_b65d::release({
                *t_4.p() = make_unique_856d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_WriteBarrierForRange_SharedHeapMarking_Test_TestBody_Lambda {
    pub raw_source: Tagged_FixedArray,
    pub raw_value: Tagged_FixedArray,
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
        let slot = TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
            (*this).raw_source.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            0,
        );
        slot.store(Tagged_Object::new_TaggedImpl_1_usize((*this).raw_value.base.base));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(Isolate::heap(i_client_isolate))).base.IsUnmarked((*this).raw_value.base),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
                    (*Heap::marking_state(Isolate::heap(i_client_isolate))).base.IsUnmarked((*this).raw_source.base),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
            slot.base.op_add(1),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(Isolate::heap(i_client_isolate))).base.IsMarked((*this).raw_value.base),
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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

// The index the shared rtts array is grown to up front, and the larger one the
// blocking thread asks for so that it has to grow the array again.
pub const kPreparedTypeIndex: u32 = 8;

pub const kBlockingTypeIndex: u32 = 4096;

// Runs into wasm_shared_canonical_types_mutex_ through production code, while
// the main thread holds it.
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
            SharedFlag::base_new_bool_ref_758fd(true),
        );
        Semaphore::Signal((*(*this).this_).sema_done_);
    }
}

// Fails the process if the interaction below does not finish. The deadlocked
// threads cannot report anything themselves, and a hung test would otherwise
// only be caught by the test runner's global timeout.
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test {
    pub base: TestJSSharedMemoryWithIsolate,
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
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_d3d0::i_isolate(this as *const WithIsolateScopeMixin_d3d0);
        rt::check!(Isolate::is_shared_space_isolate(isolate), V8_Fatal, c"isolate->is_shared_space_isolate()");
        let local_isolate = Isolate::main_thread_local_isolate(isolate);
        // Grow the shared rtts array once, so that the background thread's request
        // for a larger index gets past the fast path and has to take the mutex.
        TypeCanonicalizer::PrepareForCanonicalTypeId(
            isolate,
            CanonicalTypeIndex { base: TypeIndex { index: kPreparedTypeIndex } },
            SharedFlag::base_new_bool_ref_758fd(true),
        );
        rt::large!(sema_mutex_held, Semaphore);
        Semaphore::ctor(sema_mutex_held, 0);
        let _sema_mutex_held = rt::guard(sema_mutex_held);
        rt::large!(sema_done, Semaphore);
        Semaphore::ctor(sema_done, 0);
        let _sema_done = rt::guard(sema_done);
        let mut blocker = make_unique_3a37(sema_mutex_held, sema_done);
        let _blocker = rt::guard(&raw mut blocker);
        rt::check!(Thread::Start(&raw mut (*blocker.op_arrow()).base.base.base), V8_Fatal, c"blocker->Start()");
        rt::large!(watchdog, DeadlockWatchdogThread);
        DeadlockWatchdogThread::ctor(watchdog, sema_done);
        let _watchdog = rt::guard(watchdog);
        rt::check!(Thread::Start(watchdog as *mut Thread), V8_Fatal, c"watchdog.Start()");
        {
            let _lock = rt::scoped(MutexGuard::new(Isolate::wasm_shared_canonical_types_mutex(isolate)));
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
        string::ctor_0(t_1.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1024,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1024,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1024,
            ),
            unique_ptr_2f17::release({
                *t_4.p() = make_unique_48cc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTest_SharedCanonicalTypesMutexIsSafepointAware_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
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
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).empty_shared_heap, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTest_FlagImplications_Test {
    pub base: WithInternalIsolateMixin_38e2,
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
        WithInternalIsolateMixin_38e2::ctor(this as *mut WithInternalIsolateMixin_38e2);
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
                        string_view {
                            __data_: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size_: 49,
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
    *SharedHeapEmptyTest_FlagImplications_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_29e9);
        string::ctor_0(t_1.p(), c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1073,
                );
                t_2.live()
            },
            GetTypeId_af5f(),
            SuiteApiResolver_65dd::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1073,
            ),
            SuiteApiResolver_65dd::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1073,
            ),
            unique_ptr_29e9::release({
                *t_4.p() = make_unique_1f0a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapEmptyTest_FlagImplications_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin_38e2::dtor(this as *mut WithInternalIsolateMixin_38e2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTest_EmptySharedHeapPasses_Test {
    pub base: WithInternalIsolateMixin_38e2,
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
        WithInternalIsolateMixin_38e2::ctor(this as *mut WithInternalIsolateMixin_38e2);
        *(this as *mut *const rt::Table) =
            &raw const SharedHeapEmptyTest_EmptySharedHeapPasses_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FactoryBase_Factory::NewFixedArray(
            Isolate::factory(WithIsolateScopeMixin_3d84::i_isolate(this as *const WithIsolateScopeMixin_3d84))
                as *mut FactoryBase_Factory,
            10,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        FactoryBase_Factory::NewFixedArray(
            Isolate::factory(WithIsolateScopeMixin_3d84::i_isolate(this as *const WithIsolateScopeMixin_3d84))
                as *mut FactoryBase_Factory,
            10,
            allocation_type::kOld,
            AllocationHint::new(),
        );
        WithIsolateScopeMixin_3d84::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin_3d84,
            WithIsolateScopeMixin_3d84::i_isolate(this as *const WithIsolateScopeMixin_3d84),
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
        string::ctor_0(t_1.p(), c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1079,
                );
                t_2.live()
            },
            GetTypeId_af5f(),
            SuiteApiResolver_65dd::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1079,
            ),
            SuiteApiResolver_65dd::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1079,
            ),
            unique_ptr_a44f::release({
                *t_4.p() = make_unique_3485();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapEmptyTest_EmptySharedHeapPasses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin_38e2::dtor(this as *mut WithInternalIsolateMixin_38e2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTest_EmptySharedHeapCrashes_Test {
    pub base: WithInternalIsolateMixin_38e2,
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
        WithInternalIsolateMixin_38e2::ctor(this as *mut WithInternalIsolateMixin_38e2);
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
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
                                FactoryBase_Factory::NewFixedArray(
                                    Isolate::factory(WithIsolateScopeMixin_3d84::i_isolate(
                                        this as *const WithIsolateScopeMixin_3d84,
                                    )) as *mut FactoryBase_Factory,
                                    10,
                                    allocation_type::kSharedOld,
                                    AllocationHint::new(),
                                );
                                WithIsolateScopeMixin_3d84::InvokeMajorGC(
                                    this as *mut WithIsolateScopeMixin_3d84,
                                    WithIsolateScopeMixin_3d84::i_isolate(this as *const WithIsolateScopeMixin_3d84),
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
        string::ctor_0(t_1.p(), c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1085,
                );
                t_2.live()
            },
            GetTypeId_af5f(),
            SuiteApiResolver_65dd::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1085,
            ),
            SuiteApiResolver_65dd::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1085,
            ),
            unique_ptr_d50d::release({
                *t_4.p() = make_unique_d9fb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapEmptyTest_EmptySharedHeapCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin_38e2::dtor(this as *mut WithInternalIsolateMixin_38e2);
    }
}

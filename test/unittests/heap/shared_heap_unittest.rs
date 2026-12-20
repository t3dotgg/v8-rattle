// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/shared-heap-unittest.cc

use crate::instance_types;
use crate::experimental::redline::base::json_parser;
use crate::include::{v8_data, v8_isolate};
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::GB;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrPrepareSharedCanonicalTypeThread, UniquePtrSharedFixedArrayAllocationThread,
    UniquePtrSharedHeapEmptyTestEmptySharedHeapCrashesTest, UniquePtrSharedHeapEmptyTestEmptySharedHeapPassesTest,
    UniquePtrSharedHeapEmptyTestFlagImplicationsTest,
    UniquePtrSharedHeapNoClientsTestSharedCollectionWithoutClientsTest,
    UniquePtrSharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest,
    UniquePtrSharedHeapTestConcurrentAllocationInSharedMapSpaceTest,
    UniquePtrSharedHeapTestConcurrentAllocationInSharedOldSpaceTest,
    UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest,
    UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest,
    UniquePtrSharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest,
    UniquePtrSharedHeapTestSharedCollectionWithMultipleClientsTest,
    UniquePtrSharedHeapTestSharedCollectionWithOneClientTest,
    UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest,
    UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest,
    UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest,
    UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest,
    UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest,
    UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest,
    UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest,
    UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest,
    UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest,
    UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest,
    UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest,
    UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest,
    UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest,
    UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest,
    UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest,
    UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest,
    UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest,
    UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest,
    UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest,
    UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest,
    UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest,
    UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest,
    UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest,
    UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest,
    UniquePtrSharedHeapTestTrustedToSharedTrustedPointerOnClientTest,
    UniquePtrSharedHeapTestTrustedToSharedTrustedPointerTest,
    UniquePtrSharedHeapTestUpdateExternalMemoryWorkerIsolateTest,
    UniquePtrSharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest,
    UniquePtrSharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest, UniquePtrSharedLargeOldSpaceAllocationThread,
    UniquePtrSharedMapSpaceAllocationThread, UniquePtrSharedOldSpaceAllocationThread,
    UniquePtrSharedTrustedLargeObjectSpaceAllocationThread, UniquePtrSharedTrustedSpaceAllocationThread,
    UniquePtrStateWithHandle, UniquePtrStateWithRawPointer, UniquePtrTrustedToSharedTrustedPointerOnClient,
    UniquePtrUpdateExternalMemoryWorkerThread, allocator, default_delete, make_unique, make_unique_2, make_unique_bool,
    unique_ptr,
};
use crate::lib::optional::{
    OptionalMoveBaseHandleScope, OptionalMoveBaseIsolateWrapper, __optional_destruct_base, optional_2,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorFixedArrayHandleAllocator, VectorSharedFixedArrayAllocationThread, VectorSharedLargeOldSpaceAllocationThread,
    VectorSharedMapSpaceAllocationThread, VectorSharedOldSpaceAllocationThread,
    VectorSharedTrustedLargeObjectSpaceAllocationThread, VectorSharedTrustedSpaceAllocationThread,
    VectorTrustedToSharedTrustedPointerOnClient,
};
use crate::opaque::{HeapObjectSizeTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq_2, fatal, v8_fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::copies::base::logging::cmp_eq_impl_allocation_space;
use crate::src::d8::d8;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::heap::parked_scope::{ParkedScope, ParkingSemaphore, ParkingThread};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, TrustedFixedArray};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::is_trusted_byte_array_heap_object;
use crate::src::objects::objects::{Object, VARIABLE_SIZE_SENTINEL};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::value_type::{CanonicalTypeIndex, TypeIndex};
use crate::test_::common::noop_bytecode_verifier::NoOpBytecodeVerifier;
use crate::test_::unittests::copies::lib::memory::{
    make_unique_0_prepare_shared_canonical_type_thread, make_unique_0_trusted_to_shared_trusted_pointer_on_client,
    make_unique_0_update_external_memory_worker_thread,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_usize, cmp_helper_gt_gc_epoch,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_shared_heap_empty_test_platform, get_type_id_shared_heap_no_clients_test,
    get_type_id_shared_heap_test_state_with_handle_parked, get_type_id_shared_heap_test_state_with_handle_unparked,
    get_type_id_shared_heap_test_state_with_raw_pointer_parked,
    get_type_id_shared_heap_test_state_with_raw_pointer_unparked,
    get_type_id_test_js_shared_memory_with_isolate_with_heap_internals,
    get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin,
};
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope, WithHeapInternalsTestJSSharedMemoryWithIsolate, invoke_major_gc, invoke_minor_gc,
};
use crate::test_::unittests::test_utils::{
    CountersMode, IsolateWrapper, WithDefaultPlatformMixinVtable, WithInternalIsolateMixin,
    WithInternalIsolateMixinTestJSSharedMemoryWithContext, WithIsolateMixinSharedHeapEmptyTestPlatform,
    WithIsolateMixinTestJSSharedMemoryWithPlatform, WithIsolateScopeMixinVtable, WithJSSharedMemoryFeatureFlagsMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverSharedHeapEmptyTestPlatform,
    SuiteApiResolverSharedHeapTestStateWithHandleParked, SuiteApiResolverSharedHeapTestStateWithHandleUnparked,
    SuiteApiResolverSharedHeapTestStateWithRawPointerParked, SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked,
    SuiteApiResolverTestJSSharedMemoryWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapNoClientsTest {
    pub base: WithDefaultPlatformMixinVtable<WithJSSharedMemoryFeatureFlagsMixin>,
    pub shared_space_isolate: *mut Isolate,
    pub shared_space_isolate_wrapper: optional_2<IsolateWrapper, OptionalMoveBaseIsolateWrapper>,
}

impl SharedHeapNoClientsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<WithJSSharedMemoryFeatureFlagsMixin>::construct(
            this as *mut WithDefaultPlatformMixinVtable<WithJSSharedMemoryFeatureFlagsMixin>,
        );
        *(this as *mut *const rt::Table) = &raw const SHARED_HEAP_NO_CLIENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_space_isolate_wrapper = optional_2::<IsolateWrapper, OptionalMoveBaseIsolateWrapper>::new();
        optional_2::<IsolateWrapper, OptionalMoveBaseIsolateWrapper>::emplace_counters_mode(
            &raw mut (*this).shared_space_isolate_wrapper,
            &mut CountersMode::NoCounters,
        );
        (*this).shared_space_isolate =
            IsolateWrapper::i_isolate(optional_2::<IsolateWrapper, OptionalMoveBaseIsolateWrapper>::arrow_mut_2(
                &raw mut (*this).shared_space_isolate_wrapper,
            ));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const SHARED_HEAP_NO_CLIENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_space_isolate = std::ptr::null_mut::<Isolate>();
        optional_2::<IsolateWrapper, OptionalMoveBaseIsolateWrapper>::destroy(
            &raw mut (*this).shared_space_isolate_wrapper,
        );
        WithDefaultPlatformMixinVtable::<WithJSSharedMemoryFeatureFlagsMixin>::destroy(
            this as *mut WithDefaultPlatformMixinVtable<WithJSSharedMemoryFeatureFlagsMixin>,
        );
    }

    #[inline]
    pub unsafe fn i_shared_space_isolate(this: *mut Self) -> *mut Isolate { (*this).shared_space_isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapNoClientsTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapNoClientsTest),
    pub delete: unsafe fn(*mut SharedHeapNoClientsTest),
    pub set_up: unsafe fn(*mut SharedHeapNoClientsTest),
    pub tear_down: unsafe fn(*mut SharedHeapNoClientsTest),
    pub test_body: unsafe fn(*mut SharedHeapNoClientsTest),
    pub setup: unsafe fn(*mut SharedHeapNoClientsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_NO_CLIENTS_TEST_VTABLE: rt::Const<(rt::VTable<SharedHeapNoClientsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedHeapNoClientsTestVtable {
            destroy: SharedHeapNoClientsTest::destroy,
            delete: |p0| unsafe {
                SharedHeapNoClientsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub const DEFAULT_NUM_ITERATIONS: i32 = 2000;

pub unsafe fn setup_client_isolate_and_run_callback<Callback: Copy>(callback: Callback)
where
    Callback: Call,
{
    rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, false));
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(IsolateScope::new(client_isolate));
    <Callback as Call>::call(&raw const callback, client_isolate, i_client_isolate);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedOldSpaceAllocationThread {
    pub base: ParkingThread,
}

impl SharedOldSpaceAllocationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedOldSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_OLD_SPACE_ALLOCATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback::<SharedOldSpaceAllocationThreadRunClosure>(
            SharedOldSpaceAllocationThreadRunClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedOldSpaceAllocationThreadRunClosure {
    pub _empty: u8,
}

impl SharedOldSpaceAllocationThreadRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        for _ in 0..DEFAULT_NUM_ITERATIONS {
            FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                10,
                AllocationType::SharedOld,
                AllocationHint::new(),
            );
        }
        invoke_major_gc(i_client_isolate);
        pump_message_loop(V8::get_current_platform(), client_isolate, MessageLoopBehavior::DoNotWait);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedOldSpaceAllocationThreadVtable {
    pub destroy: unsafe fn(*mut SharedOldSpaceAllocationThread),
    pub delete: unsafe fn(*mut SharedOldSpaceAllocationThread),
    pub run: unsafe fn(*mut SharedOldSpaceAllocationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SharedOldSpaceAllocationThread),
    pub dispatch: unsafe fn(*mut SharedOldSpaceAllocationThread),
}

pub static SHARED_OLD_SPACE_ALLOCATION_THREAD_VTABLE: rt::Const<(rt::VTable<SharedOldSpaceAllocationThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedOldSpaceAllocationThreadVtable {
            destroy: SharedOldSpaceAllocationThread::destroy,
            delete: |p0| unsafe {
                SharedOldSpaceAllocationThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: SharedOldSpaceAllocationThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl json_parser::Construct for SharedOldSpaceAllocationThread {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SharedOldSpaceAllocationThread::construct(this) }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate);
}

impl Call for SharedOldSpaceAllocationThreadRunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        SharedOldSpaceAllocationThreadRunClosure::call(this, client_isolate, i_client_isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedOldSpaceTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestConcurrentAllocationInSharedOldSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )),
            SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestConcurrentAllocationInSharedOldSpaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConcurrentAllocationInSharedOldSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                91,
            ),
            UniquePtrSharedHeapTestConcurrentAllocationInSharedOldSpaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestConcurrentAllocationInSharedOldSpaceTest>>(TestFactoryImplVtable::<SharedHeapTestConcurrentAllocationInSharedOldSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_old_space_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        rt::scoped!(VectorSharedOldSpaceAllocationThread, threads = VectorSharedOldSpaceAllocationThread::new());
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrSharedOldSpaceAllocationThread,
                thread = make_unique_2::<SharedOldSpaceAllocationThread>()
            );
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedOldSpaceAllocationThread::push_back_move(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_old_space_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestConcurrentAllocationInSharedOldSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_OLD_SPACE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedOldSpaceTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedOldSpaceTest),
    pub delete: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedOldSpaceTest),
    pub set_up: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedOldSpaceTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedOldSpaceTest),
    pub test_body: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedOldSpaceTest),
    pub setup:
        unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedOldSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_OLD_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestConcurrentAllocationInSharedOldSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestConcurrentAllocationInSharedOldSpaceTestVtable {
        destroy: SharedHeapTestConcurrentAllocationInSharedOldSpaceTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestConcurrentAllocationInSharedOldSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestConcurrentAllocationInSharedOldSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl d8::Call for SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure::call(this, parked)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest {
    pub base: WithHeapInternalsTestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest {
    pub unsafe fn test_body(this: *mut Self) {
        check!(
            Isolate::is_shared_space_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>
            )),
            c"i_isolate()->is_shared_space_isolate()"
        );
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>
            ))
        );
        WithHeapInternalsTestJSSharedMemoryWithIsolate::simulate_full_space(Heap::shared_trusted_space(
            WithHeapInternalsTestJSSharedMemoryWithIsolate::heap(
                this as *const WithHeapInternalsTestJSSharedMemoryWithIsolate,
            ),
        ) as *mut PagedSpace);
        WithHeapInternalsTestJSSharedMemoryWithIsolate::set_force_gc_on_next_allocation(
            this as *mut WithHeapInternalsTestJSSharedMemoryWithIsolate,
            true,
        );
        let initial_gc_count = Heap::gc_count(WithHeapInternalsTestJSSharedMemoryWithIsolate::heap(
            this as *const WithHeapInternalsTestJSSharedMemoryWithIsolate,
        ));
        let array = DirectHandle::<TrustedByteArray>::from_handle(FactoryBase::<Factory>::new_trusted_byte_array(
            Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )) as *mut FactoryBase<Factory>,
            16,
            AllocationType::SharedTrusted,
        ));
        let _cmp = cmp_eq_impl_allocation_space(
            BaseSpace::identity(BasePage::owner(MemoryChunk::metadata(MemoryChunk::from_heap_object::<
                TrustedByteArray,
            >(array.deref())))),
            AllocationSpace::SHARED_TRUSTED_SPACE,
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"MemoryChunk::FromHeapObject(*array)->Metadata()->owner()->identity() == SHARED_TRUSTED_SPACE"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_gc_epoch(
                &raw mut gtest_ar,
                c"heap()->gc_count()".as_ptr(),
                c"initial_gc_count".as_ptr(),
                &Heap::gc_count(WithHeapInternalsTestJSSharedMemoryWithIsolate::heap(
                    this as *const WithHeapInternalsTestJSSharedMemoryWithIsolate,
                )),
                &raw const initial_gc_count,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SHARED_HEAP_TEST_WITH_INTERNALS_ALLOCATION_GC_IN_SHARED_TRUSTED_SPACE_ON_MAIN_ISOLATE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_with_internals_allocation_gc_in_shared_trusted_space_on_main_isolate_test_test_info()
 {
    *SHARED_HEAP_TEST_WITH_INTERNALS_ALLOCATION_GC_IN_SHARED_TRUSTED_SPACE_ON_MAIN_ISOLATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestWithInternals".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AllocationGCInSharedTrustedSpaceOnMainIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            get_type_id_test_js_shared_memory_with_isolate_with_heap_internals(),
            SuiteApiResolver::<WithHeapInternalsTestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver::<WithHeapInternalsTestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                108,
            ),
            UniquePtrSharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest>>(TestFactoryImplVtable::<SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest>::new_shared_heap_test_with_internals_allocation_gc_in_shared_trusted_space_on_main_isolate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestJSSharedMemoryWithIsolate::construct(
            this as *mut WithHeapInternalsTestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_WITH_INTERNALS_ALLOCATION_GC_IN_SHARED_TRUSTED_SPACE_ON_MAIN_ISOLATE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestJSSharedMemoryWithIsolate::destroy(
            this as *mut WithHeapInternalsTestJSSharedMemoryWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest),
    pub delete: unsafe fn(*mut SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest),
    pub set_up: unsafe fn(*mut SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest),
    pub test_body: unsafe fn(*mut SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_WITH_INTERNALS_ALLOCATION_GC_IN_SHARED_TRUSTED_SPACE_ON_MAIN_ISOLATE_TEST_VTABLE:
    rt::Const<(rt::VTable<SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTestVtable {
            destroy: SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest::destroy,
            delete: |p0| unsafe {
                SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpaceAllocationThread {
    pub base: ParkingThread,
}

impl SharedTrustedSpaceAllocationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedTrustedSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_TRUSTED_SPACE_ALLOCATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback::<SharedTrustedSpaceAllocationThreadRunClosure>(
            SharedTrustedSpaceAllocationThreadRunClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpaceAllocationThreadRunClosure {
    pub _empty: u8,
}

impl SharedTrustedSpaceAllocationThreadRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        for _ in 0..2000i32 {
            FactoryBase::<Factory>::new_trusted_byte_array(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                10,
                AllocationType::SharedTrusted,
            );
        }
        invoke_major_gc(i_client_isolate);
        pump_message_loop(V8::get_current_platform(), client_isolate, MessageLoopBehavior::DoNotWait);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpaceAllocationThreadVtable {
    pub destroy: unsafe fn(*mut SharedTrustedSpaceAllocationThread),
    pub delete: unsafe fn(*mut SharedTrustedSpaceAllocationThread),
    pub run: unsafe fn(*mut SharedTrustedSpaceAllocationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SharedTrustedSpaceAllocationThread),
    pub dispatch: unsafe fn(*mut SharedTrustedSpaceAllocationThread),
}

pub static SHARED_TRUSTED_SPACE_ALLOCATION_THREAD_VTABLE: rt::Const<(
    rt::VTable<SharedTrustedSpaceAllocationThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedTrustedSpaceAllocationThreadVtable {
        destroy: SharedTrustedSpaceAllocationThread::destroy,
        delete: |p0| unsafe {
            SharedTrustedSpaceAllocationThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: SharedTrustedSpaceAllocationThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl json_parser::Construct for SharedTrustedSpaceAllocationThread {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SharedTrustedSpaceAllocationThread::construct(this) }
}

impl Call for SharedTrustedSpaceAllocationThreadRunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        SharedTrustedSpaceAllocationThreadRunClosure::call(this, client_isolate, i_client_isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )),
            SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_trusted_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConcurrentAllocationInSharedTrustedSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                151,
            ),
            UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest>,
                >(TestFactoryImplVtable::<
                    SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest,
                >::new_shared_heap_test_concurrent_allocation_in_shared_trusted_space_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        rt::scoped!(
            VectorSharedTrustedSpaceAllocationThread,
            threads = VectorSharedTrustedSpaceAllocationThread::new()
        );
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrSharedTrustedSpaceAllocationThread,
                thread = make_unique_2::<SharedTrustedSpaceAllocationThread>()
            );
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedTrustedSpaceAllocationThread::push_back_move(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_trusted_space_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_SPACE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest),
    pub delete: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest),
    pub set_up: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest),
    pub test_body: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestVtable {
        destroy: SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl d8::Call for SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure::call(this, parked)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeOldSpaceAllocationThread {
    pub base: ParkingThread,
}

impl SharedLargeOldSpaceAllocationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedOldSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_LARGE_OLD_SPACE_ALLOCATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback::<SharedLargeOldSpaceAllocationThreadRunClosure>(
            SharedLargeOldSpaceAllocationThreadRunClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeOldSpaceAllocationThreadRunClosure {
    pub _empty: u8,
}

impl SharedLargeOldSpaceAllocationThreadRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        let num_iterations: i32 = 50;
        for _ in 0..num_iterations {
            let _inner_scope = rt::scoped(HandleScope::new(i_client_isolate));
            let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                (MAX_REGULAR_HEAP_OBJECT_SIZE / TAGGED_SIZE) as u32,
                AllocationType::SharedOld,
                AllocationHint::new(),
            ));
            check!(
                BasePage::is_large(BasePage::from_heap_object_isolate(i_client_isolate, fixed_array.deref().base)),
                c"BasePage::FromHeapObject(i_client_isolate, *fixed_array) ->is_large()"
            );
        }
        invoke_major_gc(i_client_isolate);
        pump_message_loop(V8::get_current_platform(), client_isolate, MessageLoopBehavior::DoNotWait);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeOldSpaceAllocationThreadVtable {
    pub destroy: unsafe fn(*mut SharedLargeOldSpaceAllocationThread),
    pub delete: unsafe fn(*mut SharedLargeOldSpaceAllocationThread),
    pub run: unsafe fn(*mut SharedLargeOldSpaceAllocationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SharedLargeOldSpaceAllocationThread),
    pub dispatch: unsafe fn(*mut SharedLargeOldSpaceAllocationThread),
}

pub static SHARED_LARGE_OLD_SPACE_ALLOCATION_THREAD_VTABLE: rt::Const<(
    rt::VTable<SharedLargeOldSpaceAllocationThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedLargeOldSpaceAllocationThreadVtable {
        destroy: SharedLargeOldSpaceAllocationThread::destroy,
        delete: |p0| unsafe {
            SharedLargeOldSpaceAllocationThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: SharedLargeOldSpaceAllocationThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl json_parser::Construct for SharedLargeOldSpaceAllocationThread {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SharedLargeOldSpaceAllocationThread::construct(this) }
}

impl Call for SharedLargeOldSpaceAllocationThreadRunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        SharedLargeOldSpaceAllocationThreadRunClosure::call(this, client_isolate, i_client_isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )),
            SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_LARGE_OLD_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_large_old_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_LARGE_OLD_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConcurrentAllocationInSharedLargeOldSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                200,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                200,
            ),
            UniquePtrSharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest>,
                >(TestFactoryImplVtable::<
                    SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest,
                >::new_shared_heap_test_concurrent_allocation_in_shared_large_old_space_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        rt::scoped!(
            VectorSharedLargeOldSpaceAllocationThread,
            threads = VectorSharedLargeOldSpaceAllocationThread::new()
        );
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrSharedLargeOldSpaceAllocationThread,
                thread = make_unique_2::<SharedLargeOldSpaceAllocationThread>()
            );
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedLargeOldSpaceAllocationThread::push_back_move(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_large_old_space_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_LARGE_OLD_SPACE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest),
    pub delete: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest),
    pub set_up: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest),
    pub test_body: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_LARGE_OLD_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestVtable {
        destroy: SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl d8::Call for SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure::call(this, parked)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpaceAllocationThread {
    pub base: ParkingThread,
}

impl SharedTrustedLargeObjectSpaceAllocationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedTrustedLargeObjectSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_TRUSTED_LARGE_OBJECT_SPACE_ALLOCATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback::<SharedTrustedLargeObjectSpaceAllocationThreadRunClosure>(
            SharedTrustedLargeObjectSpaceAllocationThreadRunClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpaceAllocationThreadRunClosure {
    pub _empty: u8,
}

impl SharedTrustedLargeObjectSpaceAllocationThreadRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        let num_iterations: i32 = 50;
        for _ in 0..num_iterations {
            let _inner_scope = rt::scoped(HandleScope::new(i_client_isolate));
            let fixed_array =
                DirectHandle::<TrustedByteArray>::from_handle(FactoryBase::<Factory>::new_trusted_byte_array(
                    Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                    MAX_REGULAR_HEAP_OBJECT_SIZE as u32,
                    AllocationType::SharedTrusted,
                ));
            check!(
                BasePage::is_large(BasePage::from_heap_object_isolate(i_client_isolate, fixed_array.deref().base)),
                c"BasePage::FromHeapObject(i_client_isolate, *fixed_array) ->is_large()"
            );
        }
        invoke_major_gc(i_client_isolate);
        pump_message_loop(V8::get_current_platform(), client_isolate, MessageLoopBehavior::DoNotWait);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpaceAllocationThreadVtable {
    pub destroy: unsafe fn(*mut SharedTrustedLargeObjectSpaceAllocationThread),
    pub delete: unsafe fn(*mut SharedTrustedLargeObjectSpaceAllocationThread),
    pub run: unsafe fn(*mut SharedTrustedLargeObjectSpaceAllocationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SharedTrustedLargeObjectSpaceAllocationThread),
    pub dispatch: unsafe fn(*mut SharedTrustedLargeObjectSpaceAllocationThread),
}

pub static SHARED_TRUSTED_LARGE_OBJECT_SPACE_ALLOCATION_THREAD_VTABLE: rt::Const<(
    rt::VTable<SharedTrustedLargeObjectSpaceAllocationThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedTrustedLargeObjectSpaceAllocationThreadVtable {
        destroy: SharedTrustedLargeObjectSpaceAllocationThread::destroy,
        delete: |p0| unsafe {
            SharedTrustedLargeObjectSpaceAllocationThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: SharedTrustedLargeObjectSpaceAllocationThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl json_parser::Construct for SharedTrustedLargeObjectSpaceAllocationThread {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SharedTrustedLargeObjectSpaceAllocationThread::construct(this) }
}

impl Call for SharedTrustedLargeObjectSpaceAllocationThreadRunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        SharedTrustedLargeObjectSpaceAllocationThreadRunClosure::call(this, client_isolate, i_client_isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )),
            SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_LARGE_OBJECT_SPACE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_trusted_large_object_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_LARGE_OBJECT_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConcurrentAllocationInSharedTrustedLargeObjectSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                249,
            ),
            UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest>>(TestFactoryImplVtable::<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_trusted_large_object_space_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        rt::scoped!(
            VectorSharedTrustedLargeObjectSpaceAllocationThread,
            threads = VectorSharedTrustedLargeObjectSpaceAllocationThread::new()
        );
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrSharedTrustedLargeObjectSpaceAllocationThread,
                thread = make_unique_2::<SharedTrustedLargeObjectSpaceAllocationThread>()
            );
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedTrustedLargeObjectSpaceAllocationThread::push_back_move(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_trusted_large_object_space_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_LARGE_OBJECT_SPACE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest),
    pub delete: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest),
    pub set_up: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest),
    pub test_body: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_LARGE_OBJECT_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestVtable {
        destroy: SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl d8::Call for SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure::call(this, parked)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestTrustedToSharedTrustedPointerTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestTrustedToSharedTrustedPointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let constant_pool =
            DirectHandle::<TrustedFixedArray>::from_handle(FactoryBase::<Factory>::new_trusted_fixed_array(
                factory as *mut FactoryBase<Factory>,
                0,
                AllocationType::Trusted,
            ));
        let handler_table =
            DirectHandle::<TrustedByteArray>::from_handle(FactoryBase::<Factory>::new_trusted_byte_array(
                factory as *mut FactoryBase<Factory>,
                3,
                AllocationType::SharedTrusted,
            ));
        let _cmp = cmp_eq_impl_allocation_space(
            BaseSpace::identity(BasePage::owner(MemoryChunk::metadata(MemoryChunk::from_heap_object::<
                TrustedByteArray,
            >(handler_table.deref())))),
            AllocationSpace::SHARED_TRUSTED_SPACE,
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"MemoryChunk::FromHeapObject(*handler_table) ->Metadata() ->owner() ->identity() == SHARED_TRUSTED_SPACE"
        );
        // Use random bytes here since we don't ever run the bytecode.
        let raw_bytes_size = size_of::<[u8; 4]>() as i32;
        let frame_size: i32 = 32;
        let parameter_count: u16 = 2;
        let max_arguments: u16 = 0;
        let bc = FactoryBase::<Factory>::new_bytecode_array::<Isolate>(
            factory as *mut FactoryBase<Factory>,
            raw_bytes_size,
            RAW_BYTES.p() as *const u8,
            frame_size,
            parameter_count,
            max_arguments,
            constant_pool,
            handler_table,
        );
        // We still need to verify the bytecode, otherwise the bytecode array won't
        // be published (be sandbox-accessible), causing the GC to be surprised. We
        // use a no-op verifier here since this test uses invalid bytecode.
        NoOpBytecodeVerifier::verify(
            IsolateForSandbox::new::<Isolate>(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )),
            bc,
        );
        let _cmp = cmp_eq_impl_allocation_space(
            BaseSpace::identity(BasePage::owner(MemoryChunk::metadata(
                MemoryChunk::from_heap_object::<BytecodeArray>(bc.deref()),
            ))),
            AllocationSpace::TRUSTED_SPACE,
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"MemoryChunk::FromHeapObject(*bc)->Metadata()->owner()->identity() == TRUSTED_SPACE"
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::invoke_major_gc(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            isolate,
        );
    }
}

pub static SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_trusted_to_shared_trusted_pointer_test_test_info() {
    *SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestTrustedToSharedTrustedPointerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TrustedToSharedTrustedPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                268,
            ),
            UniquePtrSharedHeapTestTrustedToSharedTrustedPointerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestTrustedToSharedTrustedPointerTest>>(TestFactoryImplVtable::<SharedHeapTestTrustedToSharedTrustedPointerTest>::new_shared_heap_test_trusted_to_shared_trusted_pointer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Use random bytes here since we don't ever run the bytecode.
pub static RAW_BYTES: rt::Const<[u8; 4]> = rt::Const::new([1, 2, 3, 4]);

impl SharedHeapTestTrustedToSharedTrustedPointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestTrustedToSharedTrustedPointerTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerTest),
    pub delete: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerTest),
    pub set_up: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerTest),
    pub test_body: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerTest),
    pub setup: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestTrustedToSharedTrustedPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestTrustedToSharedTrustedPointerTestVtable {
        destroy: SharedHeapTestTrustedToSharedTrustedPointerTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestTrustedToSharedTrustedPointerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestTrustedToSharedTrustedPointerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedToSharedTrustedPointerOnClient {
    pub base: ParkingThread,
    pub sema_ready: *mut ParkingSemaphore,
    pub sema_done: *mut ParkingSemaphore,
}

impl TrustedToSharedTrustedPointerOnClient {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, sem_ready: *mut ParkingSemaphore, sema_done: *mut ParkingSemaphore) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"TrustedToSharedTrustedPointerOnClient".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_VTABLE.0.0.slots as *const rt::Table;
        (*this).sema_ready = sem_ready;
        (*this).sema_done = sema_done;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback::<TrustedToSharedTrustedPointerOnClientRunClosure>(
            TrustedToSharedTrustedPointerOnClientRunClosure { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedToSharedTrustedPointerOnClientRunClosure {
    pub this_: *mut TrustedToSharedTrustedPointerOnClient,
}

impl TrustedToSharedTrustedPointerOnClientRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        let factory = Isolate::factory(i_client_isolate);
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        let keep_alive_bc: DirectHandle<BytecodeArray> = {
            rt::scoped!(HandleScope, nested_scope = HandleScope::new(i_client_isolate));
            let constant_pool =
                DirectHandle::<TrustedFixedArray>::from_handle(FactoryBase::<Factory>::new_trusted_fixed_array(
                    factory as *mut FactoryBase<Factory>,
                    0,
                    AllocationType::Trusted,
                ));
            let handler_table =
                DirectHandle::<TrustedByteArray>::from_handle(FactoryBase::<Factory>::new_trusted_byte_array(
                    factory as *mut FactoryBase<Factory>,
                    3,
                    AllocationType::SharedTrusted,
                ));
            let _cmp = cmp_eq_impl_allocation_space(
                BaseSpace::identity(BasePage::owner(MemoryChunk::metadata(MemoryChunk::from_heap_object::<
                    TrustedByteArray,
                >(handler_table.deref())))),
                AllocationSpace::SHARED_TRUSTED_SPACE,
            );
            rt::check!(_cmp, v8_fatal, c"MemoryChunk::FromHeapObject(*handler_table) ->Metadata() ->owner() ->identity() == SHARED_TRUSTED_SPACE");
            // Use random bytes here since we don't ever run the bytecode.
            let raw_bytes_size = size_of::<[u8; 4]>() as i32;
            let frame_size: i32 = 32;
            let parameter_count: u16 = 2;
            let max_arguments: u16 = 0;
            let bc = FactoryBase::<Factory>::new_bytecode_array::<Isolate>(
                factory as *mut FactoryBase<Factory>,
                raw_bytes_size,
                RUN_RAW_BYTES.p() as *const u8,
                frame_size,
                parameter_count,
                max_arguments,
                constant_pool,
                handler_table,
            );
            DirectHandle::<BytecodeArray>::from_handle(HandleScope::close_and_escape::<BytecodeArray>(
                &raw mut nested_scope,
                bc,
            ))
        };
        Semaphore::signal((*(*this).this_).sema_ready as *mut Semaphore);
        ParkingSemaphore::parked_wait_local_isolate(
            (*(*this).this_).sema_done,
            Isolate::main_thread_local_isolate(i_client_isolate),
        );
        let handler_table = BytecodeArray::handler_table(keep_alive_bc.arrow().arrow().arrow());
        check!(is_trusted_byte_array_heap_object(handler_table.base), c"IsTrustedByteArray(handler_table)");
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
                handler_table.arrow() as *const TrustedFixedArrayBase
            )),
            3,
            c"handler_table->length().value() == 3u"
        );
        pump_message_loop(V8::get_current_platform(), client_isolate, MessageLoopBehavior::DoNotWait);
    }
}

/// Use random bytes here since we don't ever run the bytecode.
pub static RUN_RAW_BYTES: rt::Const<[u8; 4]> = rt::Const::new([1, 2, 3, 4]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedToSharedTrustedPointerOnClientVtable {
    pub destroy: unsafe fn(*mut TrustedToSharedTrustedPointerOnClient),
    pub delete: unsafe fn(*mut TrustedToSharedTrustedPointerOnClient),
    pub run: unsafe fn(*mut TrustedToSharedTrustedPointerOnClient),
    pub notify_started_and_dispatch: unsafe fn(*mut TrustedToSharedTrustedPointerOnClient),
    pub dispatch: unsafe fn(*mut TrustedToSharedTrustedPointerOnClient),
}

pub static TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_VTABLE: rt::Const<(
    rt::VTable<TrustedToSharedTrustedPointerOnClientVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrustedToSharedTrustedPointerOnClientVtable {
        destroy: TrustedToSharedTrustedPointerOnClient::destroy,
        delete: |p0| unsafe {
            TrustedToSharedTrustedPointerOnClient::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: TrustedToSharedTrustedPointerOnClient::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl Call for TrustedToSharedTrustedPointerOnClientRunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        TrustedToSharedTrustedPointerOnClientRunClosure::call(this, client_isolate, i_client_isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestTrustedToSharedTrustedPointerOnClientTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestTrustedToSharedTrustedPointerOnClientTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            VectorTrustedToSharedTrustedPointerOnClient,
            threads = VectorTrustedToSharedTrustedPointerOnClient::new()
        );
        let threads_2: i32 = 4;
        rt::object!(sema_ready = ParkingSemaphore::construct(0));
        rt::object!(sema_done = ParkingSemaphore::construct(0));
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrTrustedToSharedTrustedPointerOnClient,
                thread = make_unique_0_trusted_to_shared_trusted_pointer_on_client(sema_ready, sema_done)
            );
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorTrustedToSharedTrustedPointerOnClient::push_back_move(&raw mut threads, &raw mut thread);
        }
        let local_isolate = Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        ));
        for _ in 0..threads_2 {
            ParkingSemaphore::parked_wait_local_isolate(sema_ready, local_isolate);
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::invoke_major_gc(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            ),
        );
        for _ in 0..threads_2 {
            Semaphore::signal(sema_done as *mut Semaphore);
        }
        ParkingThread::parked_join_all_local_isolate::<TrustedToSharedTrustedPointerOnClient>(
            local_isolate,
            &raw const threads,
        );
    }
}

pub static SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_trusted_to_shared_trusted_pointer_on_client_test_test_info() {
    *SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestTrustedToSharedTrustedPointerOnClientTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TrustedToSharedTrustedPointerOnClient".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                364,
            ),
            UniquePtrSharedHeapTestTrustedToSharedTrustedPointerOnClientTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestTrustedToSharedTrustedPointerOnClientTest>>(TestFactoryImplVtable::<SharedHeapTestTrustedToSharedTrustedPointerOnClientTest>::new_shared_heap_test_trusted_to_shared_trusted_pointer_on_client_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestTrustedToSharedTrustedPointerOnClientTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestTrustedToSharedTrustedPointerOnClientTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerOnClientTest),
    pub delete: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerOnClientTest),
    pub set_up: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerOnClientTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerOnClientTest),
    pub test_body: unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerOnClientTest),
    pub setup:
        unsafe fn(*mut SharedHeapTestTrustedToSharedTrustedPointerOnClientTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestTrustedToSharedTrustedPointerOnClientTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestTrustedToSharedTrustedPointerOnClientTestVtable {
        destroy: SharedHeapTestTrustedToSharedTrustedPointerOnClientTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestTrustedToSharedTrustedPointerOnClientTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestTrustedToSharedTrustedPointerOnClientTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMapSpaceAllocationThread {
    pub base: ParkingThread,
}

impl SharedMapSpaceAllocationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedMapSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_MAP_SPACE_ALLOCATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback::<SharedMapSpaceAllocationThreadRunClosure>(
            SharedMapSpaceAllocationThreadRunClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMapSpaceAllocationThreadRunClosure {
    pub _empty: u8,
}

impl SharedMapSpaceAllocationThreadRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        for _ in 0..DEFAULT_NUM_ITERATIONS {
            Factory::new_contextless_map(
                Isolate::factory(i_client_isolate),
                instance_types::NATIVE_CONTEXT_TYPE,
                VARIABLE_SIZE_SENTINEL,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::SharedMap,
            );
        }
        invoke_major_gc(i_client_isolate);
        pump_message_loop(V8::get_current_platform(), client_isolate, MessageLoopBehavior::DoNotWait);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMapSpaceAllocationThreadVtable {
    pub destroy: unsafe fn(*mut SharedMapSpaceAllocationThread),
    pub delete: unsafe fn(*mut SharedMapSpaceAllocationThread),
    pub run: unsafe fn(*mut SharedMapSpaceAllocationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SharedMapSpaceAllocationThread),
    pub dispatch: unsafe fn(*mut SharedMapSpaceAllocationThread),
}

pub static SHARED_MAP_SPACE_ALLOCATION_THREAD_VTABLE: rt::Const<(rt::VTable<SharedMapSpaceAllocationThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedMapSpaceAllocationThreadVtable {
            destroy: SharedMapSpaceAllocationThread::destroy,
            delete: |p0| unsafe {
                SharedMapSpaceAllocationThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: SharedMapSpaceAllocationThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl json_parser::Construct for SharedMapSpaceAllocationThread {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SharedMapSpaceAllocationThread::construct(this) }
}

impl Call for SharedMapSpaceAllocationThreadRunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        SharedMapSpaceAllocationThreadRunClosure::call(this, client_isolate, i_client_isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedMapSpaceTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestConcurrentAllocationInSharedMapSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )),
            SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_MAP_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_map_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_MAP_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestConcurrentAllocationInSharedMapSpaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConcurrentAllocationInSharedMapSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                419,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                419,
            ),
            UniquePtrSharedHeapTestConcurrentAllocationInSharedMapSpaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestConcurrentAllocationInSharedMapSpaceTest>>(TestFactoryImplVtable::<SharedHeapTestConcurrentAllocationInSharedMapSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_map_space_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        rt::scoped!(VectorSharedMapSpaceAllocationThread, threads = VectorSharedMapSpaceAllocationThread::new());
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrSharedMapSpaceAllocationThread,
                thread = make_unique_2::<SharedMapSpaceAllocationThread>()
            );
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedMapSpaceAllocationThread::push_back_move(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_map_space_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestConcurrentAllocationInSharedMapSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_MAP_SPACE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedMapSpaceTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedMapSpaceTest),
    pub delete: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedMapSpaceTest),
    pub set_up: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedMapSpaceTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedMapSpaceTest),
    pub test_body: unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedMapSpaceTest),
    pub setup:
        unsafe fn(*mut SharedHeapTestConcurrentAllocationInSharedMapSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_MAP_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestConcurrentAllocationInSharedMapSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestConcurrentAllocationInSharedMapSpaceTestVtable {
        destroy: SharedHeapTestConcurrentAllocationInSharedMapSpaceTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestConcurrentAllocationInSharedMapSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestConcurrentAllocationInSharedMapSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl d8::Call for SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure::call(this, parked)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapNoClientsTestSharedCollectionWithoutClientsTest {
    pub base: SharedHeapNoClientsTest,
}

impl SharedHeapNoClientsTestSharedCollectionWithoutClientsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Set a "current isolate" so we can access pointer tables etc during GC.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(SharedHeapNoClientsTest::i_shared_space_isolate(
            this as *mut SharedHeapNoClientsTest,
        )));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(
            SharedHeapNoClientsTest::i_shared_space_isolate(this as *mut SharedHeapNoClientsTest),
        ));
        invoke_major_gc(SharedHeapNoClientsTest::i_shared_space_isolate(this as *mut SharedHeapNoClientsTest));
    }
}

pub static SHARED_HEAP_NO_CLIENTS_TEST_SHARED_COLLECTION_WITHOUT_CLIENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_no_clients_test_shared_collection_without_clients_test_test_info() {
    *SHARED_HEAP_NO_CLIENTS_TEST_SHARED_COLLECTION_WITHOUT_CLIENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapNoClientsTestSharedCollectionWithoutClientsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapNoClientsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedCollectionWithoutClients".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_no_clients_test(),
            SuiteApiResolver::<SharedHeapNoClientsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                435,
            ),
            SuiteApiResolver::<SharedHeapNoClientsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                435,
            ),
            UniquePtrSharedHeapNoClientsTestSharedCollectionWithoutClientsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SharedHeapNoClientsTestSharedCollectionWithoutClientsTest>,
                >(TestFactoryImplVtable::<
                    SharedHeapNoClientsTestSharedCollectionWithoutClientsTest,
                >::new_shared_heap_no_clients_test_shared_collection_without_clients_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapNoClientsTestSharedCollectionWithoutClientsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapNoClientsTest::construct(this as *mut SharedHeapNoClientsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_NO_CLIENTS_TEST_SHARED_COLLECTION_WITHOUT_CLIENTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedHeapNoClientsTest::destroy(this as *mut SharedHeapNoClientsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapNoClientsTestSharedCollectionWithoutClientsTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapNoClientsTestSharedCollectionWithoutClientsTest),
    pub delete: unsafe fn(*mut SharedHeapNoClientsTestSharedCollectionWithoutClientsTest),
    pub set_up: unsafe fn(*mut SharedHeapNoClientsTestSharedCollectionWithoutClientsTest),
    pub tear_down: unsafe fn(*mut SharedHeapNoClientsTestSharedCollectionWithoutClientsTest),
    pub test_body: unsafe fn(*mut SharedHeapNoClientsTestSharedCollectionWithoutClientsTest),
    pub setup:
        unsafe fn(*mut SharedHeapNoClientsTestSharedCollectionWithoutClientsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_NO_CLIENTS_TEST_SHARED_COLLECTION_WITHOUT_CLIENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapNoClientsTestSharedCollectionWithoutClientsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapNoClientsTestSharedCollectionWithoutClientsTestVtable {
        destroy: SharedHeapNoClientsTestSharedCollectionWithoutClientsTest::destroy,
        delete: |p0| unsafe {
            SharedHeapNoClientsTestSharedCollectionWithoutClientsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapNoClientsTestSharedCollectionWithoutClientsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn allocate_in_shared_heap(iterations: i32) {
    setup_client_isolate_and_run_callback::<AllocateInSharedHeapClosure>(AllocateInSharedHeapClosure { iterations });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateInSharedHeapClosure {
    pub iterations: i32,
}

impl AllocateInSharedHeapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        let _outer_scope = rt::scoped(HandleScope::new(i_client_isolate));
        rt::scoped!(VectorFixedArrayHandleAllocator, arrays_in_handles = VectorFixedArrayHandleAllocator::new());
        let kept_alive_in_handle: i32 = 1000;
        let kept_alive_in_heap: i32 = 100;
        let arrays_in_heap = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
            kept_alive_in_heap as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..DEFAULT_NUM_ITERATIONS.wrapping_mul((*this).iterations) {
            rt::scoped!(HandleScope, scope = HandleScope::new(i_client_isolate));
            let array = FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                100,
                AllocationType::SharedOld,
                AllocationHint::new(),
            );
            if i < kept_alive_in_handle {
                // Keep some of those arrays alive across GCs through handles.
                VectorFixedArrayHandleAllocator::push_back_move_move(
                    &raw mut arrays_in_handles,
                    HandleScope::close_and_escape::<FixedArray>(&raw mut scope, array),
                );
            }
            if i < kept_alive_in_heap {
                // Keep some of those arrays alive across GCs through client heap
                // references.
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    arrays_in_heap.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    TaggedObject::from_tagged_impl(array.deref().base.base),
                    DEFAULT_MODE,
                );
            }
            FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                100,
                AllocationType::Young,
                AllocationHint::new(),
            );
        }
        let mut begin = VectorFixedArrayHandleAllocator::begin(&raw mut arrays_in_handles);
        let end = VectorFixedArrayHandleAllocator::end(&raw mut arrays_in_handles);
        while !eq_wrap_iter::<Handle<FixedArray>>(begin, end) {
            let array = DirectHandle::<FixedArray>::from_handle(*begin.deref());
            check_eq_2!(
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                    array.arrow().arrow().arrow() as *const FixedArrayBase
                )),
                100,
                c"array->length().value() == 100u"
            );
            __wrap_iter::<*mut Handle<FixedArray>>::inc_2(&raw mut begin);
        }
        for i in 0..kept_alive_in_heap {
            let array = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<
                FixedArray,
                Object,
            >>::get(
                arrays_in_heap.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i as u32,
            ));
            check_eq_2!(
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                    array.arrow() as *const FixedArrayBase
                )),
                100,
                c"array->length().value() == 100u"
            );
        }
    }
}

impl Call for AllocateInSharedHeapClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        AllocateInSharedHeapClosure::call(this, client_isolate, i_client_isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithOneClientTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestSharedCollectionWithOneClientTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).max_old_space_size, 8);
        LocalIsolate::execute_main_thread_while_parked::<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )),
            SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_ONE_CLIENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_shared_collection_with_one_client_test_test_info() {
    *SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_ONE_CLIENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestSharedCollectionWithOneClientTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedCollectionWithOneClient".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                482,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                482,
            ),
            UniquePtrSharedHeapTestSharedCollectionWithOneClientTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestSharedCollectionWithOneClientTest>>(TestFactoryImplVtable::<SharedHeapTestSharedCollectionWithOneClientTest>::new_shared_heap_test_shared_collection_with_one_client_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { allocate_in_shared_heap(100); }
}

impl SharedHeapTestSharedCollectionWithOneClientTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_ONE_CLIENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithOneClientTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestSharedCollectionWithOneClientTest),
    pub delete: unsafe fn(*mut SharedHeapTestSharedCollectionWithOneClientTest),
    pub set_up: unsafe fn(*mut SharedHeapTestSharedCollectionWithOneClientTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestSharedCollectionWithOneClientTest),
    pub test_body: unsafe fn(*mut SharedHeapTestSharedCollectionWithOneClientTest),
    pub setup: unsafe fn(*mut SharedHeapTestSharedCollectionWithOneClientTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_ONE_CLIENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestSharedCollectionWithOneClientTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestSharedCollectionWithOneClientTestVtable {
        destroy: SharedHeapTestSharedCollectionWithOneClientTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestSharedCollectionWithOneClientTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestSharedCollectionWithOneClientTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call_2 for SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFixedArrayAllocationThread {
    pub base: ParkingThread,
}

impl SharedFixedArrayAllocationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedFixedArrayAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_FIXED_ARRAY_ALLOCATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { allocate_in_shared_heap(5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFixedArrayAllocationThreadVtable {
    pub destroy: unsafe fn(*mut SharedFixedArrayAllocationThread),
    pub delete: unsafe fn(*mut SharedFixedArrayAllocationThread),
    pub run: unsafe fn(*mut SharedFixedArrayAllocationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SharedFixedArrayAllocationThread),
    pub dispatch: unsafe fn(*mut SharedFixedArrayAllocationThread),
}

pub static SHARED_FIXED_ARRAY_ALLOCATION_THREAD_VTABLE: rt::Const<(
    rt::VTable<SharedFixedArrayAllocationThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedFixedArrayAllocationThreadVtable {
        destroy: SharedFixedArrayAllocationThread::destroy,
        delete: |p0| unsafe {
            SharedFixedArrayAllocationThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: SharedFixedArrayAllocationThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl json_parser::Construct for SharedFixedArrayAllocationThread {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SharedFixedArrayAllocationThread::construct(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithMultipleClientsTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestSharedCollectionWithMultipleClientsTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).max_old_space_size, 8);
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )),
            SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_MULTIPLE_CLIENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_shared_collection_with_multiple_clients_test_test_info() {
    *SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_MULTIPLE_CLIENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestSharedCollectionWithMultipleClientsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedCollectionWithMultipleClients".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                499,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                499,
            ),
            UniquePtrSharedHeapTestSharedCollectionWithMultipleClientsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestSharedCollectionWithMultipleClientsTest>>(TestFactoryImplVtable::<SharedHeapTestSharedCollectionWithMultipleClientsTest>::new_shared_heap_test_shared_collection_with_multiple_clients_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        rt::scoped!(VectorSharedFixedArrayAllocationThread, threads = VectorSharedFixedArrayAllocationThread::new());
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrSharedFixedArrayAllocationThread,
                thread = make_unique_2::<SharedFixedArrayAllocationThread>()
            );
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedFixedArrayAllocationThread::push_back_move(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_fixed_array_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestSharedCollectionWithMultipleClientsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_MULTIPLE_CLIENTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithMultipleClientsTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestSharedCollectionWithMultipleClientsTest),
    pub delete: unsafe fn(*mut SharedHeapTestSharedCollectionWithMultipleClientsTest),
    pub set_up: unsafe fn(*mut SharedHeapTestSharedCollectionWithMultipleClientsTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestSharedCollectionWithMultipleClientsTest),
    pub test_body: unsafe fn(*mut SharedHeapTestSharedCollectionWithMultipleClientsTest),
    pub setup:
        unsafe fn(*mut SharedHeapTestSharedCollectionWithMultipleClientsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_MULTIPLE_CLIENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestSharedCollectionWithMultipleClientsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestSharedCollectionWithMultipleClientsTestVtable {
        destroy: SharedHeapTestSharedCollectionWithMultipleClientsTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestSharedCollectionWithMultipleClientsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestSharedCollectionWithMultipleClientsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl d8::Call for SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure::call(this, parked)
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
pub struct ConcurrentThreadVtable<State> {
    pub base: ParkingThread,
    pub i_client_isolate: *mut Isolate,
    pub state: *mut State,
    pub sema_ready: *mut Semaphore,
    pub sema_execute_start: *mut Semaphore,
    pub sema_execute_complete: *mut Semaphore,
    pub setup_callback: Option<unsafe fn(*mut ConcurrentThreadVtable<State>)>,
    pub execute_callback: Option<unsafe fn(*mut ConcurrentThreadVtable<State>)>,
    pub complete_callback: Option<unsafe fn(*mut ConcurrentThreadVtable<State>)>,
    pub wait_while_parked: bool,
}

impl ConcurrentThreadVtable<StateWithHandle> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        wait_while_parked: bool,
        sema_ready: *mut Semaphore,
        sema_execute_start: *mut Semaphore,
        sema_execute_complete: *mut Semaphore,
    ) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"ConcurrentThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_THREAD_STATE_WITH_HANDLE_VTABLE.0.0.slots as *const rt::Table;
        (*this).i_client_isolate = std::ptr::null_mut::<Isolate>();
        (*this).state = std::ptr::null_mut::<StateWithHandle>();
        (*this).sema_ready = sema_ready;
        (*this).sema_execute_start = sema_execute_start;
        (*this).sema_execute_complete = sema_execute_complete;
        (*this).setup_callback = None;
        (*this).execute_callback = None;
        (*this).complete_callback = None;
        (*this).wait_while_parked = wait_while_parked;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        (*this).i_client_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let _isolate_scope = rt::scoped(IsolateScope::new(IsolateWrapper::isolate(isolate_wrapper)));
        // Allocate the state on the stack, so that handles, direct handles or raw
        // pointers are stack-allocated.
        rt::scoped!(StateWithHandle, state = StateWithHandle::new());
        (*this).state = &raw mut state;
        if (*this).setup_callback.is_some() {
            rt::known((*this).setup_callback)(this);
        }
        if !(*this).sema_ready.is_null() {
            Semaphore::signal((*this).sema_ready);
        }
        if !(*this).sema_execute_start.is_null() {
            if (*this).wait_while_parked {
                // Park and wait.
                LocalIsolate::execute_main_thread_while_parked::<ConcurrentThreadRunClosure<StateWithHandle>>(
                    Isolate::main_thread_local_isolate((*this).i_client_isolate),
                    ConcurrentThreadRunClosure::<StateWithHandle> { this_: this },
                );
            } else {
                // Do not park, but enter a safepoint every now and then.
                let timeout = TimeDelta::from_milliseconds(100);
                loop {
                    LocalHeap::safepoint(LocalIsolate::heap(Isolate::main_thread_local_isolate(
                        (*this).i_client_isolate,
                    )));
                    if Semaphore::wait_for((*this).sema_execute_start, &raw const timeout) {
                        break;
                    }
                }
            }
        }
        if (*this).execute_callback.is_some() {
            rt::known((*this).execute_callback)(this);
        }
        if !(*this).sema_execute_complete.is_null() {
            Semaphore::signal((*this).sema_execute_complete);
        }
        if (*this).complete_callback.is_some() {
            rt::known((*this).complete_callback)(this);
        }
        (*this).i_client_isolate = std::ptr::null_mut::<Isolate>();
        (*this).state = std::ptr::null_mut::<StateWithHandle>();
    }
}

impl ConcurrentThreadVtable<StateWithRawPointer> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        wait_while_parked: bool,
        sema_ready: *mut Semaphore,
        sema_execute_start: *mut Semaphore,
        sema_execute_complete: *mut Semaphore,
    ) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"ConcurrentThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_THREAD_STATE_WITH_RAW_POINTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).i_client_isolate = std::ptr::null_mut::<Isolate>();
        (*this).state = std::ptr::null_mut::<StateWithRawPointer>();
        (*this).sema_ready = sema_ready;
        (*this).sema_execute_start = sema_execute_start;
        (*this).sema_execute_complete = sema_execute_complete;
        (*this).setup_callback = None;
        (*this).execute_callback = None;
        (*this).complete_callback = None;
        (*this).wait_while_parked = wait_while_parked;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        (*this).i_client_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let _isolate_scope = rt::scoped(IsolateScope::new(IsolateWrapper::isolate(isolate_wrapper)));
        // Allocate the state on the stack, so that handles, direct handles or raw
        // pointers are stack-allocated.
        rt::scoped!(StateWithRawPointer, state = StateWithRawPointer::new());
        (*this).state = &raw mut state;
        if (*this).setup_callback.is_some() {
            rt::known((*this).setup_callback)(this);
        }
        if !(*this).sema_ready.is_null() {
            Semaphore::signal((*this).sema_ready);
        }
        if !(*this).sema_execute_start.is_null() {
            if (*this).wait_while_parked {
                // Park and wait.
                LocalIsolate::execute_main_thread_while_parked::<ConcurrentThreadRunClosure<StateWithRawPointer>>(
                    Isolate::main_thread_local_isolate((*this).i_client_isolate),
                    ConcurrentThreadRunClosure::<StateWithRawPointer> { this_: this },
                );
            } else {
                // Do not park, but enter a safepoint every now and then.
                let timeout = TimeDelta::from_milliseconds(100);
                loop {
                    LocalHeap::safepoint(LocalIsolate::heap(Isolate::main_thread_local_isolate(
                        (*this).i_client_isolate,
                    )));
                    if Semaphore::wait_for((*this).sema_execute_start, &raw const timeout) {
                        break;
                    }
                }
            }
        }
        if (*this).execute_callback.is_some() {
            rt::known((*this).execute_callback)(this);
        }
        if !(*this).sema_execute_complete.is_null() {
            Semaphore::signal((*this).sema_execute_complete);
        }
        if (*this).complete_callback.is_some() {
            rt::known((*this).complete_callback)(this);
        }
        (*this).i_client_isolate = std::ptr::null_mut::<Isolate>();
        (*this).state = std::ptr::null_mut::<StateWithRawPointer>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThreadRunClosure<State> {
    pub this_: *mut ConcurrentThreadVtable<State>,
}

impl<State: Copy> ConcurrentThreadRunClosure<State> {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::wait((*(*this).this_).sema_execute_start); }
}

impl<State: Copy> ConcurrentThreadVtable<State> {
    #[inline]
    pub unsafe fn i_client_isolate(this: *const Self) -> *mut Isolate { (*this).i_client_isolate }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut State { (*this).state }

    #[inline]
    pub unsafe fn with_setup(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).setup_callback = callback;
    }

    #[inline]
    pub unsafe fn with_execute(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).execute_callback = callback;
    }

    #[inline]
    pub unsafe fn with_complete(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).complete_callback = callback;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThreadVtable_2<State> {
    pub destroy: unsafe fn(*mut ConcurrentThreadVtable<State>),
    pub delete: unsafe fn(*mut ConcurrentThreadVtable<State>),
    pub run: unsafe fn(*mut ConcurrentThreadVtable<State>),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentThreadVtable<State>),
    pub dispatch: unsafe fn(*mut ConcurrentThreadVtable<State>),
}

pub static CONCURRENT_THREAD_STATE_WITH_HANDLE_VTABLE: rt::Const<(
    rt::VTable<ConcurrentThreadVtable_2<StateWithHandle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentThreadVtable_2::<StateWithHandle> {
        destroy: ConcurrentThreadVtable::<StateWithHandle>::destroy,
        delete: |p0| unsafe {
            ConcurrentThreadVtable::<StateWithHandle>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ConcurrentThreadVtable::<StateWithHandle>::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

pub static CONCURRENT_THREAD_STATE_WITH_RAW_POINTER_VTABLE: rt::Const<(
    rt::VTable<ConcurrentThreadVtable_2<StateWithRawPointer>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentThreadVtable_2::<StateWithRawPointer> {
        destroy: ConcurrentThreadVtable::<StateWithRawPointer>::destroy,
        delete: |p0| unsafe {
            ConcurrentThreadVtable::<StateWithRawPointer>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ConcurrentThreadVtable::<StateWithRawPointer>::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

pub trait Construct: Sized {
    unsafe fn construct(
        this: *mut Self,
        wait_while_parked: bool,
        sema_ready: *mut Semaphore,
        sema_execute_start: *mut Semaphore,
        sema_execute_complete: *mut Semaphore,
    );
}

impl Construct for ConcurrentThreadVtable<StateWithHandle> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        wait_while_parked: bool,
        sema_ready: *mut Semaphore,
        sema_execute_start: *mut Semaphore,
        sema_execute_complete: *mut Semaphore,
    ) {
        ConcurrentThreadVtable::<StateWithHandle>::construct(
            this,
            wait_while_parked,
            sema_ready,
            sema_execute_start,
            sema_execute_complete,
        )
    }
}

impl Construct for ConcurrentThreadVtable<StateWithRawPointer> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        wait_while_parked: bool,
        sema_ready: *mut Semaphore,
        sema_execute_start: *mut Semaphore,
        sema_execute_complete: *mut Semaphore,
    ) {
        ConcurrentThreadVtable::<StateWithRawPointer>::construct(
            this,
            wait_while_parked,
            sema_ready,
            sema_execute_start,
            sema_execute_complete,
        )
    }
}

impl<State: Copy> Call_2 for ConcurrentThreadRunClosure<State> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ConcurrentThreadRunClosure::<State>::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestBase<State, const WAIT_WHILE_PARKED: bool> {
    pub base: WithInternalIsolateMixinTestJSSharedMemoryWithContext,
    pub state: *mut State,
    pub thread: unique_ptr<ConcurrentThreadVtable<State>, default_delete<ConcurrentThreadVtable<State>>>,
    pub sema_ready: Semaphore,
    pub sema_execute_start: Semaphore,
    pub sema_execute_complete: Semaphore,
    pub setup_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub execute_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub complete_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub teardown_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
}

impl SharedHeapTestBase<StateWithHandle, false> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_NO_WAIT_WHILE_PARKED_VTABLE.0.0.slots
                as *const rt::Table;
        Semaphore::destroy(&raw mut (*this).sema_execute_complete);
        Semaphore::destroy(&raw mut (*this).sema_execute_start);
        Semaphore::destroy(&raw mut (*this).sema_ready);
        UniquePtrStateWithHandle::destroy::<(), (), ()>(&raw mut (*this).thread);
        WithInternalIsolateMixinTestJSSharedMemoryWithContext::destroy(
            this as *mut WithInternalIsolateMixinTestJSSharedMemoryWithContext,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestJSSharedMemoryWithContext::construct(
            this as *mut WithInternalIsolateMixinTestJSSharedMemoryWithContext,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_NO_WAIT_WHILE_PARKED_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).state = std::ptr::null_mut::<StateWithHandle>();
        (*this).thread = make_unique_bool::<StateWithHandle>(
            false,
            &raw mut (*this).sema_ready,
            &raw mut (*this).sema_execute_start,
            &raw mut (*this).sema_execute_complete,
        );
        Semaphore::construct(&raw mut (*this).sema_ready, 0);
        Semaphore::construct(&raw mut (*this).sema_execute_start, 0);
        Semaphore::construct(&raw mut (*this).sema_execute_complete, 0);
        (*this).setup_callback = None;
        (*this).execute_callback = None;
        (*this).complete_callback = None;
        (*this).teardown_callback = None;
    }
}

impl SharedHeapTestBase<StateWithHandle, true> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_WAIT_WHILE_PARKED_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::destroy(&raw mut (*this).sema_execute_complete);
        Semaphore::destroy(&raw mut (*this).sema_execute_start);
        Semaphore::destroy(&raw mut (*this).sema_ready);
        UniquePtrStateWithHandle::destroy::<(), (), ()>(&raw mut (*this).thread);
        WithInternalIsolateMixinTestJSSharedMemoryWithContext::destroy(
            this as *mut WithInternalIsolateMixinTestJSSharedMemoryWithContext,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestJSSharedMemoryWithContext::construct(
            this as *mut WithInternalIsolateMixinTestJSSharedMemoryWithContext,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_WAIT_WHILE_PARKED_VTABLE.0.0.slots as *const rt::Table;
        (*this).state = std::ptr::null_mut::<StateWithHandle>();
        (*this).thread = make_unique_bool::<StateWithHandle>(
            true,
            &raw mut (*this).sema_ready,
            &raw mut (*this).sema_execute_start,
            &raw mut (*this).sema_execute_complete,
        );
        Semaphore::construct(&raw mut (*this).sema_ready, 0);
        Semaphore::construct(&raw mut (*this).sema_execute_start, 0);
        Semaphore::construct(&raw mut (*this).sema_execute_complete, 0);
        (*this).setup_callback = None;
        (*this).execute_callback = None;
        (*this).complete_callback = None;
        (*this).teardown_callback = None;
    }
}

impl SharedHeapTestBase<StateWithRawPointer, false> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_NO_WAIT_WHILE_PARKED_VTABLE.0.0.slots
                as *const rt::Table;
        Semaphore::destroy(&raw mut (*this).sema_execute_complete);
        Semaphore::destroy(&raw mut (*this).sema_execute_start);
        Semaphore::destroy(&raw mut (*this).sema_ready);
        UniquePtrStateWithRawPointer::destroy::<(), (), ()>(&raw mut (*this).thread);
        WithInternalIsolateMixinTestJSSharedMemoryWithContext::destroy(
            this as *mut WithInternalIsolateMixinTestJSSharedMemoryWithContext,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestJSSharedMemoryWithContext::construct(
            this as *mut WithInternalIsolateMixinTestJSSharedMemoryWithContext,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_NO_WAIT_WHILE_PARKED_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).state = std::ptr::null_mut::<StateWithRawPointer>();
        (*this).thread = make_unique_bool::<StateWithRawPointer>(
            false,
            &raw mut (*this).sema_ready,
            &raw mut (*this).sema_execute_start,
            &raw mut (*this).sema_execute_complete,
        );
        Semaphore::construct(&raw mut (*this).sema_ready, 0);
        Semaphore::construct(&raw mut (*this).sema_execute_start, 0);
        Semaphore::construct(&raw mut (*this).sema_execute_complete, 0);
        (*this).setup_callback = None;
        (*this).execute_callback = None;
        (*this).complete_callback = None;
        (*this).teardown_callback = None;
    }
}

impl SharedHeapTestBase<StateWithRawPointer, true> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_WAIT_WHILE_PARKED_VTABLE.0.0.slots
                as *const rt::Table;
        Semaphore::destroy(&raw mut (*this).sema_execute_complete);
        Semaphore::destroy(&raw mut (*this).sema_execute_start);
        Semaphore::destroy(&raw mut (*this).sema_ready);
        UniquePtrStateWithRawPointer::destroy::<(), (), ()>(&raw mut (*this).thread);
        WithInternalIsolateMixinTestJSSharedMemoryWithContext::destroy(
            this as *mut WithInternalIsolateMixinTestJSSharedMemoryWithContext,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestJSSharedMemoryWithContext::construct(
            this as *mut WithInternalIsolateMixinTestJSSharedMemoryWithContext,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_WAIT_WHILE_PARKED_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).state = std::ptr::null_mut::<StateWithRawPointer>();
        (*this).thread = make_unique_bool::<StateWithRawPointer>(
            true,
            &raw mut (*this).sema_ready,
            &raw mut (*this).sema_execute_start,
            &raw mut (*this).sema_execute_complete,
        );
        Semaphore::construct(&raw mut (*this).sema_ready, 0);
        Semaphore::construct(&raw mut (*this).sema_execute_start, 0);
        Semaphore::construct(&raw mut (*this).sema_execute_complete, 0);
        (*this).setup_callback = None;
        (*this).execute_callback = None;
        (*this).complete_callback = None;
        (*this).teardown_callback = None;
    }
}

impl<State: Copy, const WAIT_WHILE_PARKED: bool> SharedHeapTestBase<State, WAIT_WHILE_PARKED> {
    #[inline]
    pub unsafe fn interact(this: *mut Self)
    where
        State: rt::Destroy + New,
    {
        // Allocate the state on the stack, so that handles, direct handles or raw
        // pointers are stack-allocated.
        rt::scoped!(State, state = <State as New>::new());
        (*this).state = &raw mut state;
        if (*this).setup_callback.is_some() {
            rt::known((*this).setup_callback)(this);
        }
        check!(Thread::start(Self::thread(this) as *mut Thread), c"thread()->Start()");
        Semaphore::wait(&raw mut (*this).sema_ready);
        if (*this).execute_callback.is_some() {
            rt::known((*this).execute_callback)(this);
        }
        Semaphore::signal(&raw mut (*this).sema_execute_start);
        Semaphore::wait(&raw mut (*this).sema_execute_complete);
        if (*this).complete_callback.is_some() {
            rt::known((*this).complete_callback)(this);
        }
        ParkingThread::parked_join_local_isolate(
            Self::thread(this) as *mut ParkingThread,
            Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestJSSharedMemoryWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )),
        );
        if (*this).teardown_callback.is_some() {
            rt::known((*this).teardown_callback)(this);
        }
        (*this).state = std::ptr::null_mut::<State>();
    }

    #[inline]
    pub unsafe fn thread(this: *const Self) -> *mut ConcurrentThreadVtable<State> { (*this).thread.get() }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut State { (*this).state }

    #[inline]
    pub unsafe fn with_setup(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).setup_callback = callback;
    }

    #[inline]
    pub unsafe fn with_execute(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).execute_callback = callback;
    }

    #[inline]
    pub unsafe fn with_complete(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).complete_callback = callback;
    }

    #[inline]
    pub unsafe fn with_teardown(this: *mut Self, callback: Option<unsafe fn(*mut Self)>) {
        (*this).teardown_callback = callback;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestBase_2<State, const WAIT_WHILE_PARKED: bool> {
    pub destroy: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub delete: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub set_up: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub tear_down: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub test_body: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub setup: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_NO_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestBase_2<StateWithHandle, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestBase_2::<StateWithHandle, false> {
        destroy: SharedHeapTestBase::<StateWithHandle, false>::destroy,
        delete: |p0| unsafe {
            SharedHeapTestBase::<StateWithHandle, false>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestBase_2<StateWithHandle, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestBase_2::<StateWithHandle, true> {
        destroy: SharedHeapTestBase::<StateWithHandle, true>::destroy,
        delete: |p0| unsafe {
            SharedHeapTestBase::<StateWithHandle, true>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_NO_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestBase_2<StateWithRawPointer, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestBase_2::<StateWithRawPointer, false> {
        destroy: SharedHeapTestBase::<StateWithRawPointer, false>::destroy,
        delete: |p0| unsafe {
            SharedHeapTestBase::<StateWithRawPointer, false>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestBase_2<StateWithRawPointer, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestBase_2::<StateWithRawPointer, true> {
        destroy: SharedHeapTestBase::<StateWithRawPointer, true>::destroy,
        delete: |p0| unsafe {
            SharedHeapTestBase::<StateWithRawPointer, true>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Testing the shared heap using ordinary (indirect) handles.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateWithHandle {
    pub scope: optional_2<HandleScope, OptionalMoveBaseHandleScope>,
    pub handle: Handle<FixedArray>,
    pub weak: Global<v8_data::FixedArray>,
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl StateWithHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            scope: optional_2::<HandleScope, OptionalMoveBaseHandleScope>::new(),
            handle: Handle::<FixedArray>::new(),
            weak: Global::<v8_data::FixedArray>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Global::<v8_data::FixedArray>::destroy(&raw mut (*this).weak);
        optional_2::<HandleScope, OptionalMoveBaseHandleScope>::destroy(&raw mut (*this).scope);
    }
}

impl New for StateWithHandle {
    #[inline(always)]
    unsafe fn new() -> Self { StateWithHandle::new() }
}

impl rt::Destroy for StateWithHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateWithHandle) { StateWithHandle::destroy(this) }
}

pub unsafe fn allocate_with_handle<const N: u32, const ALLOCATION: u8>(
    mut isolate: *mut Isolate,
    state: *mut StateWithHandle,
) {
    // Install a handle scope.
    optional_2::<HandleScope, OptionalMoveBaseHandleScope>::emplace::<Isolate>(
        &raw mut (*state).scope,
        &raw mut isolate,
    );
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        N,
        AllocationType::allocation_type(ALLOCATION),
        AllocationHint::new(),
    );
    let l = Utils::fixed_array_to_local((*state).handle);
    PersistentBase::<v8_data::FixedArray>::reset_with_isolate(
        &raw mut (*state).weak.base,
        isolate as *mut v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase::<v8_data::FixedArray>::set_weak(&raw mut (*state).weak.base);
}

pub unsafe fn invoke_gc(space: AllocationSpace, isolate: *mut Isolate) {
    if matches!(space, AllocationSpace::NEW_SPACE) {
        invoke_minor_gc(isolate);
    } else {
        invoke_major_gc(isolate);
    }
}

pub unsafe fn to_each_their_own_with_handle<const N: bool, const ALLOCATION: u8, const SPACE: u32>(
    test: *mut SharedHeapTestBase<StateWithHandle, N>,
) where
    ToEachTheirOwnWithHandleClosure<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>: ToFn<N>,
    ToEachTheirOwnWithHandleClosure_2<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>: ToFn_2,
    ToEachTheirOwnWithHandleClosure_3<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>: ToFn_3<N>,
    ToEachTheirOwnWithHandleClosure_4<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>: ToFn_4,
    ToEachTheirOwnWithHandleClosure_5<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>: ToFn_5<N>,
    ToEachTheirOwnWithHandleClosure_6<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>: ToFn_6,
    ToEachTheirOwnWithHandleClosure_7<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>: ToFn_7<N>,
{
    let thread = SharedHeapTestBase::<StateWithHandle, N>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, N>::with_setup(
        test,
        <ToEachTheirOwnWithHandleClosure<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> as ToFn<N>>::to_fn(
            &ToEachTheirOwnWithHandleClosure::<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        ),
    );
    ConcurrentThreadVtable::<StateWithHandle>::with_setup(
        thread,
        <ToEachTheirOwnWithHandleClosure_2<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> as ToFn_2>::to_fn(
            &ToEachTheirOwnWithHandleClosure_2::<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        ),
    );
    SharedHeapTestBase::<StateWithHandle, N>::with_execute(test, <ToEachTheirOwnWithHandleClosure_3<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> as ToFn_3<N>>::to_fn(&ToEachTheirOwnWithHandleClosure_3::<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> { _empty: 0, _of: std::marker::PhantomData }));
    ConcurrentThreadVtable::<StateWithHandle>::with_execute(
        thread,
        <ToEachTheirOwnWithHandleClosure_4<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> as ToFn_4>::to_fn(
            &ToEachTheirOwnWithHandleClosure_4::<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        ),
    );
    SharedHeapTestBase::<StateWithHandle, N>::with_complete(test, <ToEachTheirOwnWithHandleClosure_5<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> as ToFn_5<N>>::to_fn(&ToEachTheirOwnWithHandleClosure_5::<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> { _empty: 0, _of: std::marker::PhantomData }));
    ConcurrentThreadVtable::<StateWithHandle>::with_complete(
        thread,
        <ToEachTheirOwnWithHandleClosure_6<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> as ToFn_6>::to_fn(
            &ToEachTheirOwnWithHandleClosure_6::<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        ),
    );
    SharedHeapTestBase::<StateWithHandle, N>::with_teardown(test, <ToEachTheirOwnWithHandleClosure_7<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> as ToFn_7<N>>::to_fn(&ToEachTheirOwnWithHandleClosure_7::<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE> { _empty: 0, _of: std::marker::PhantomData }));
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, N>::interact(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandleClosure<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandleClosure<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithHandle, N>) {
        allocate_with_handle::<10, ALLOCATION>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            ),
            SharedHeapTestBase::<StateWithHandle, N>::state(test),
        );
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandleClosure_2<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandleClosure_2<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        allocate_with_handle::<20, ALLOCATION>(
            ConcurrentThreadVtable::<StateWithHandle>::i_client_isolate(thread),
            ConcurrentThreadVtable::<StateWithHandle>::state(thread),
        );
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandleClosure_3<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandleClosure_3<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithHandle, N>) {
        invoke_gc(
            AllocationSpace::allocation_space(SPACE),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            ),
        );
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandleClosure_4<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandleClosure_4<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        invoke_gc(
            AllocationSpace::allocation_space(SPACE),
            ConcurrentThreadVtable::<StateWithHandle>::i_client_isolate(thread),
        );
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandleClosure_5<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandleClosure_5<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithHandle, N>) {
        // The handle should keep the fixed array from being reclaimed.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*SharedHeapTestBase::<StateWithHandle, N>::state(test)).weak.base.base.is_empty()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        770,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test->state()->weak.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandleClosure_6<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandleClosure_6<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        // The handle should keep the fixed array from being reclaimed.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*ConcurrentThreadVtable::<StateWithHandle>::state(thread)).weak.base.base.is_empty()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        775,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->state()->weak.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        __optional_destruct_base::<HandleScope>::reset(
            &raw mut (*ConcurrentThreadVtable::<StateWithHandle>::state(thread)).scope.base.base.base.base.base.base,
        ); // Deallocate the handle scope.
        invoke_gc(
            AllocationSpace::allocation_space(SPACE),
            ConcurrentThreadVtable::<StateWithHandle>::i_client_isolate(thread),
        );
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithHandle>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithHandleClosure_7<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithHandleClosure_7<SharedHeapTestBase<StateWithHandle, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithHandle, N>) {
        __optional_destruct_base::<HandleScope>::reset(
            &raw mut (*SharedHeapTestBase::<StateWithHandle, N>::state(test)).scope.base.base.base.base.base.base,
        ); // Deallocate the handle scope.
        invoke_gc(
            AllocationSpace::allocation_space(SPACE),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            ),
        );
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithHandle, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        Some(Self::__invoke)
    }
}

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE =
    ToEachTheirOwnWithHandleClosure<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub trait ToFn<const N: bool>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, N>)>;
}

impl ToFn<false> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE::to_fn(this)
    }
}

impl ToFn<false> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE::to_fn(this)
    }
}

impl ToFn<false> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE::to_fn(this)
    }
}

impl ToFn<false> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE::to_fn(this)
    }
}

impl ToFn<false> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE::to_fn(this)
    }
}

impl ToFn<false> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE::to_fn(this)
    }
}

impl ToFn<true> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE::to_fn(this)
    }
}

impl ToFn<true> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE::to_fn(this)
    }
}

impl ToFn<true> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE::to_fn(this)
    }
}

impl ToFn<true> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE::to_fn(this)
    }
}

impl ToFn<true> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE::to_fn(this)
    }
}

impl ToFn<true> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE::to_fn(this)
    }
}

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_2 =
    ToEachTheirOwnWithHandleClosure_2<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub trait ToFn_2: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)>;
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_2 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_2::to_fn(this)
    }
}

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_3 =
    ToEachTheirOwnWithHandleClosure_3<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub trait ToFn_3<const N: bool>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, N>)>;
}

impl ToFn_3<false> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_3<false> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_3<false> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_3::to_fn(this)
    }
}

impl ToFn_3<false> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_3::to_fn(this)
    }
}

impl ToFn_3<false> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_3<false> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_3::to_fn(this)
    }
}

impl ToFn_3<true> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_3::to_fn(this)
    }
}

impl ToFn_3<true> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_3::to_fn(this)
    }
}

impl ToFn_3<true> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_3<true> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_3<true> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_3<true> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_3::to_fn(this)
    }
}

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_4 =
    ToEachTheirOwnWithHandleClosure_4<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub trait ToFn_4: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)>;
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_4::to_fn(this)
    }
}

impl ToFn_4 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_4::to_fn(this)
    }
}

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_5 =
    ToEachTheirOwnWithHandleClosure_5<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub trait ToFn_5<const N: bool>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, N>)>;
}

impl ToFn_5<false> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_5<false> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_5<false> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_5<false> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_5<false> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_5<false> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_5<true> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_5<true> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_5<true> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_5<true> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_5<true> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_5<true> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_5::to_fn(this)
    }
}

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_6 =
    ToEachTheirOwnWithHandleClosure_6<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub trait ToFn_6: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)>;
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_6 for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithHandle>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_6::to_fn(this)
    }
}

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_7 =
    ToEachTheirOwnWithHandleClosure_7<
        SharedHeapTestBase<StateWithHandle, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub trait ToFn_7<const N: bool>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, N>)>;
}

impl ToFn_7<false> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_7<false> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_7<false> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_7<false> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_7<false> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleUnparkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_7<false> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, false>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleUnparkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_7<true> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_7<true> for ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureSharedOldSharedHeapTestStateWithHandleParkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_7<true> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_7<true> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_7<true> for ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureYoungSharedHeapTestStateWithHandleParkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_7<true> for ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithHandle, true>)> {
        ToEachTheirOwnWithHandleClosureOldSharedHeapTestStateWithHandleParkedOLDSPACE_7::to_fn(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnOldOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_parked(),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_old_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnOldYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_parked(),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_old_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::SharedOld as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnSharedOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_parked(),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::SharedOld as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnSharedYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_parked(),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::Young as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnYoungOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_parked(),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_young_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestBase<StateWithHandle, true>,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::Young as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithHandle, true>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnYoungYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_parked(),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                792,
            ),
            UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_young_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::construct(this as *mut SharedHeapTestBase<StateWithHandle, true>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::construct(this as *mut SharedHeapTestBase<StateWithHandle, true>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::construct(this as *mut SharedHeapTestBase<StateWithHandle, true>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::construct(this as *mut SharedHeapTestBase<StateWithHandle, true>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::construct(this as *mut SharedHeapTestBase<StateWithHandle, true>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::construct(this as *mut SharedHeapTestBase<StateWithHandle, true>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, true>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, true>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTestVtable {
        destroy: SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTestVtable {
        destroy: SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTestVtable {
        destroy: SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTestVtable {
        destroy: SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTestVtable {
        destroy: SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTestVtable {
        destroy: SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<false, { AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnOldOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_unparked(),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<false, { AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnOldYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_unparked(),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<
            false,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
        >(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnSharedOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_unparked(),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<
            false,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
        >(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnSharedYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_unparked(),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<false, { AllocationType::Young as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnYoungOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_unparked(),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestBase<StateWithHandle, false>,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<false, { AllocationType::Young as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithHandleUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnYoungYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_handle_unparked(),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolverSharedHeapTestStateWithHandleUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                794,
            ),
            UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::construct(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::construct(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::construct(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::construct(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::construct(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::construct(
            this as *mut SharedHeapTestBase<StateWithHandle, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithHandle, false>::destroy(this as *mut SharedHeapTestBase<StateWithHandle, false>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTestVtable {
        destroy: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTestVtable {
        destroy: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTestVtable {
        destroy: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTestVtable {
        destroy: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTestVtable {
        destroy: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTestVtable {
        destroy: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Testing the shared heap using raw pointers.
// This works only with conservative stack scanning.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateWithRawPointer {
    pub ptr: usize,
    pub weak: Global<v8_data::FixedArray>,
}

impl StateWithRawPointer {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: 0, weak: Global::<v8_data::FixedArray>::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Global::<v8_data::FixedArray>::destroy(&raw mut (*this).weak); }
}

impl New for StateWithRawPointer {
    #[inline(always)]
    unsafe fn new() -> Self { StateWithRawPointer::new() }
}

impl rt::Destroy for StateWithRawPointer {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateWithRawPointer) { StateWithRawPointer::destroy(this) }
}

pub unsafe fn allocate_with_raw_pointer<const N: u32, const ALLOCATION: u8>(
    isolate: *mut Isolate,
    state: *mut StateWithRawPointer,
) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        N,
        AllocationType::allocation_type(ALLOCATION),
        AllocationHint::new(),
    ));
    (*state).ptr = h.deref().base.base.ptr();
    let l = Utils::fixed_array_to_local_direct_handle(h);
    PersistentBase::<v8_data::FixedArray>::reset_with_isolate(
        &raw mut (*state).weak.base,
        isolate as *mut v8_isolate::Isolate,
        &raw const l,
    );
    PersistentBase::<v8_data::FixedArray>::set_weak(&raw mut (*state).weak.base);
}

pub unsafe fn to_each_their_own_with_raw_pointer<const N: bool, const ALLOCATION: u8, const SPACE: u32>(
    test: *mut SharedHeapTestBase<StateWithRawPointer, N>,
) where
    ToEachTheirOwnWithRawPointerClosure<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>: ToFn_8<N>,
    ToEachTheirOwnWithRawPointerClosure_2<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>: ToFn_9,
    ToEachTheirOwnWithRawPointerClosure_3<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>: ToFn_10<N>,
    ToEachTheirOwnWithRawPointerClosure_4<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>: ToFn_11,
    ToEachTheirOwnWithRawPointerClosure_5<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>: ToFn_12<N>,
    ToEachTheirOwnWithRawPointerClosure_6<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>: ToFn_13,
    ToEachTheirOwnWithRawPointerClosure_7<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>: ToFn_14<N>,
{
    if !(*V8_FLAGS.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, N>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, N>::with_setup(test, <ToEachTheirOwnWithRawPointerClosure<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> as ToFn_8<N>>::to_fn(&ToEachTheirOwnWithRawPointerClosure::<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> { _empty: 0, _of: std::marker::PhantomData }));
    ConcurrentThreadVtable::<StateWithRawPointer>::with_setup(thread, <ToEachTheirOwnWithRawPointerClosure_2<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> as ToFn_9>::to_fn(&ToEachTheirOwnWithRawPointerClosure_2::<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> { _empty: 0, _of: std::marker::PhantomData }));
    SharedHeapTestBase::<StateWithRawPointer, N>::with_execute(test, <ToEachTheirOwnWithRawPointerClosure_3<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> as ToFn_10<N>>::to_fn(&ToEachTheirOwnWithRawPointerClosure_3::<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> { _empty: 0, _of: std::marker::PhantomData }));
    ConcurrentThreadVtable::<StateWithRawPointer>::with_execute(thread, <ToEachTheirOwnWithRawPointerClosure_4<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> as ToFn_11>::to_fn(&ToEachTheirOwnWithRawPointerClosure_4::<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> { _empty: 0, _of: std::marker::PhantomData }));
    SharedHeapTestBase::<StateWithRawPointer, N>::with_complete(test, <ToEachTheirOwnWithRawPointerClosure_5<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> as ToFn_12<N>>::to_fn(&ToEachTheirOwnWithRawPointerClosure_5::<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> { _empty: 0, _of: std::marker::PhantomData }));
    ConcurrentThreadVtable::<StateWithRawPointer>::with_complete(thread, <ToEachTheirOwnWithRawPointerClosure_6<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> as ToFn_13>::to_fn(&ToEachTheirOwnWithRawPointerClosure_6::<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> { _empty: 0, _of: std::marker::PhantomData }));
    SharedHeapTestBase::<StateWithRawPointer, N>::with_teardown(test, <ToEachTheirOwnWithRawPointerClosure_7<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> as ToFn_14<N>>::to_fn(&ToEachTheirOwnWithRawPointerClosure_7::<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE> { _empty: 0, _of: std::marker::PhantomData }));
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, N>::interact(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointerClosure<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointerClosure<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithRawPointer, N>) {
        allocate_with_raw_pointer::<10, ALLOCATION>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            ),
            SharedHeapTestBase::<StateWithRawPointer, N>::state(test),
        );
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointerClosure_2<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointerClosure_2<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        allocate_with_raw_pointer::<20, ALLOCATION>(
            ConcurrentThreadVtable::<StateWithRawPointer>::i_client_isolate(thread),
            ConcurrentThreadVtable::<StateWithRawPointer>::state(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_2 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointerClosure_3<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointerClosure_3<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithRawPointer, N>) {
        invoke_gc(
            AllocationSpace::allocation_space(SPACE),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            ),
        );
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_3 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointerClosure_4<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointerClosure_4<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        invoke_gc(
            AllocationSpace::allocation_space(SPACE),
            ConcurrentThreadVtable::<StateWithRawPointer>::i_client_isolate(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_4 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointerClosure_5<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointerClosure_5<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithRawPointer, N>) {
        // With conservative stack scanning, the raw pointer should keep the fixed
        // array from being reclaimed.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*SharedHeapTestBase::<StateWithRawPointer, N>::state(test)).weak.base.base.is_empty()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        850,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"test->state()->weak.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_5 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointerClosure_6<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointerClosure_6<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        // With conservative stack scanning, the raw pointer should keep the fixed
        // array from being reclaimed.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*ConcurrentThreadVtable::<StateWithRawPointer>::state(thread)).weak.base.base.is_empty()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        856,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->state()->weak.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        invoke_gc(
            AllocationSpace::allocation_space(SPACE),
            ConcurrentThreadVtable::<StateWithRawPointer>::i_client_isolate(thread),
        );
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_6 {
    #[inline]
    pub unsafe fn __invoke(thread: *mut ConcurrentThreadVtable<StateWithRawPointer>) {
        Self::call(std::ptr::null::<Self>(), thread);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        Some(Self::__invoke)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToEachTheirOwnWithRawPointerClosure_7<TestType, const ALLOCATION: u8, const SPACE: u32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestType>,
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, false>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        Some(Self::__invoke)
    }
}

impl<const N: bool, const ALLOCATION: u8, const SPACE: u32>
    ToEachTheirOwnWithRawPointerClosure_7<SharedHeapTestBase<StateWithRawPointer, N>, ALLOCATION, SPACE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, test: *mut SharedHeapTestBase<StateWithRawPointer, N>) {
        invoke_gc(
            AllocationSpace::allocation_space(SPACE),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                test as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            ),
        );
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

impl ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_7 {
    #[inline]
    pub unsafe fn __invoke(test: *mut SharedHeapTestBase<StateWithRawPointer, true>) {
        Self::call(std::ptr::null::<Self>(), test);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        Some(Self::__invoke)
    }
}

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE =
    ToEachTheirOwnWithRawPointerClosure<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub trait ToFn_8<const N: bool>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, N>)>;
}

impl ToFn_8<false> for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE::to_fn(this)
    }
}

impl ToFn_8<false> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE::to_fn(this)
    }
}

impl ToFn_8<false> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE::to_fn(this)
    }
}

impl ToFn_8<false> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE::to_fn(this)
    }
}

impl ToFn_8<false> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE::to_fn(this)
    }
}

impl ToFn_8<false> for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE::to_fn(this)
    }
}

impl ToFn_8<true> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE::to_fn(this)
    }
}

impl ToFn_8<true> for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE::to_fn(this)
    }
}

impl ToFn_8<true> for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE::to_fn(this)
    }
}

impl ToFn_8<true> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE::to_fn(this)
    }
}

impl ToFn_8<true> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE::to_fn(this)
    }
}

impl ToFn_8<true> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE::to_fn(this)
    }
}

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_2 =
    ToEachTheirOwnWithRawPointerClosure_2<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub trait ToFn_9: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)>;
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_2::to_fn(this)
    }
}

impl ToFn_9 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_2 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_2::to_fn(this)
    }
}

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3 =
    ToEachTheirOwnWithRawPointerClosure_3<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub trait ToFn_10<const N: bool>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, N>)>;
}

impl ToFn_10<false> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3::to_fn(this)
    }
}

impl ToFn_10<false> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_10<false> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3::to_fn(this)
    }
}

impl ToFn_10<false> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_10<false>
    for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3
{
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_3::to_fn(this)
    }
}

impl ToFn_10<false>
    for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3
{
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_10<true> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_3::to_fn(this)
    }
}

impl ToFn_10<true> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_10<true> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_10<true> for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_3::to_fn(this)
    }
}

impl ToFn_10<true> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_3::to_fn(this)
    }
}

impl ToFn_10<true> for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_3 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_3::to_fn(this)
    }
}

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4 =
    ToEachTheirOwnWithRawPointerClosure_4<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub trait ToFn_11: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)>;
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_4::to_fn(this)
    }
}

impl ToFn_11 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_4 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_4::to_fn(this)
    }
}

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5 =
    ToEachTheirOwnWithRawPointerClosure_5<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub trait ToFn_12<const N: bool>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, N>)>;
}

impl ToFn_12<false> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_12<false> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_12<false> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_12<false>
    for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5
{
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_12<false> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_12<false>
    for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5
{
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_12<true> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_12<true> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_12<true> for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_12<true> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_5::to_fn(this)
    }
}

impl ToFn_12<true> for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_5::to_fn(this)
    }
}

impl ToFn_12<true> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_5 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_5::to_fn(this)
    }
}

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6 =
    ToEachTheirOwnWithRawPointerClosure_6<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub trait ToFn_13: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)>;
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_6::to_fn(this)
    }
}

impl ToFn_13 for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_6 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut ConcurrentThreadVtable<StateWithRawPointer>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_6::to_fn(this)
    }
}

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Old as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, false>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::SharedOld as u8 },
        { AllocationSpace::OLD_SPACE as u32 },
    >;

pub type ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_7 =
    ToEachTheirOwnWithRawPointerClosure_7<
        SharedHeapTestBase<StateWithRawPointer, true>,
        { AllocationType::Young as u8 },
        { AllocationSpace::NEW_SPACE as u32 },
    >;

pub trait ToFn_14<const N: bool>: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, N>)>;
}

impl ToFn_14<false>
    for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7
{
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_14<false> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_14<false> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_14<false> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_14<false> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_14<false>
    for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7
{
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, false>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerUnparkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_14<true> for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_14<true> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedNEWSPACE_7::to_fn(this)
    }
}

impl ToFn_14<true> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_14<true> for ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_14<true> for ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureSharedOldSharedHeapTestStateWithRawPointerParkedOLDSPACE_7::to_fn(this)
    }
}

impl ToFn_14<true> for ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_7 {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut SharedHeapTestBase<StateWithRawPointer, true>)> {
        ToEachTheirOwnWithRawPointerClosureYoungSharedHeapTestStateWithRawPointerParkedNEWSPACE_7::to_fn(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<true, { AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnOldOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_parked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<true, { AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnOldYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_parked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            true,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
        >(this as *mut SharedHeapTestBase<StateWithRawPointer, true>);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnSharedOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_parked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            true,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
        >(this as *mut SharedHeapTestBase<StateWithRawPointer, true>);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnSharedYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_parked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            true,
            { AllocationType::Young as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
        >(this as *mut SharedHeapTestBase<StateWithRawPointer, true>);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnYoungOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_parked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, true>,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            true,
            { AllocationType::Young as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
        >(this as *mut SharedHeapTestBase<StateWithRawPointer, true>);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerParked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnYoungYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_parked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerParked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                870,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, true>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, true>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTestVtable {
        destroy: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTestVtable {
        destroy: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTestVtable {
        destroy: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTestVtable {
        destroy: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTestVtable {
        destroy: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTestVtable {
        destroy: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<false, { AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnOldOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_unparked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<false, { AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnOldYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_unparked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            false,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
        >(this as *mut SharedHeapTestBase<StateWithRawPointer, false>);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnSharedOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_unparked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            false,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
        >(this as *mut SharedHeapTestBase<StateWithRawPointer, false>);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnSharedYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_unparked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            false,
            { AllocationType::Young as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
        >(this as *mut SharedHeapTestBase<StateWithRawPointer, false>);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnYoungOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_unparked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_old_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestBase<StateWithRawPointer, false>,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            false,
            { AllocationType::Young as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
        >(this as *mut SharedHeapTestBase<StateWithRawPointer, false>);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ToEachTheirOwnYoungYoung".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_test_state_with_raw_pointer_unparked(),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolverSharedHeapTestStateWithRawPointerUnparked::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                872,
            ),
            UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest>>(TestFactoryImplVtable::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_young_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::construct(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestBase::<StateWithRawPointer, false>::destroy(
            this as *mut SharedHeapTestBase<StateWithRawPointer, false>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTestVtable {
        destroy: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTestVtable {
        destroy: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTestVtable {
        destroy: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTestVtable {
        destroy: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTestVtable {
        destroy: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest),
    pub delete: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest),
    pub set_up: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest),
    pub test_body: unsafe fn(*mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTestVtable {
        destroy: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateExternalMemoryWorkerThread {
    pub base: ParkingThread,
    pub sema_done: *mut ParkingSemaphore,
}

impl UpdateExternalMemoryWorkerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, sema_done: *mut ParkingSemaphore) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"UpdateExternalMemoryWorkerThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const UPDATE_EXTERNAL_MEMORY_WORKER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).sema_done = sema_done;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let client = IsolateWrapper::isolate(isolate_wrapper);
        let i_client = client as *mut Isolate;
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(client));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            let shared_heap = Isolate::heap(Isolate::shared_space_isolate(i_client));
            Heap::update_external_memory(shared_heap, ALLOCATED_SIZE);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_usize_usize(
                    &raw mut gtest_ar,
                    c"shared_heap->external_memory()".as_ptr(),
                    c"static_cast<uint64_t>(kAllocatedSize)".as_ptr(),
                    &Heap::external_memory(shared_heap),
                    &(ALLOCATED_SIZE as usize),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            896,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            Heap::update_external_memory(shared_heap, -(GB as isize));
        }
        Semaphore::signal((*this).sema_done as *mut Semaphore);
    }
}

pub const ALLOCATED_SIZE: isize = GB as isize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateExternalMemoryWorkerThreadVtable {
    pub destroy: unsafe fn(*mut UpdateExternalMemoryWorkerThread),
    pub delete: unsafe fn(*mut UpdateExternalMemoryWorkerThread),
    pub run: unsafe fn(*mut UpdateExternalMemoryWorkerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut UpdateExternalMemoryWorkerThread),
    pub dispatch: unsafe fn(*mut UpdateExternalMemoryWorkerThread),
}

pub static UPDATE_EXTERNAL_MEMORY_WORKER_THREAD_VTABLE: rt::Const<(
    rt::VTable<UpdateExternalMemoryWorkerThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UpdateExternalMemoryWorkerThreadVtable {
        destroy: UpdateExternalMemoryWorkerThread::destroy,
        delete: |p0| unsafe {
            UpdateExternalMemoryWorkerThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: UpdateExternalMemoryWorkerThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestUpdateExternalMemoryWorkerIsolateTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestUpdateExternalMemoryWorkerIsolateTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(sema_done = ParkingSemaphore::construct(0));
        rt::scoped!(
            UniquePtrUpdateExternalMemoryWorkerThread,
            thread = make_unique_0_update_external_memory_worker_thread(sema_done)
        );
        check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
        let local_isolate = Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        ));
        ParkingSemaphore::parked_wait_local_isolate(sema_done, local_isolate);
        ParkingThread::parked_join_local_isolate(thread.arrow() as *mut ParkingThread, local_isolate);
    }
}

pub static SHARED_HEAP_TEST_UPDATE_EXTERNAL_MEMORY_WORKER_ISOLATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_update_external_memory_worker_isolate_test_test_info() {
    *SHARED_HEAP_TEST_UPDATE_EXTERNAL_MEMORY_WORKER_ISOLATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestUpdateExternalMemoryWorkerIsolateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UpdateExternalMemoryWorkerIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                908,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                908,
            ),
            UniquePtrSharedHeapTestUpdateExternalMemoryWorkerIsolateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestUpdateExternalMemoryWorkerIsolateTest>>(TestFactoryImplVtable::<SharedHeapTestUpdateExternalMemoryWorkerIsolateTest>::new_shared_heap_test_update_external_memory_worker_isolate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestUpdateExternalMemoryWorkerIsolateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_UPDATE_EXTERNAL_MEMORY_WORKER_ISOLATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestUpdateExternalMemoryWorkerIsolateTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestUpdateExternalMemoryWorkerIsolateTest),
    pub delete: unsafe fn(*mut SharedHeapTestUpdateExternalMemoryWorkerIsolateTest),
    pub set_up: unsafe fn(*mut SharedHeapTestUpdateExternalMemoryWorkerIsolateTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestUpdateExternalMemoryWorkerIsolateTest),
    pub test_body: unsafe fn(*mut SharedHeapTestUpdateExternalMemoryWorkerIsolateTest),
    pub setup:
        unsafe fn(*mut SharedHeapTestUpdateExternalMemoryWorkerIsolateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_UPDATE_EXTERNAL_MEMORY_WORKER_ISOLATE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestUpdateExternalMemoryWorkerIsolateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestUpdateExternalMemoryWorkerIsolateTestVtable {
        destroy: SharedHeapTestUpdateExternalMemoryWorkerIsolateTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestUpdateExternalMemoryWorkerIsolateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestUpdateExternalMemoryWorkerIsolateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        );
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let source = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            10,
            AllocationType::SharedOld,
            AllocationHint::new(),
        );
        let value = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            10,
            AllocationType::SharedOld,
            AllocationHint::new(),
        );
        // Start incremental marking (shared GC) on the main isolate.
        Heap::start_incremental_marking(
            Isolate::heap(isolate),
            <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        // Setup client isolate and run the write barrier.
        setup_client_isolate_and_run_callback::<SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTestTestBodyClosure>(
            SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTestTestBodyClosure {
                raw_source: source.deref(),
                raw_value: value.deref(),
            },
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::invoke_major_gc(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            isolate,
        );
    }
}

pub static SHARED_HEAP_TEST_WRITE_BARRIER_FOR_RANGE_SHARED_HEAP_MARKING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_write_barrier_for_range_shared_heap_marking_test_test_info() {
    *SHARED_HEAP_TEST_WRITE_BARRIER_FOR_RANGE_SHARED_HEAP_MARKING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WriteBarrierForRange_SharedHeapMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                919,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                919,
            ),
            UniquePtrSharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest>>(TestFactoryImplVtable::<SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest>::new_shared_heap_test_write_barrier_for_range_shared_heap_marking_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTestTestBodyClosure {
    pub raw_source: Tagged<FixedArray>,
    pub raw_value: Tagged<FixedArray>,
}

impl SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        // Perform a raw store. The write barrier will be triggered manually.
        let slot = <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
            (*this).raw_source.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0,
        );
        slot.store(TaggedObject::from_tagged_impl((*this).raw_value.base.base));
        // Assert that object and value are still unmarked before the write barrier.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(Isolate::heap(i_client_isolate)))
                            .base
                            .is_unmarked((*this).raw_value.base)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        945,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_client_isolate->heap()->marking_state()->IsUnmarked(raw_value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(Isolate::heap(i_client_isolate)))
                            .base
                            .is_unmarked((*this).raw_source.base)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        947,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_client_isolate->heap()->marking_state()->IsUnmarked(raw_source)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Invoke the range write barrier on the client isolate.
        WriteBarrier::for_range::<CompressedObjectSlot>(
            Isolate::heap(i_client_isolate),
            (*this).raw_source.base,
            slot,
            slot.base.add(1),
        );
        // The range write barrier should unconditionally mark the value.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(Isolate::heap(i_client_isolate))).base.is_marked((*this).raw_value.base)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        954,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_client_isolate->heap()->marking_state()->IsMarked(raw_value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

impl SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_WRITE_BARRIER_FOR_RANGE_SHARED_HEAP_MARKING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest),
    pub delete: unsafe fn(*mut SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest),
    pub set_up: unsafe fn(*mut SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest),
    pub test_body: unsafe fn(*mut SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest),
    pub setup:
        unsafe fn(*mut SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_WRITE_BARRIER_FOR_RANGE_SHARED_HEAP_MARKING_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTestVtable {
        destroy: SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTestTestBodyClosure::call(
            this,
            client_isolate,
            i_client_isolate,
        )
    }
}

/// The index the shared rtts array is grown to up front, and the larger one the
/// blocking thread asks for so that it has to grow the array again.
pub const PREPARED_TYPE_INDEX: u32 = 8;

pub const BLOCKING_TYPE_INDEX: u32 = 4096;

/// Runs into wasm_shared_canonical_types_mutex through production code, while
/// the main thread holds it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareSharedCanonicalTypeThread {
    pub base: ParkingThread,
    pub sema_mutex_held: *mut Semaphore,
    pub sema_done: *mut Semaphore,
}

impl PrepareSharedCanonicalTypeThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, sema_mutex_held: *mut Semaphore, sema_done: *mut Semaphore) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"PrepareSharedCanonicalTypeThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const PREPARE_SHARED_CANONICAL_TYPE_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).sema_mutex_held = sema_mutex_held;
        (*this).sema_done = sema_done;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback::<PrepareSharedCanonicalTypeThreadRunClosure>(
            PrepareSharedCanonicalTypeThreadRunClosure { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareSharedCanonicalTypeThreadRunClosure {
    pub this_: *mut PrepareSharedCanonicalTypeThread,
}

impl PrepareSharedCanonicalTypeThreadRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        let _scope = rt::scoped(HandleScope::new(i_client_isolate));
        // Only start once the main thread holds the mutex, so that this call
        // is guaranteed to block on it.
        Semaphore::wait((*(*this).this_).sema_mutex_held);
        TypeCanonicalizer::prepare_for_canonical_type_id(
            i_client_isolate,
            CanonicalTypeIndex { base: TypeIndex { index: BLOCKING_TYPE_INDEX } },
            StrongAlias::<SharedFlagTag, bool>::from_move(true),
        );
        Semaphore::signal((*(*this).this_).sema_done);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareSharedCanonicalTypeThreadVtable {
    pub destroy: unsafe fn(*mut PrepareSharedCanonicalTypeThread),
    pub delete: unsafe fn(*mut PrepareSharedCanonicalTypeThread),
    pub run: unsafe fn(*mut PrepareSharedCanonicalTypeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut PrepareSharedCanonicalTypeThread),
    pub dispatch: unsafe fn(*mut PrepareSharedCanonicalTypeThread),
}

pub static PREPARE_SHARED_CANONICAL_TYPE_THREAD_VTABLE: rt::Const<(
    rt::VTable<PrepareSharedCanonicalTypeThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrepareSharedCanonicalTypeThreadVtable {
        destroy: PrepareSharedCanonicalTypeThread::destroy,
        delete: |p0| unsafe {
            PrepareSharedCanonicalTypeThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: PrepareSharedCanonicalTypeThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl Call for PrepareSharedCanonicalTypeThreadRunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate) {
        PrepareSharedCanonicalTypeThreadRunClosure::call(this, client_isolate, i_client_isolate)
    }
}

/// Fails the process if the interaction below does not finish. The deadlocked
/// threads cannot report anything themselves, and a hung test would otherwise
/// only be caught by the test runner's global timeout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadlockWatchdogThread {
    pub base: Thread,
    pub sema_done: *mut Semaphore,
}

impl DeadlockWatchdogThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, sema_done: *mut Semaphore) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"DeadlockWatchdogThread".as_ptr(), 0));
        (*this).base.vptr = &raw const DEADLOCK_WATCHDOG_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).sema_done = sema_done;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        if !Semaphore::wait_for((*this).sema_done, &TimeDelta::from_seconds(30)) {
            fatal!(c"deadlock: an isolate blocked on wasm_shared_canonical_types_mutex_ never reached a safepoint, so the shared GC could not complete");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadlockWatchdogThreadVtable {
    pub destroy: unsafe fn(*mut DeadlockWatchdogThread),
    pub delete: unsafe fn(*mut DeadlockWatchdogThread),
    pub run: unsafe fn(*mut DeadlockWatchdogThread),
    pub notify_started_and_dispatch: unsafe fn(*mut DeadlockWatchdogThread),
    pub dispatch: unsafe fn(*mut DeadlockWatchdogThread),
}

impl rt::Destroy for DeadlockWatchdogThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeadlockWatchdogThread) { DeadlockWatchdogThread::destroy(this) }
}

pub static DEADLOCK_WATCHDOG_THREAD_VTABLE: rt::Const<(rt::VTable<DeadlockWatchdogThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeadlockWatchdogThreadVtable {
            destroy: DeadlockWatchdogThread::destroy,
            delete: |p0| unsafe {
                DeadlockWatchdogThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: DeadlockWatchdogThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

/// Regression test for b/538572369: wasm_shared_canonical_types_mutex is held
/// across shared-heap allocations in prepare_for_canonical_type_id and
/// create_map_for_type, so it has to be acquired in a parked state. A client
/// isolate blocked on it without parking never reaches the safepoint that a
/// concurrent shared GC waits for, and both threads hang.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        );
        check!(Isolate::is_shared_space_isolate(isolate), c"isolate->is_shared_space_isolate()");
        let local_isolate = Isolate::main_thread_local_isolate(isolate);
        // Grow the shared rtts array once, so that the background thread's request
        // for a larger index gets past the fast path and has to take the mutex.
        TypeCanonicalizer::prepare_for_canonical_type_id(
            isolate,
            CanonicalTypeIndex { base: TypeIndex { index: PREPARED_TYPE_INDEX } },
            StrongAlias::<SharedFlagTag, bool>::from_move(true),
        );
        rt::object!(sema_mutex_held = Semaphore::construct(0));
        rt::object!(sema_done = Semaphore::construct(0));
        rt::scoped!(
            UniquePtrPrepareSharedCanonicalTypeThread,
            blocker = make_unique_0_prepare_shared_canonical_type_thread(sema_mutex_held, sema_done)
        );
        check!(Thread::start(&raw mut (*blocker.arrow()).base.base.base), c"blocker->Start()");
        rt::object!(watchdog = DeadlockWatchdogThread::construct(sema_done));
        check!(Thread::start(watchdog as *mut Thread), c"watchdog.Start()");
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(Isolate::wasm_shared_canonical_types_mutex(isolate)));
            Semaphore::signal(sema_mutex_held);
            // There is no way to observe that the other thread is blocked inside
            // base::Mutex::Lock, so give it a moment to get there. Losing this race
            // makes the test pass spuriously, never fail spuriously.
            OS::sleep(TimeDelta::from_milliseconds(200));
            // Waits for a global safepoint, which the blocked isolate cannot reach.
            Heap::collect_garbage_shared(
                Isolate::heap(isolate),
                Isolate::main_thread_local_heap(isolate),
                GarbageCollectionReason::Testing,
            );
        }
        ParkingThread::parked_join_local_isolate(blocker.arrow() as *mut ParkingThread, local_isolate);
        Thread::join(watchdog as *mut Thread);
    }
}

pub static SHARED_HEAP_TEST_SHARED_CANONICAL_TYPES_MUTEX_IS_SAFEPOINT_AWARE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_shared_canonical_types_mutex_is_safepoint_aware_test_test_info() {
    *SHARED_HEAP_TEST_SHARED_CANONICAL_TYPES_MUTEX_IS_SAFEPOINT_AWARE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedCanonicalTypesMutexIsSafepointAware".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1024,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1024,
            ),
            UniquePtrSharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest>,
                >(TestFactoryImplVtable::<
                    SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest,
                >::new_shared_heap_test_shared_canonical_types_mutex_is_safepoint_aware_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_TEST_SHARED_CANONICAL_TYPES_MUTEX_IS_SAFEPOINT_AWARE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Regression test for b/538572369: wasm_shared_canonical_types_mutex is held
        // across shared-heap allocations in prepare_for_canonical_type_id and
        // create_map_for_type, so it has to be acquired in a parked state. A client
        // isolate blocked on it without parking never reaches the safepoint that a
        // concurrent shared GC waits for, and both threads hang.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest),
    pub delete: unsafe fn(*mut SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest),
    pub set_up: unsafe fn(*mut SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest),
    pub tear_down: unsafe fn(*mut SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest),
    pub test_body: unsafe fn(*mut SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest),
    pub setup: unsafe fn(
        *mut SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_TEST_SHARED_CANONICAL_TYPES_MUTEX_IS_SAFEPOINT_AWARE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTestVtable {
        destroy: SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest::destroy,
        delete: |p0| unsafe {
            SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithEmptySharedHeapFlagsMixin {
    pub base: Test,
}

impl WithEmptySharedHeapFlagsMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).empty_shared_heap, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithEmptySharedHeapFlagsMixinVtable {
    pub destroy: unsafe fn(*mut WithEmptySharedHeapFlagsMixin),
    pub delete: unsafe fn(*mut WithEmptySharedHeapFlagsMixin),
    pub set_up: unsafe fn(*mut WithEmptySharedHeapFlagsMixin),
    pub tear_down: unsafe fn(*mut WithEmptySharedHeapFlagsMixin),
    pub test_body: unsafe fn(*mut WithEmptySharedHeapFlagsMixin),
    pub setup: unsafe fn(*mut WithEmptySharedHeapFlagsMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(rt::VTable<WithEmptySharedHeapFlagsMixinVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithEmptySharedHeapFlagsMixinVtable {
            destroy: WithEmptySharedHeapFlagsMixin::destroy,
            delete: |p0| unsafe {
                WithEmptySharedHeapFlagsMixin::destroy(p0);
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
pub struct SharedHeapEmptyTestFlagImplicationsTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>,
}

impl SharedHeapEmptyTestFlagImplicationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_flag_value_ref((*V8_FLAGS.p()).empty_shared_heap),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        1074,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.empty_shared_heap".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_flag_value_ref((*V8_FLAGS.p()).shared_heap),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        1075,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.shared_heap".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_flag_value(FlagValues::SHARED_STRING_TABLE),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        1076,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8_flags.shared_string_table".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static SHARED_HEAP_EMPTY_TEST_FLAG_IMPLICATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_empty_test_flag_implications_test_test_info() {
    *SHARED_HEAP_EMPTY_TEST_FLAG_IMPLICATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapEmptyTestFlagImplicationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FlagImplications".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_empty_test_platform(),
            SuiteApiResolverSharedHeapEmptyTestPlatform::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1073,
            ),
            SuiteApiResolverSharedHeapEmptyTestPlatform::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1073,
            ),
            UniquePtrSharedHeapEmptyTestFlagImplicationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapEmptyTestFlagImplicationsTest>>(TestFactoryImplVtable::<SharedHeapEmptyTestFlagImplicationsTest>::new_shared_heap_empty_test_flag_implications_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapEmptyTestFlagImplicationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_EMPTY_TEST_FLAG_IMPLICATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTestFlagImplicationsTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapEmptyTestFlagImplicationsTest),
    pub delete: unsafe fn(*mut SharedHeapEmptyTestFlagImplicationsTest),
    pub set_up: unsafe fn(*mut SharedHeapEmptyTestFlagImplicationsTest),
    pub tear_down: unsafe fn(*mut SharedHeapEmptyTestFlagImplicationsTest),
    pub test_body: unsafe fn(*mut SharedHeapEmptyTestFlagImplicationsTest),
    pub setup: unsafe fn(*mut SharedHeapEmptyTestFlagImplicationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_EMPTY_TEST_FLAG_IMPLICATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapEmptyTestFlagImplicationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapEmptyTestFlagImplicationsTestVtable {
        destroy: SharedHeapEmptyTestFlagImplicationsTest::destroy,
        delete: |p0| unsafe {
            SharedHeapEmptyTestFlagImplicationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapEmptyTestFlagImplicationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTestEmptySharedHeapPassesTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>,
}

impl SharedHeapEmptyTestEmptySharedHeapPassesTest {
    pub unsafe fn test_body(this: *mut Self) {
        FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinSharedHeapEmptyTestPlatform>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
            )) as *mut FactoryBase<Factory>,
            10,
            AllocationType::Young,
            AllocationHint::new(),
        );
        FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinSharedHeapEmptyTestPlatform>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
            )) as *mut FactoryBase<Factory>,
            10,
            AllocationType::Old,
            AllocationHint::new(),
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinSharedHeapEmptyTestPlatform>::invoke_major_gc(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
            WithIsolateScopeMixinVtable::<WithIsolateMixinSharedHeapEmptyTestPlatform>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
            ),
        );
    }
}

pub static SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_PASSES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_empty_test_empty_shared_heap_passes_test_test_info() {
    *SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_PASSES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapEmptyTestEmptySharedHeapPassesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptySharedHeapPasses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_empty_test_platform(),
            SuiteApiResolverSharedHeapEmptyTestPlatform::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1079,
            ),
            SuiteApiResolverSharedHeapEmptyTestPlatform::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1079,
            ),
            UniquePtrSharedHeapEmptyTestEmptySharedHeapPassesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapEmptyTestEmptySharedHeapPassesTest>>(TestFactoryImplVtable::<SharedHeapEmptyTestEmptySharedHeapPassesTest>::new_shared_heap_empty_test_empty_shared_heap_passes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapEmptyTestEmptySharedHeapPassesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_PASSES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTestEmptySharedHeapPassesTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapPassesTest),
    pub delete: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapPassesTest),
    pub set_up: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapPassesTest),
    pub tear_down: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapPassesTest),
    pub test_body: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapPassesTest),
    pub setup: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapPassesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_PASSES_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapEmptyTestEmptySharedHeapPassesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapEmptyTestEmptySharedHeapPassesTestVtable {
        destroy: SharedHeapEmptyTestEmptySharedHeapPassesTest::destroy,
        delete: |p0| unsafe {
            SharedHeapEmptyTestEmptySharedHeapPassesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapEmptyTestEmptySharedHeapPassesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTestEmptySharedHeapCrashesTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>,
}

impl SharedHeapEmptyTestEmptySharedHeapCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ i_isolate()->factory()->NewFixedArray(10, AllocationType::kSharedOld); InvokeMajorGC(i_isolate()); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 1091, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                FactoryBase::<Factory>::new_fixed_array(
                                    Isolate::factory(WithIsolateScopeMixinVtable::<
                                        WithIsolateMixinSharedHeapEmptyTestPlatform,
                                    >::i_isolate(
                                        this as *const WithIsolateScopeMixinVtable<
                                            WithIsolateMixinSharedHeapEmptyTestPlatform,
                                        >,
                                    )) as *mut FactoryBase<Factory>,
                                    10,
                                    AllocationType::SharedOld,
                                    AllocationHint::new(),
                                );
                                WithIsolateScopeMixinVtable::<WithIsolateMixinSharedHeapEmptyTestPlatform>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>, WithIsolateScopeMixinVtable::<WithIsolateMixinSharedHeapEmptyTestPlatform>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>));
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                        1091,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_CRASHES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_empty_test_empty_shared_heap_crashes_test_test_info() {
    *SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_CRASHES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedHeapEmptyTestEmptySharedHeapCrashesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptySharedHeapCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_heap_empty_test_platform(),
            SuiteApiResolverSharedHeapEmptyTestPlatform::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1085,
            ),
            SuiteApiResolverSharedHeapEmptyTestPlatform::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                1085,
            ),
            UniquePtrSharedHeapEmptyTestEmptySharedHeapCrashesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedHeapEmptyTestEmptySharedHeapCrashesTest>>(TestFactoryImplVtable::<SharedHeapEmptyTestEmptySharedHeapCrashesTest>::new_shared_heap_empty_test_empty_shared_heap_crashes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapEmptyTestEmptySharedHeapCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_CRASHES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTestEmptySharedHeapCrashesTestVtable {
    pub destroy: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapCrashesTest),
    pub delete: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapCrashesTest),
    pub set_up: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapCrashesTest),
    pub tear_down: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapCrashesTest),
    pub test_body: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapCrashesTest),
    pub setup: unsafe fn(*mut SharedHeapEmptyTestEmptySharedHeapCrashesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedHeapEmptyTestEmptySharedHeapCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapEmptyTestEmptySharedHeapCrashesTestVtable {
        destroy: SharedHeapEmptyTestEmptySharedHeapCrashesTest::destroy,
        delete: |p0| unsafe {
            SharedHeapEmptyTestEmptySharedHeapCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedHeapEmptyTestEmptySharedHeapCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/shared-heap-unittest.cc

use crate::instance_types;
use crate::include::{v8_data, v8_isolate};
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::GB;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    ConstructWithWaitWhileParked, Delete, UniquePtrSharedHeapEmptyTestEmptySharedHeapCrashesTest,
    UniquePtrSharedHeapEmptyTestEmptySharedHeapPassesTest, UniquePtrSharedHeapEmptyTestFlagImplicationsTest,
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
    UniquePtrSharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest, UniquePtrStateWithHandle,
    UniquePtrStateWithRawPointer, allocator, default_delete, make_unique, make_unique_2, make_unique_bool, unique_ptr,
};
use crate::lib::optional::{OptionalHandleScope, OptionalIsolateWrapper, __optional_destruct_base};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{
    VectorFixedArrayHandle, VectorSharedFixedArrayAllocationThread, VectorSharedLargeOldSpaceAllocationThread,
    VectorSharedMapSpaceAllocationThread, VectorSharedOldSpaceAllocationThread,
    VectorSharedTrustedLargeObjectSpaceAllocationThread, VectorSharedTrustedSpaceAllocationThread,
    VectorTrustedToSharedTrustedPointerOnClient,
};
use crate::src::api::api::Utils;
use crate::src::base::flags::GCFlags;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::{check, check_eq_2, fatal, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag};
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::copies::base::logging::cmp_eq_impl_allocation_space;
use crate::src::execution::local_isolate;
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
use crate::src::heap::local_heap::{Call, ExecuteMainThreadWhileParkedClosure, LocalHeap, SetCurrentLocalHeapScope};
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
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, WithHeapInternals, invoke_major_gc, invoke_minor_gc};
use crate::test_::unittests::test_utils::{
    CountersMode, IsolateWrapper, SharedHeapEmptyTestPlatform, TestJSSharedMemoryWithIsolate,
    TestJSSharedMemoryWithNativeContext, TestJSSharedMemoryWithPlatform, WithInternalIsolateMixin, WithIsolateMixin,
    WithIsolateScopeMixin,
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
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverSharedHeapEmptyTestPlatform, TestFactoryBase, TestFactoryImpl,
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
    pub base: TestJSSharedMemoryWithPlatform,
    pub shared_space_isolate: *mut Isolate,
    pub shared_space_isolate_wrapper: OptionalIsolateWrapper,
}

impl SharedHeapNoClientsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithPlatform::construct(this as *mut TestJSSharedMemoryWithPlatform);
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_NO_CLIENTS_TEST_VTABLE);
        (*this).shared_space_isolate_wrapper = OptionalIsolateWrapper::new();
        OptionalIsolateWrapper::emplace_counters_mode(
            &raw mut (*this).shared_space_isolate_wrapper,
            &mut CountersMode::NoCounters,
        );
        (*this).shared_space_isolate = IsolateWrapper::i_isolate(OptionalIsolateWrapper::arrow_mut_2(
            &raw mut (*this).shared_space_isolate_wrapper,
        ));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_NO_CLIENTS_TEST_VTABLE);
        (*this).shared_space_isolate = std::ptr::null_mut::<Isolate>();
        OptionalIsolateWrapper::destroy(&raw mut (*this).shared_space_isolate_wrapper);
        TestJSSharedMemoryWithPlatform::destroy(this as *mut TestJSSharedMemoryWithPlatform);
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

pub unsafe fn setup_client_isolate_and_run_callback(callback: impl Fn(*mut v8_isolate::Isolate, *mut Isolate) + Copy) {
    rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, false));
    let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
    let i_client_isolate = client_isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(IsolateScope::new(client_isolate));
    callback(client_isolate, i_client_isolate);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedOldSpaceAllocationThread {
    pub base: ParkingThread,
}

impl SharedOldSpaceAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const SharedOldSpaceAllocationThreadVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }
}

rt::forward!(SharedOldSpaceAllocationThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SharedOldSpaceAllocationThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedOldSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_OLD_SPACE_ALLOCATION_THREAD_VTABLE);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback(
            |client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate| {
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
            },
        );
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

rt::forward!(SharedOldSpaceAllocationThread as Construct: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedOldSpaceTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestConcurrentAllocationInSharedOldSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            )),
            SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ConcurrentAllocationInSharedOldSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                91,
            ))
            .0,
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                91,
            ),
            UniquePtrSharedHeapTestConcurrentAllocationInSharedOldSpaceTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SharedHeapTestConcurrentAllocationInSharedOldSpaceTest>,
                    UniquePtrSharedHeapTestConcurrentAllocationInSharedOldSpaceTest,
                >(TestFactoryImpl::<
                    SharedHeapTestConcurrentAllocationInSharedOldSpaceTest,
                >::new_shared_heap_test_concurrent_allocation_in_shared_old_space_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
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
            rt::scoped!(unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>, thread = make_unique_2::<SharedOldSpaceAllocationThread>());
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedOldSpaceAllocationThread::push_back(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_old_space_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestConcurrentAllocationInSharedOldSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_OLD_SPACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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

rt::forward!(SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure as Call: call(this: *const Self, parked: *const ParkedScope) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest {
    pub base: WithHeapInternals<TestJSSharedMemoryWithIsolate>,
}

impl SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest {
    pub unsafe fn test_body(this: *mut Self) {
        check!(
            Isolate::is_shared_space_isolate(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >
            )),
            c"i_isolate()->is_shared_space_isolate()"
        );
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        WithHeapInternals::<TestJSSharedMemoryWithIsolate>::simulate_full_space(Heap::shared_trusted_space(
            WithHeapInternals::<TestJSSharedMemoryWithIsolate>::heap(
                this as *const WithHeapInternals<TestJSSharedMemoryWithIsolate>,
            ),
        ) as *mut PagedSpace);
        WithHeapInternals::<TestJSSharedMemoryWithIsolate>::set_force_gc_on_next_allocation(
            this as *mut WithHeapInternals<TestJSSharedMemoryWithIsolate>,
            true,
        );
        let initial_gc_count = Heap::gc_count(WithHeapInternals::<TestJSSharedMemoryWithIsolate>::heap(
            this as *const WithHeapInternals<TestJSSharedMemoryWithIsolate>,
        ));
        let array = DirectHandle::<TrustedByteArray>::from_handle(FactoryBase::<Factory>::new_trusted_byte_array(
            Isolate::factory(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >,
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
                &Heap::gc_count(WithHeapInternals::<TestJSSharedMemoryWithIsolate>::heap(
                    this as *const WithHeapInternals<TestJSSharedMemoryWithIsolate>,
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestWithInternals".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AllocationGCInSharedTrustedSpaceOnMainIsolate".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 108)).0, get_type_id_test_js_shared_memory_with_isolate_with_heap_internals(), SuiteApiResolver::<WithHeapInternals<TestJSSharedMemoryWithIsolate>>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 108), SuiteApiResolver::<WithHeapInternals<TestJSSharedMemoryWithIsolate>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 108), UniquePtrSharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest>, UniquePtrSharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest>(TestFactoryImpl::<SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest>::new_shared_heap_test_with_internals_allocation_gc_in_shared_trusted_space_on_main_isolate_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternals::<TestJSSharedMemoryWithIsolate>::construct(
            this as *mut WithHeapInternals<TestJSSharedMemoryWithIsolate>,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            SHARED_HEAP_TEST_WITH_INTERNALS_ALLOCATION_GC_IN_SHARED_TRUSTED_SPACE_ON_MAIN_ISOLATE_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternals::<TestJSSharedMemoryWithIsolate>::destroy(
            this as *mut WithHeapInternals<TestJSSharedMemoryWithIsolate>,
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const SharedTrustedSpaceAllocationThreadVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }
}

rt::forward!(SharedTrustedSpaceAllocationThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SharedTrustedSpaceAllocationThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedTrustedSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_TRUSTED_SPACE_ALLOCATION_THREAD_VTABLE);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let num_iterations: i32 = 2000;
        setup_client_isolate_and_run_callback(
            move |client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate| {
                let _scope = rt::scoped(HandleScope::new(i_client_isolate));
                for _ in 0..num_iterations {
                    FactoryBase::<Factory>::new_trusted_byte_array(
                        Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                        10,
                        AllocationType::SharedTrusted,
                    );
                }
                invoke_major_gc(i_client_isolate);
                pump_message_loop(V8::get_current_platform(), client_isolate, MessageLoopBehavior::DoNotWait);
            },
        );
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

rt::forward!(SharedTrustedSpaceAllocationThread as Construct: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            )),
            SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_trusted_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_SPACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConcurrentAllocationInSharedTrustedSpace".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 151)).0, get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 151), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 151), UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest>, UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest>(TestFactoryImpl::<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_trusted_space_test())).0) as *mut TestFactoryBase)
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
            rt::scoped!(unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>, thread = make_unique_2::<SharedTrustedSpaceAllocationThread>());
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedTrustedSpaceAllocationThread::push_back(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_trusted_space_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_SPACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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

rt::forward!(SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure as Call: call(this: *const Self, parked: *const ParkedScope) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeOldSpaceAllocationThread {
    pub base: ParkingThread,
}

impl SharedLargeOldSpaceAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const SharedLargeOldSpaceAllocationThreadVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }
}

rt::forward!(SharedLargeOldSpaceAllocationThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SharedLargeOldSpaceAllocationThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedOldSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_LARGE_OLD_SPACE_ALLOCATION_THREAD_VTABLE);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback(
            |client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate| {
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
                        BasePage::is_large(BasePage::from_heap_object_isolate(
                            i_client_isolate,
                            fixed_array.deref().base
                        )),
                        c"BasePage::FromHeapObject(i_client_isolate, *fixed_array) ->is_large()"
                    );
                }
                invoke_major_gc(i_client_isolate);
                pump_message_loop(V8::get_current_platform(), client_isolate, MessageLoopBehavior::DoNotWait);
            },
        );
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

rt::forward!(SharedLargeOldSpaceAllocationThread as Construct: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            )),
            SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_LARGE_OLD_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_large_old_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_LARGE_OLD_SPACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConcurrentAllocationInSharedLargeOldSpace".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 200)).0, get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 200), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 200), UniquePtrSharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest>, UniquePtrSharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest>(TestFactoryImpl::<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_large_old_space_test())).0) as *mut TestFactoryBase)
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
            rt::scoped!(unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>, thread = make_unique_2::<SharedLargeOldSpaceAllocationThread>());
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedLargeOldSpaceAllocationThread::push_back(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_large_old_space_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_LARGE_OLD_SPACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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

rt::forward!(SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure as Call: call(this: *const Self, parked: *const ParkedScope) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpaceAllocationThread {
    pub base: ParkingThread,
}

impl SharedTrustedLargeObjectSpaceAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const SharedTrustedLargeObjectSpaceAllocationThreadVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }
}

rt::forward!(SharedTrustedLargeObjectSpaceAllocationThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SharedTrustedLargeObjectSpaceAllocationThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedTrustedLargeObjectSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_TRUSTED_LARGE_OBJECT_SPACE_ALLOCATION_THREAD_VTABLE);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback(
            |client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate| {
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
                        BasePage::is_large(BasePage::from_heap_object_isolate(
                            i_client_isolate,
                            fixed_array.deref().base
                        )),
                        c"BasePage::FromHeapObject(i_client_isolate, *fixed_array) ->is_large()"
                    );
                }
                invoke_major_gc(i_client_isolate);
                pump_message_loop(V8::get_current_platform(), client_isolate, MessageLoopBehavior::DoNotWait);
            },
        );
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

rt::forward!(SharedTrustedLargeObjectSpaceAllocationThread as Construct: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >,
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConcurrentAllocationInSharedTrustedLargeObjectSpace".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 249)).0, get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 249), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 249), UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest>, UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest>(TestFactoryImpl::<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_trusted_large_object_space_test())).0) as *mut TestFactoryBase)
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
            rt::scoped!(unique_ptr<SharedTrustedLargeObjectSpaceAllocationThread, default_delete<SharedTrustedLargeObjectSpaceAllocationThread>>, thread = make_unique_2::<SharedTrustedLargeObjectSpaceAllocationThread>());
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedTrustedLargeObjectSpaceAllocationThread::push_back(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_trusted_large_object_space_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_LARGE_OBJECT_SPACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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

rt::forward!(SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure as Call: call(this: *const Self, parked: *const ParkedScope) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestTrustedToSharedTrustedPointerTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestTrustedToSharedTrustedPointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >,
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
        let raw_bytes_size = rt::len(RAW_BYTES.p()) as i32;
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
            IsolateForSandbox::new::<Isolate>(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >,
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
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::invoke_major_gc(this as *mut WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>, isolate);
    }
}

pub static SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_trusted_to_shared_trusted_pointer_test_test_info() {
    *SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TrustedToSharedTrustedPointer".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 268)).0, get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 268), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 268), UniquePtrSharedHeapTestTrustedToSharedTrustedPointerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestTrustedToSharedTrustedPointerTest>, UniquePtrSharedHeapTestTrustedToSharedTrustedPointerTest>(TestFactoryImpl::<SharedHeapTestTrustedToSharedTrustedPointerTest>::new_shared_heap_test_trusted_to_shared_trusted_pointer_test())).0) as *mut TestFactoryBase)
    };
}

/// Use random bytes here since we don't ever run the bytecode.
pub static RAW_BYTES: rt::Const<[u8; 4]> = rt::Const::new([1, 2, 3, 4]);

impl SharedHeapTestTrustedToSharedTrustedPointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const TrustedToSharedTrustedPointerOnClientVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }
}

rt::forward!(TrustedToSharedTrustedPointerOnClient as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TrustedToSharedTrustedPointerOnClient {
    #[inline]
    pub unsafe fn construct(this: *mut Self, sem_ready: *mut ParkingSemaphore, sema_done: *mut ParkingSemaphore) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"TrustedToSharedTrustedPointerOnClient".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_VTABLE);
        (*this).sema_ready = sem_ready;
        (*this).sema_done = sema_done;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback(
            move |client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate| {
                let factory = Isolate::factory(i_client_isolate);
                let _scope = rt::scoped(HandleScope::new(i_client_isolate));
                let keep_alive_bc: DirectHandle<BytecodeArray> = {
                    rt::scoped!(HandleScope, nested_scope = HandleScope::new(i_client_isolate));
                    let constant_pool = DirectHandle::<TrustedFixedArray>::from_handle(
                        FactoryBase::<Factory>::new_trusted_fixed_array(
                            factory as *mut FactoryBase<Factory>,
                            0,
                            AllocationType::Trusted,
                        ),
                    );
                    let handler_table =
                        DirectHandle::<TrustedByteArray>::from_handle(FactoryBase::<Factory>::new_trusted_byte_array(
                            factory as *mut FactoryBase<Factory>,
                            3,
                            AllocationType::SharedTrusted,
                        ));
                    let _cmp =
                        cmp_eq_impl_allocation_space(
                            BaseSpace::identity(BasePage::owner(MemoryChunk::metadata(
                                MemoryChunk::from_heap_object::<TrustedByteArray>(handler_table.deref()),
                            ))),
                            AllocationSpace::SHARED_TRUSTED_SPACE,
                        );
                    rt::check!(_cmp, v8_fatal, c"MemoryChunk::FromHeapObject(*handler_table) ->Metadata() ->owner() ->identity() == SHARED_TRUSTED_SPACE");
                    // Use random bytes here since we don't ever run the bytecode.
                    let raw_bytes_size = rt::len(RUN_RAW_BYTES.p()) as i32;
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
                Semaphore::signal((*this).sema_ready as *mut Semaphore);
                ParkingSemaphore::parked_wait_local_isolate(
                    (*this).sema_done,
                    Isolate::main_thread_local_isolate(i_client_isolate),
                );
                let handler_table = BytecodeArray::handler_table(keep_alive_bc.arrow().arrow().arrow());
                check!(is_trusted_byte_array_heap_object(handler_table.base), c"IsTrustedByteArray(handler_table)");
                check_eq_2!(
                    *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::length(
                        handler_table.arrow() as *const TrustedFixedArrayBase
                    )),
                    3,
                    c"handler_table->length().value() == 3u"
                );
                pump_message_loop(V8::get_current_platform(), client_isolate, MessageLoopBehavior::DoNotWait);
            },
        );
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestTrustedToSharedTrustedPointerOnClientTest {
    pub base: TestJSSharedMemoryWithIsolate,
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
            rt::scoped!(unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>, thread = make_unique_0_trusted_to_shared_trusted_pointer_on_client(sema_ready, sema_done));
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorTrustedToSharedTrustedPointerOnClient::push_back(&raw mut threads, &raw mut thread);
        }
        let local_isolate = Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >,
        ));
        for _ in 0..threads_2 {
            ParkingSemaphore::parked_wait_local_isolate(sema_ready, local_isolate);
        }
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::invoke_major_gc(this as *mut WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>, WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>));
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TrustedToSharedTrustedPointerOnClient".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 364)).0, get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 364), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 364), UniquePtrSharedHeapTestTrustedToSharedTrustedPointerOnClientTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestTrustedToSharedTrustedPointerOnClientTest>, UniquePtrSharedHeapTestTrustedToSharedTrustedPointerOnClientTest>(TestFactoryImpl::<SharedHeapTestTrustedToSharedTrustedPointerOnClientTest>::new_shared_heap_test_trusted_to_shared_trusted_pointer_on_client_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapTestTrustedToSharedTrustedPointerOnClientTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const SharedMapSpaceAllocationThreadVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }
}

rt::forward!(SharedMapSpaceAllocationThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SharedMapSpaceAllocationThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedMapSpaceAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_MAP_SPACE_ALLOCATION_THREAD_VTABLE);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback(
            |client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate| {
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
            },
        );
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

rt::forward!(SharedMapSpaceAllocationThread as Construct: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedMapSpaceTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestConcurrentAllocationInSharedMapSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            )),
            SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_MAP_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_map_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_MAP_SPACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ConcurrentAllocationInSharedMapSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                419,
            ))
            .0,
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                419,
            ),
            SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                419,
            ),
            UniquePtrSharedHeapTestConcurrentAllocationInSharedMapSpaceTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SharedHeapTestConcurrentAllocationInSharedMapSpaceTest>,
                    UniquePtrSharedHeapTestConcurrentAllocationInSharedMapSpaceTest,
                >(TestFactoryImpl::<
                    SharedHeapTestConcurrentAllocationInSharedMapSpaceTest,
                >::new_shared_heap_test_concurrent_allocation_in_shared_map_space_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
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
            rt::scoped!(unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>, thread = make_unique_2::<SharedMapSpaceAllocationThread>());
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedMapSpaceAllocationThread::push_back(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_map_space_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestConcurrentAllocationInSharedMapSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_MAP_SPACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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

rt::forward!(SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure as Call: call(this: *const Self, parked: *const ParkedScope) = Self::call);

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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapNoClientsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SharedCollectionWithoutClients".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 435)).0, get_type_id_shared_heap_no_clients_test(), SuiteApiResolver::<SharedHeapNoClientsTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 435), SuiteApiResolver::<SharedHeapNoClientsTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 435), UniquePtrSharedHeapNoClientsTestSharedCollectionWithoutClientsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapNoClientsTestSharedCollectionWithoutClientsTest>, UniquePtrSharedHeapNoClientsTestSharedCollectionWithoutClientsTest>(TestFactoryImpl::<SharedHeapNoClientsTestSharedCollectionWithoutClientsTest>::new_shared_heap_no_clients_test_shared_collection_without_clients_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapNoClientsTestSharedCollectionWithoutClientsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapNoClientsTest::construct(this as *mut SharedHeapNoClientsTest);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_NO_CLIENTS_TEST_SHARED_COLLECTION_WITHOUT_CLIENTS_TEST_VTABLE);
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
    setup_client_isolate_and_run_callback(
        move |client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate| {
            let _outer_scope = rt::scoped(HandleScope::new(i_client_isolate));
            rt::scoped!(VectorFixedArrayHandle, arrays_in_handles = VectorFixedArrayHandle::new());
            let kept_alive_in_handle: i32 = 1000;
            let kept_alive_in_heap: i32 = 100;
            let arrays_in_heap = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                kept_alive_in_heap as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            for i in 0..DEFAULT_NUM_ITERATIONS.wrapping_mul(iterations) {
                rt::scoped!(HandleScope, scope = HandleScope::new(i_client_isolate));
                let array = FactoryBase::<Factory>::new_fixed_array(
                    Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
                    100,
                    AllocationType::SharedOld,
                    AllocationHint::new(),
                );
                if i < kept_alive_in_handle {
                    // Keep some of those arrays alive across GCs through handles.
                    VectorFixedArrayHandle::push_back_move(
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
            let mut begin = VectorFixedArrayHandle::begin_mut(&raw mut arrays_in_handles);
            let end = VectorFixedArrayHandle::end_mut(&raw mut arrays_in_handles);
            while !eq_wrap_iter::<Handle<FixedArray>>(begin, end) {
                let array = DirectHandle::<FixedArray>::from_handle(*begin.deref());
                check_eq_2!(
                    *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                        array.arrow().arrow().arrow() as *const FixedArrayBase
                    )),
                    100,
                    c"array->length().value() == 100u"
                );
                __wrap_iter::<*mut Handle<FixedArray>>::inc(&raw mut begin);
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
                    *SafeHeapObjectSize::value_move(
                        &mut FixedArrayBase::length(array.arrow() as *const FixedArrayBase)
                    ),
                    100,
                    c"array->length().value() == 100u"
                );
            }
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithOneClientTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestSharedCollectionWithOneClientTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).max_old_space_size, 8);
        LocalIsolate::execute_main_thread_while_parked::<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            )),
            SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_ONE_CLIENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_shared_collection_with_one_client_test_test_info() {
    *SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_ONE_CLIENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SharedCollectionWithOneClient".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 482)).0, get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 482), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 482), UniquePtrSharedHeapTestSharedCollectionWithOneClientTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestSharedCollectionWithOneClientTest>, UniquePtrSharedHeapTestSharedCollectionWithOneClientTest>(TestFactoryImpl::<SharedHeapTestSharedCollectionWithOneClientTest>::new_shared_heap_test_shared_collection_with_one_client_test())).0) as *mut TestFactoryBase)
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
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_ONE_CLIENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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

rt::forward!(SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure as local_isolate::Call: call(this: *const Self) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFixedArrayAllocationThread {
    pub base: ParkingThread,
}

impl SharedFixedArrayAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const SharedFixedArrayAllocationThreadVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }
}

rt::forward!(SharedFixedArrayAllocationThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SharedFixedArrayAllocationThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"SharedFixedArrayAllocationThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_FIXED_ARRAY_ALLOCATION_THREAD_VTABLE);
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

rt::forward!(SharedFixedArrayAllocationThread as Construct: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithMultipleClientsTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestSharedCollectionWithMultipleClientsTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).max_old_space_size, 8);
        LocalIsolate::execute_main_thread_while_parked::<
            SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            )),
            SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure { _empty: 0 },
        );
    }
}

pub static SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_MULTIPLE_CLIENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_shared_collection_with_multiple_clients_test_test_info() {
    *SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_MULTIPLE_CLIENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SharedCollectionWithMultipleClients".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                499,
            ))
            .0,
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                499,
            ),
            SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                499,
            ),
            UniquePtrSharedHeapTestSharedCollectionWithMultipleClientsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SharedHeapTestSharedCollectionWithMultipleClientsTest>,
                    UniquePtrSharedHeapTestSharedCollectionWithMultipleClientsTest,
                >(TestFactoryImpl::<
                    SharedHeapTestSharedCollectionWithMultipleClientsTest,
                >::new_shared_heap_test_shared_collection_with_multiple_clients_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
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
            rt::scoped!(unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>, thread = make_unique_2::<SharedFixedArrayAllocationThread>());
            check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
            VectorSharedFixedArrayAllocationThread::push_back(&raw mut threads, &raw mut thread);
        }
        ParkingThread::parked_join_all_shared_fixed_array_allocation_thread(parked, &raw const threads);
    }
}

impl SharedHeapTestSharedCollectionWithMultipleClientsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_MULTIPLE_CLIENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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

rt::forward!(SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure as Call: call(this: *const Self, parked: *const ParkedScope) = Self::call);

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
    pub i_client_isolate: *mut Isolate,
    pub state: *mut State,
    pub sema_ready: *mut Semaphore,
    pub sema_execute_start: *mut Semaphore,
    pub sema_execute_complete: *mut Semaphore,
    pub setup_callback: Option<unsafe fn(*mut ConcurrentThread<State>)>,
    pub execute_callback: Option<unsafe fn(*mut ConcurrentThread<State>)>,
    pub complete_callback: Option<unsafe fn(*mut ConcurrentThread<State>)>,
    pub wait_while_parked: bool,
}

impl<State: Copy> ConcurrentThread<State> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ConcurrentThreadVtable<State>)).delete)(this) }

    #[inline]
    pub unsafe fn run(this: *mut Self)
    where
        State: rt::Destroy + New,
        FunctionRef<unsafe fn(usize)>: function_ref::New<
                *mut ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<State>>,
                ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<State>>,
            >,
    {
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        (*this).i_client_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let _isolate_scope = rt::scoped(IsolateScope::new(IsolateWrapper::isolate(isolate_wrapper)));
        // Allocate the state on the stack, so that handles, direct handles or raw
        // pointers are stack-allocated.
        rt::scoped!(State, state = <State as New>::new());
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
                LocalIsolate::execute_main_thread_while_parked::<ConcurrentThreadRunClosure<State>>(
                    Isolate::main_thread_local_isolate((*this).i_client_isolate),
                    ConcurrentThreadRunClosure::<State> { this_: this },
                );
            } else {
                // Do not park, but enter a safepoint every now and then.
                let timeout = TimeDelta::from_milliseconds(100);
                loop {
                    LocalHeap::safepoint(LocalIsolate::heap_mut(Isolate::main_thread_local_isolate(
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
        (*this).state = std::ptr::null_mut::<State>();
    }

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

impl ConcurrentThread<StateWithHandle> {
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
        *(this as *mut *const rt::Table) = rt::table!(CONCURRENT_THREAD_STATE_WITH_HANDLE_VTABLE);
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

    pub unsafe fn run_by_pointer(this: *mut Self) { Self::run(this) }
}

impl ConcurrentThread<StateWithRawPointer> {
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
        *(this as *mut *const rt::Table) = rt::table!(CONCURRENT_THREAD_STATE_WITH_RAW_POINTER_VTABLE);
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

    pub unsafe fn run_by_pointer(this: *mut Self) { Self::run(this) }
}

impl<State: Copy> Delete<(), (), ()> for ConcurrentThread<State> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { ConcurrentThread::<State>::delete(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThreadRunClosure<State> {
    pub this_: *mut ConcurrentThread<State>,
}

impl<State: Copy> ConcurrentThreadRunClosure<State> {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::wait((*(*this).this_).sema_execute_start); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThreadVtable<State> {
    pub destroy: unsafe fn(*mut ConcurrentThread<State>),
    pub delete: unsafe fn(*mut ConcurrentThread<State>),
    pub run: unsafe fn(*mut ConcurrentThread<State>),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentThread<State>),
    pub dispatch: unsafe fn(*mut ConcurrentThread<State>),
}

pub static CONCURRENT_THREAD_STATE_WITH_HANDLE_VTABLE: rt::Const<(
    rt::VTable<ConcurrentThreadVtable<StateWithHandle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentThreadVtable::<StateWithHandle> {
        destroy: ConcurrentThread::<StateWithHandle>::destroy,
        delete: |p0| unsafe {
            ConcurrentThread::<StateWithHandle>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ConcurrentThread::<StateWithHandle>::run_by_pointer,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

pub static CONCURRENT_THREAD_STATE_WITH_RAW_POINTER_VTABLE: rt::Const<(
    rt::VTable<ConcurrentThreadVtable<StateWithRawPointer>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentThreadVtable::<StateWithRawPointer> {
        destroy: ConcurrentThread::<StateWithRawPointer>::destroy,
        delete: |p0| unsafe {
            ConcurrentThread::<StateWithRawPointer>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ConcurrentThread::<StateWithRawPointer>::run_by_pointer,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

rt::forward!(ConcurrentThread<StateWithHandle> as ConstructWithWaitWhileParked: construct(this: *mut Self, wait_while_parked: bool, sema_ready: *mut Semaphore, sema_execute_start: *mut Semaphore, sema_execute_complete: *mut Semaphore) = ConcurrentThread::<StateWithHandle>::construct);
rt::forward!(ConcurrentThread<StateWithRawPointer> as ConstructWithWaitWhileParked: construct(this: *mut Self, wait_while_parked: bool, sema_ready: *mut Semaphore, sema_execute_start: *mut Semaphore, sema_execute_complete: *mut Semaphore) = ConcurrentThread::<StateWithRawPointer>::construct);

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl<State: Copy> local_isolate::Call for ConcurrentThreadRunClosure<State> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ConcurrentThreadRunClosure::<State>::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestBase<State, const WAIT_WHILE_PARKED: bool> {
    pub base: TestJSSharedMemoryWithNativeContext,
    pub state: *mut State,
    pub thread: unique_ptr<ConcurrentThread<State>, default_delete<ConcurrentThread<State>>>,
    pub sema_ready: Semaphore,
    pub sema_execute_start: Semaphore,
    pub sema_execute_complete: Semaphore,
    pub setup_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub execute_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub complete_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub teardown_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
}

pub type SharedHeapTestStateWithHandleUnparked = SharedHeapTestBase<StateWithHandle, false>;

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_NO_WAIT_WHILE_PARKED_VTABLE);
        Semaphore::destroy(&raw mut (*this).sema_execute_complete);
        Semaphore::destroy(&raw mut (*this).sema_execute_start);
        Semaphore::destroy(&raw mut (*this).sema_ready);
        UniquePtrStateWithHandle::destroy::<(), (), ()>(&raw mut (*this).thread);
        TestJSSharedMemoryWithNativeContext::destroy_test_js_shared_memory_with_context(
            this as *mut TestJSSharedMemoryWithNativeContext,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::construct_test_js_shared_memory_with_context(
            this as *mut TestJSSharedMemoryWithNativeContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_NO_WAIT_WHILE_PARKED_VTABLE);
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

pub type SharedHeapTestStateWithHandleParked = SharedHeapTestBase<StateWithHandle, true>;

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_WAIT_WHILE_PARKED_VTABLE);
        Semaphore::destroy(&raw mut (*this).sema_execute_complete);
        Semaphore::destroy(&raw mut (*this).sema_execute_start);
        Semaphore::destroy(&raw mut (*this).sema_ready);
        UniquePtrStateWithHandle::destroy::<(), (), ()>(&raw mut (*this).thread);
        TestJSSharedMemoryWithNativeContext::destroy_test_js_shared_memory_with_context(
            this as *mut TestJSSharedMemoryWithNativeContext,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::construct_test_js_shared_memory_with_context(
            this as *mut TestJSSharedMemoryWithNativeContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_WAIT_WHILE_PARKED_VTABLE);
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

pub type SharedHeapTestStateWithRawPointerUnparked = SharedHeapTestBase<StateWithRawPointer, false>;

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_NO_WAIT_WHILE_PARKED_VTABLE);
        Semaphore::destroy(&raw mut (*this).sema_execute_complete);
        Semaphore::destroy(&raw mut (*this).sema_execute_start);
        Semaphore::destroy(&raw mut (*this).sema_ready);
        UniquePtrStateWithRawPointer::destroy::<(), (), ()>(&raw mut (*this).thread);
        TestJSSharedMemoryWithNativeContext::destroy_test_js_shared_memory_with_context(
            this as *mut TestJSSharedMemoryWithNativeContext,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::construct_test_js_shared_memory_with_context(
            this as *mut TestJSSharedMemoryWithNativeContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_NO_WAIT_WHILE_PARKED_VTABLE);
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

pub type SharedHeapTestStateWithRawPointerParked = SharedHeapTestBase<StateWithRawPointer, true>;

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_WAIT_WHILE_PARKED_VTABLE);
        Semaphore::destroy(&raw mut (*this).sema_execute_complete);
        Semaphore::destroy(&raw mut (*this).sema_execute_start);
        Semaphore::destroy(&raw mut (*this).sema_ready);
        UniquePtrStateWithRawPointer::destroy::<(), (), ()>(&raw mut (*this).thread);
        TestJSSharedMemoryWithNativeContext::destroy_test_js_shared_memory_with_context(
            this as *mut TestJSSharedMemoryWithNativeContext,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithNativeContext::construct_test_js_shared_memory_with_context(
            this as *mut TestJSSharedMemoryWithNativeContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_WAIT_WHILE_PARKED_VTABLE);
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
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            )),
        );
        if (*this).teardown_callback.is_some() {
            rt::known((*this).teardown_callback)(this);
        }
        (*this).state = std::ptr::null_mut::<State>();
    }

    #[inline]
    pub unsafe fn thread(this: *const Self) -> *mut ConcurrentThread<State> { (*this).thread.get() }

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
pub struct SharedHeapTestBaseVtable<State, const WAIT_WHILE_PARKED: bool> {
    pub destroy: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub delete: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub set_up: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub tear_down: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub test_body: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>),
    pub setup: unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub type SharedHeapTestStateWithHandleUnparkedVtable = SharedHeapTestBaseVtable<StateWithHandle, false>;

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_NO_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleUnparkedVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedVtable {
        destroy: SharedHeapTestStateWithHandleUnparked::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleUnparked::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type SharedHeapTestStateWithHandleParkedVtable = SharedHeapTestBaseVtable<StateWithHandle, true>;

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParkedVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedVtable {
        destroy: SharedHeapTestStateWithHandleParked::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithHandleParked::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type SharedHeapTestStateWithRawPointerUnparkedVtable = SharedHeapTestBaseVtable<StateWithRawPointer, false>;

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_NO_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparkedVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedVtable {
        destroy: SharedHeapTestStateWithRawPointerUnparked::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerUnparked::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type SharedHeapTestStateWithRawPointerParkedVtable = SharedHeapTestBaseVtable<StateWithRawPointer, true>;

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParkedVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedVtable {
        destroy: SharedHeapTestStateWithRawPointerParked::destroy,
        delete: |p0| unsafe {
            SharedHeapTestStateWithRawPointerParked::destroy(p0);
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
    pub scope: OptionalHandleScope,
    pub handle: Handle<FixedArray>,
    pub weak: Global<v8_data::FixedArray>,
}

impl StateWithHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            scope: OptionalHandleScope::new(),
            handle: Handle::<FixedArray>::new(),
            weak: Global::<v8_data::FixedArray>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Global::<v8_data::FixedArray>::destroy(&raw mut (*this).weak);
        OptionalHandleScope::destroy(&raw mut (*this).scope);
    }
}

rt::forward!(StateWithHandle as New: new() -> Self = Self::new);

impl rt::Destroy for StateWithHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateWithHandle) { StateWithHandle::destroy(this) }
}

pub unsafe fn allocate_with_handle<const N: u32, const ALLOCATION: u8>(
    mut isolate: *mut Isolate,
    state: *mut StateWithHandle,
) {
    // Install a handle scope.
    OptionalHandleScope::emplace::<Isolate>(&raw mut (*state).scope, &raw mut isolate);
    // Allocate a fixed array, keep a handle and a weak reference.
    (*state).handle = FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        N,
        AllocationType::from_raw(ALLOCATION),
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
) {
    let thread = SharedHeapTestBase::<StateWithHandle, N>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithHandle, N>::with_setup(
        test,
        Some(|test: *mut SharedHeapTestBase<StateWithHandle, N>| {
            allocate_with_handle::<10, ALLOCATION>(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    test as *const WithIsolateScopeMixin<
                        WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                SharedHeapTestBase::<StateWithHandle, N>::state(test),
            );
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_setup(
        thread,
        Some(|thread: *mut ConcurrentThread<StateWithHandle>| {
            allocate_with_handle::<20, ALLOCATION>(
                ConcurrentThread::<StateWithHandle>::i_client_isolate(thread),
                ConcurrentThread::<StateWithHandle>::state(thread),
            );
        }),
    );
    SharedHeapTestBase::<StateWithHandle, N>::with_execute(
        test,
        Some(|test: *mut SharedHeapTestBase<StateWithHandle, N>| {
            invoke_gc(
                AllocationSpace::from_raw(SPACE),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    test as *const WithIsolateScopeMixin<
                        WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            );
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_execute(
        thread,
        Some(|thread: *mut ConcurrentThread<StateWithHandle>| {
            invoke_gc(AllocationSpace::from_raw(SPACE), ConcurrentThread::<StateWithHandle>::i_client_isolate(thread));
        }),
    );
    SharedHeapTestBase::<StateWithHandle, N>::with_complete(
        test,
        Some(|test: *mut SharedHeapTestBase<StateWithHandle, N>| {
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc"),
                            770,
                            string::to_string_view({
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
        }),
    );
    ConcurrentThread::<StateWithHandle>::with_complete(
        thread,
        Some(|thread: *mut ConcurrentThread<StateWithHandle>| {
            // The handle should keep the fixed array from being reclaimed.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*ConcurrentThread::<StateWithHandle>::state(thread)).weak.base.base.is_empty()
                        ),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc"),
                            775,
                            string::to_string_view({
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
                &raw mut (*ConcurrentThread::<StateWithHandle>::state(thread)).scope.base.base.base.base.base.base,
            ); // Deallocate the handle scope.
            invoke_gc(AllocationSpace::from_raw(SPACE), ConcurrentThread::<StateWithHandle>::i_client_isolate(thread));
        }),
    );
    SharedHeapTestBase::<StateWithHandle, N>::with_teardown(
        test,
        Some(|test: *mut SharedHeapTestBase<StateWithHandle, N>| {
            __optional_destruct_base::<HandleScope>::reset(
                &raw mut (*SharedHeapTestBase::<StateWithHandle, N>::state(test)).scope.base.base.base.base.base.base,
            ); // Deallocate the handle scope.
            invoke_gc(
                AllocationSpace::from_raw(SPACE),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    test as *const WithIsolateScopeMixin<
                        WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            );
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithHandle, N>::interact(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithHandleParked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnOldOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 792)).0, get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest>, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_old_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithHandleParked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnOldYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 792)).0, get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest>, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_old_young_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::SharedOld as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithHandleParked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnSharedOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 792)).0, get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest>, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::SharedOld as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithHandleParked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnSharedYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 792)).0, get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest>, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_young_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::Young as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithHandleParked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnYoungOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 792)).0, get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest>, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_young_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<true, { AllocationType::Young as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithHandleParked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnYoungYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 792)).0, get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 792), UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest>, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_young_young_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::construct(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::destroy(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::construct(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::destroy(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::construct(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::destroy(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::construct(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::destroy(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::construct(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::destroy(this as *mut SharedHeapTestStateWithHandleParked);
    }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::construct(this as *mut SharedHeapTestStateWithHandleParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleParked::destroy(this as *mut SharedHeapTestStateWithHandleParked);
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
    pub base: SharedHeapTestStateWithHandleUnparked,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<false, { AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithHandleUnparked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnOldOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 794)).0, get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest>, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<false, { AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithHandleUnparked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnOldYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 794)).0, get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest>, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_young_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<
            false,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
        >(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnSharedOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 794)).0, get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest>, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<
            false,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
        >(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnSharedYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 794)).0, get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest>, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_young_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<false, { AllocationType::Young as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithHandleUnparked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnYoungOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 794)).0, get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest>, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_handle::<false, { AllocationType::Young as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithHandleUnparked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithHandleUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnYoungYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 794)).0, get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 794), UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest>, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_young_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::construct(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::destroy(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::construct(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::destroy(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::construct(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::destroy(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::construct(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::destroy(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::construct(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::destroy(this as *mut SharedHeapTestStateWithHandleUnparked);
    }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::construct(this as *mut SharedHeapTestStateWithHandleUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithHandleUnparked::destroy(this as *mut SharedHeapTestStateWithHandleUnparked);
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

rt::forward!(StateWithRawPointer as New: new() -> Self = Self::new);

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
        AllocationType::from_raw(ALLOCATION),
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
) {
    if !V8_FLAGS.conservative_stack_scanning.to_bool() {
        return;
    }
    let thread = SharedHeapTestBase::<StateWithRawPointer, N>::thread(test);
    // Install all the callbacks.
    SharedHeapTestBase::<StateWithRawPointer, N>::with_setup(
        test,
        Some(|test: *mut SharedHeapTestBase<StateWithRawPointer, N>| {
            allocate_with_raw_pointer::<10, ALLOCATION>(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    test as *const WithIsolateScopeMixin<
                        WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                SharedHeapTestBase::<StateWithRawPointer, N>::state(test),
            );
        }),
    );
    ConcurrentThread::<StateWithRawPointer>::with_setup(
        thread,
        Some(|thread: *mut ConcurrentThread<StateWithRawPointer>| {
            allocate_with_raw_pointer::<20, ALLOCATION>(
                ConcurrentThread::<StateWithRawPointer>::i_client_isolate(thread),
                ConcurrentThread::<StateWithRawPointer>::state(thread),
            );
        }),
    );
    SharedHeapTestBase::<StateWithRawPointer, N>::with_execute(
        test,
        Some(|test: *mut SharedHeapTestBase<StateWithRawPointer, N>| {
            invoke_gc(
                AllocationSpace::from_raw(SPACE),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    test as *const WithIsolateScopeMixin<
                        WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            );
        }),
    );
    ConcurrentThread::<StateWithRawPointer>::with_execute(
        thread,
        Some(|thread: *mut ConcurrentThread<StateWithRawPointer>| {
            invoke_gc(
                AllocationSpace::from_raw(SPACE),
                ConcurrentThread::<StateWithRawPointer>::i_client_isolate(thread),
            );
        }),
    );
    SharedHeapTestBase::<StateWithRawPointer, N>::with_complete(
        test,
        Some(|test: *mut SharedHeapTestBase<StateWithRawPointer, N>| {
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc"),
                            850,
                            string::to_string_view({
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
        }),
    );
    ConcurrentThread::<StateWithRawPointer>::with_complete(
        thread,
        Some(|thread: *mut ConcurrentThread<StateWithRawPointer>| {
            // With conservative stack scanning, the raw pointer should keep the fixed
            // array from being reclaimed.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*ConcurrentThread::<StateWithRawPointer>::state(thread)).weak.base.base.is_empty()
                        ),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc"),
                            856,
                            string::to_string_view({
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
                AllocationSpace::from_raw(SPACE),
                ConcurrentThread::<StateWithRawPointer>::i_client_isolate(thread),
            );
        }),
    );
    SharedHeapTestBase::<StateWithRawPointer, N>::with_teardown(
        test,
        Some(|test: *mut SharedHeapTestBase<StateWithRawPointer, N>| {
            invoke_gc(
                AllocationSpace::from_raw(SPACE),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    test as *const WithIsolateScopeMixin<
                        WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            );
        }),
    );
    // Perform the test.
    SharedHeapTestBase::<StateWithRawPointer, N>::interact(test);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<true, { AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithRawPointerParked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnOldOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 870)).0, get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest>, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<true, { AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithRawPointerParked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnOldYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 870)).0, get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest>, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_young_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            true,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
        >(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnSharedOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 870)).0, get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest>, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            true,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
        >(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnSharedYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 870)).0, get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest>, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_young_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            true,
            { AllocationType::Young as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
        >(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnYoungOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 870)).0, get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest>, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            true,
            { AllocationType::Young as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
        >(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerParked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnYoungYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 870)).0, get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 870), UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest>, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_young_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::construct(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::destroy(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::construct(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::destroy(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::construct(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::destroy(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::construct(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::destroy(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::construct(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::destroy(this as *mut SharedHeapTestStateWithRawPointerParked);
    }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::construct(this as *mut SharedHeapTestStateWithRawPointerParked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerParked::destroy(this as *mut SharedHeapTestStateWithRawPointerParked);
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
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<false, { AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithRawPointerUnparked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnOldOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 872)).0, get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest>, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<false, { AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }>(
            this as *mut SharedHeapTestStateWithRawPointerUnparked,
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnOldYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 872)).0, get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest>, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_young_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            false,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
        >(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnSharedOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 872)).0, get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest>, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            false,
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
        >(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnSharedYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 872)).0, get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest>, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_young_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            false,
            { AllocationType::Young as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
        >(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnYoungOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 872)).0, get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest>, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_old_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(this: *mut Self) {
        to_each_their_own_with_raw_pointer::<
            false,
            { AllocationType::Young as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
        >(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTestStateWithRawPointerUnparked".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ToEachTheirOwnYoungYoung".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 872)).0, get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 872), UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest>, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_young_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::destroy(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::destroy(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::destroy(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::destroy(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::destroy(this as *mut SharedHeapTestStateWithRawPointerUnparked);
    }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(this as *mut SharedHeapTestStateWithRawPointerUnparked);
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedHeapTestStateWithRawPointerUnparked::destroy(this as *mut SharedHeapTestStateWithRawPointerUnparked);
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const UpdateExternalMemoryWorkerThreadVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }
}

rt::forward!(UpdateExternalMemoryWorkerThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl UpdateExternalMemoryWorkerThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self, sema_done: *mut ParkingSemaphore) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"UpdateExternalMemoryWorkerThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(UPDATE_EXTERNAL_MEMORY_WORKER_THREAD_VTABLE);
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
            let shared_heap = Isolate::heap_mut(Isolate::shared_space_isolate(i_client));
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
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestUpdateExternalMemoryWorkerIsolateTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(sema_done = ParkingSemaphore::construct(0));
        rt::scoped!(unique_ptr<UpdateExternalMemoryWorkerThread, default_delete<UpdateExternalMemoryWorkerThread>>, thread = make_unique_0_update_external_memory_worker_thread(sema_done));
        check!(Thread::start(&raw mut (*thread.arrow()).base.base.base), c"thread->Start()");
        let local_isolate = Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >,
        ));
        ParkingSemaphore::parked_wait_local_isolate(sema_done, local_isolate);
        ParkingThread::parked_join_local_isolate(thread.arrow() as *mut ParkingThread, local_isolate);
    }
}

pub static SHARED_HEAP_TEST_UPDATE_EXTERNAL_MEMORY_WORKER_ISOLATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_update_external_memory_worker_isolate_test_test_info() {
    *SHARED_HEAP_TEST_UPDATE_EXTERNAL_MEMORY_WORKER_ISOLATE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"UpdateExternalMemoryWorkerIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                908,
            ))
            .0,
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                908,
            ),
            SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(),
                908,
            ),
            UniquePtrSharedHeapTestUpdateExternalMemoryWorkerIsolateTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SharedHeapTestUpdateExternalMemoryWorkerIsolateTest>,
                    UniquePtrSharedHeapTestUpdateExternalMemoryWorkerIsolateTest,
                >(TestFactoryImpl::<
                    SharedHeapTestUpdateExternalMemoryWorkerIsolateTest,
                >::new_shared_heap_test_update_external_memory_worker_isolate_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SharedHeapTestUpdateExternalMemoryWorkerIsolateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_UPDATE_EXTERNAL_MEMORY_WORKER_ISOLATE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >,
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
            Isolate::heap_mut(isolate),
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        // Setup client isolate and run the write barrier.
        let raw_source = source.deref();
        let raw_value = value.deref();
        setup_client_isolate_and_run_callback(
            move |client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate| {
                let _scope_2 = rt::scoped(HandleScope::new(i_client_isolate));
                // Perform a raw store. The write barrier will be triggered manually.
                let slot = <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<
                    CompressedObjectSlot,
                    MainCage,
                >(raw_source.arrow() as *const TaggedArrayBase<FixedArray, Object>, 0);
                slot.store(TaggedObject::from_tagged_impl(raw_value.base.base));
                // Assert that object and value are still unmarked before the write barrier.
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*Heap::marking_state(Isolate::heap_mut(i_client_isolate)))
                                    .base
                                    .is_unmarked(raw_value.base)
                            ),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc"),
                                945,
                                string::to_string_view({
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
                                (*Heap::marking_state(Isolate::heap_mut(i_client_isolate)))
                                    .base
                                    .is_unmarked(raw_source.base)
                            ),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc"),
                                947,
                                string::to_string_view({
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
                    Isolate::heap_mut(i_client_isolate),
                    raw_source.base,
                    slot,
                    slot.base.add(1),
                );
                // The range write barrier should unconditionally mark the value.
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*Heap::marking_state(Isolate::heap_mut(i_client_isolate)))
                                    .base
                                    .is_marked(raw_value.base)
                            ),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc"),
                                954,
                                string::to_string_view({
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
            },
        );
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::invoke_major_gc(this as *mut WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>, isolate);
    }
}

pub static SHARED_HEAP_TEST_WRITE_BARRIER_FOR_RANGE_SHARED_HEAP_MARKING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_write_barrier_for_range_shared_heap_marking_test_test_info() {
    *SHARED_HEAP_TEST_WRITE_BARRIER_FOR_RANGE_SHARED_HEAP_MARKING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierForRange_SharedHeapMarking".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 919)).0, get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 919), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 919), UniquePtrSharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest>, UniquePtrSharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest>(TestFactoryImpl::<SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest>::new_shared_heap_test_write_barrier_for_range_shared_heap_marking_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_WRITE_BARRIER_FOR_RANGE_SHARED_HEAP_MARKING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const PrepareSharedCanonicalTypeThreadVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }
}

rt::forward!(PrepareSharedCanonicalTypeThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PrepareSharedCanonicalTypeThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self, sema_mutex_held: *mut Semaphore, sema_done: *mut Semaphore) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"PrepareSharedCanonicalTypeThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = rt::table!(PREPARE_SHARED_CANONICAL_TYPE_THREAD_VTABLE);
        (*this).sema_mutex_held = sema_mutex_held;
        (*this).sema_done = sema_done;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        setup_client_isolate_and_run_callback(
            move |client_isolate: *mut v8_isolate::Isolate, i_client_isolate: *mut Isolate| {
                let _scope = rt::scoped(HandleScope::new(i_client_isolate));
                // Only start once the main thread holds the mutex, so that this call
                // is guaranteed to block on it.
                Semaphore::wait((*this).sema_mutex_held);
                TypeCanonicalizer::prepare_for_canonical_type_id(
                    i_client_isolate,
                    CanonicalTypeIndex { base: TypeIndex { index: BLOCKING_TYPE_INDEX } },
                    SharedFlag::new(true),
                );
                Semaphore::signal((*this).sema_done);
            },
        );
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
        (*this).base.vptr = rt::table!(DEADLOCK_WATCHDOG_THREAD_VTABLE);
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
    pub base: TestJSSharedMemoryWithIsolate,
}

impl SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >,
        );
        check!(Isolate::is_shared_space_isolate(isolate), c"isolate->is_shared_space_isolate()");
        let local_isolate = Isolate::main_thread_local_isolate(isolate);
        // Grow the shared rtts array once, so that the background thread's request
        // for a larger index gets past the fast path and has to take the mutex.
        TypeCanonicalizer::prepare_for_canonical_type_id(
            isolate,
            CanonicalTypeIndex { base: TypeIndex { index: PREPARED_TYPE_INDEX } },
            SharedFlag::new(true),
        );
        rt::object!(sema_mutex_held = Semaphore::construct(0));
        rt::object!(sema_done = Semaphore::construct(0));
        rt::scoped!(unique_ptr<PrepareSharedCanonicalTypeThread, default_delete<PrepareSharedCanonicalTypeThread>>, blocker = make_unique_0_prepare_shared_canonical_type_thread(sema_mutex_held, sema_done));
        check!(Thread::start(&raw mut (*blocker.arrow()).base.base.base), c"blocker->Start()");
        rt::object!(watchdog = DeadlockWatchdogThread::construct(sema_done));
        check!(Thread::start(watchdog as *mut Thread), c"watchdog.Start()");
        {
            let _lock = rt::scoped(MutexGuard::new(Isolate::wasm_shared_canonical_types_mutex(isolate)));
            Semaphore::signal(sema_mutex_held);
            // There is no way to observe that the other thread is blocked inside
            // base::Mutex::Lock, so give it a moment to get there. Losing this race
            // makes the test pass spuriously, never fail spuriously.
            OS::sleep(TimeDelta::from_milliseconds(200));
            // Waits for a global safepoint, which the blocked isolate cannot reach.
            Heap::collect_garbage_shared(
                Isolate::heap_mut(isolate),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SharedCanonicalTypesMutexIsSafepointAware".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1024)).0, get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 1024), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 1024), UniquePtrSharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest>, UniquePtrSharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest>(TestFactoryImpl::<SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest>::new_shared_heap_test_shared_canonical_types_mutex_is_safepoint_aware_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SHARED_HEAP_TEST_SHARED_CANONICAL_TYPES_MUTEX_IS_SAFEPOINT_AWARE_TEST_VTABLE);
        // Regression test for b/538572369: wasm_shared_canonical_types_mutex is held
        // across shared-heap allocations in prepare_for_canonical_type_id and
        // create_map_for_type, so it has to be acquired in a parked state. A client
        // isolate blocked on it without parking never reaches the safepoint that a
        // concurrent shared GC waits for, and both threads hang.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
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
        (*this).base.vptr = rt::table!(WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE);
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >,
}

impl SharedHeapEmptyTestFlagImplicationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_flag_value(V8_FLAGS.empty_shared_heap),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc"),
                        1074,
                        string::to_string_view({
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
                    assertion_result: AssertionResult::from_bool_flag_value(V8_FLAGS.shared_heap),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc"),
                        1075,
                        string::to_string_view({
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
                    assertion_result: AssertionResult::from_bool_flag_value_2(FlagValues::SHARED_STRING_TABLE),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc"),
                        1076,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FlagImplications".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1073)).0, get_type_id_shared_heap_empty_test_platform(), SuiteApiResolverSharedHeapEmptyTestPlatform::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 1073), SuiteApiResolverSharedHeapEmptyTestPlatform::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 1073), UniquePtrSharedHeapEmptyTestFlagImplicationsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapEmptyTestFlagImplicationsTest>, UniquePtrSharedHeapEmptyTestFlagImplicationsTest>(TestFactoryImpl::<SharedHeapEmptyTestFlagImplicationsTest>::new_shared_heap_empty_test_flag_implications_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapEmptyTestFlagImplicationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::construct_shared_heap_empty_test_platform(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            >,
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_EMPTY_TEST_FLAG_IMPLICATIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::destroy_shared_heap_empty_test_platform(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
                >,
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >,
}

impl SharedHeapEmptyTestEmptySharedHeapPassesTest {
    pub unsafe fn test_body(this: *mut Self) {
        FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(WithIsolateScopeMixin::<
                WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            )) as *mut FactoryBase<Factory>,
            10,
            AllocationType::Young,
            AllocationHint::new(),
        );
        FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(WithIsolateScopeMixin::<
                WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            )) as *mut FactoryBase<Factory>,
            10,
            AllocationType::Old,
            AllocationHint::new(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>::invoke_major_gc(this as *mut WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>, WithIsolateScopeMixin::<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>));
    }
}

pub static SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_PASSES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_empty_test_empty_shared_heap_passes_test_test_info() {
    *SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_PASSES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EmptySharedHeapPasses".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1079)).0, get_type_id_shared_heap_empty_test_platform(), SuiteApiResolverSharedHeapEmptyTestPlatform::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 1079), SuiteApiResolverSharedHeapEmptyTestPlatform::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 1079), UniquePtrSharedHeapEmptyTestEmptySharedHeapPassesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapEmptyTestEmptySharedHeapPassesTest>, UniquePtrSharedHeapEmptyTestEmptySharedHeapPassesTest>(TestFactoryImpl::<SharedHeapEmptyTestEmptySharedHeapPassesTest>::new_shared_heap_empty_test_empty_shared_heap_passes_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapEmptyTestEmptySharedHeapPassesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::construct_shared_heap_empty_test_platform(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            >,
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_PASSES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::destroy_shared_heap_empty_test_platform(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
                >,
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >,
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
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                    Isolate::factory(WithIsolateScopeMixin::<
                                        WithIsolateMixin<
                                            SharedHeapEmptyTestPlatform,
                                            { CountersMode::NoCounters as u32 },
                                        >,
                                    >::i_isolate(
                                        this as *const WithIsolateScopeMixin<
                                            WithIsolateMixin<
                                                SharedHeapEmptyTestPlatform,
                                                { CountersMode::NoCounters as u32 },
                                            >,
                                        >,
                                    )) as *mut FactoryBase<Factory>,
                                    10,
                                    AllocationType::SharedOld,
                                    AllocationHint::new(),
                                );
                                WithIsolateScopeMixin::<
                                    WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
                                >::invoke_major_gc(
                                    this as *mut WithIsolateScopeMixin<
                                        WithIsolateMixin<
                                            SharedHeapEmptyTestPlatform,
                                            { CountersMode::NoCounters as u32 },
                                        >,
                                    >,
                                    WithIsolateScopeMixin::<
                                        WithIsolateMixin<
                                            SharedHeapEmptyTestPlatform,
                                            { CountersMode::NoCounters as u32 },
                                        >,
                                    >::i_isolate(
                                        this as *const WithIsolateScopeMixin<
                                            WithIsolateMixin<
                                                SharedHeapEmptyTestPlatform,
                                                { CountersMode::NoCounters as u32 },
                                            >,
                                        >,
                                    ),
                                );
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SharedHeapEmptyTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EmptySharedHeapCrashes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1085)).0, get_type_id_shared_heap_empty_test_platform(), SuiteApiResolverSharedHeapEmptyTestPlatform::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 1085), SuiteApiResolverSharedHeapEmptyTestPlatform::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".as_ptr(), 1085), UniquePtrSharedHeapEmptyTestEmptySharedHeapCrashesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SharedHeapEmptyTestEmptySharedHeapCrashesTest>, UniquePtrSharedHeapEmptyTestEmptySharedHeapCrashesTest>(TestFactoryImpl::<SharedHeapEmptyTestEmptySharedHeapCrashesTest>::new_shared_heap_empty_test_empty_shared_heap_crashes_test())).0) as *mut TestFactoryBase)
    };
}

impl SharedHeapEmptyTestEmptySharedHeapCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::construct_shared_heap_empty_test_platform(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            >,
        );
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_CRASHES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::destroy_shared_heap_empty_test_platform(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
                >,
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

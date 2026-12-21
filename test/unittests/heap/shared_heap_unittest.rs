// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/shared-heap-unittest.cc

use std::ptr;
use crate::instance_types;
use crate::include::{v8_data, v8_isolate};
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::GB;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_persistent_handle::Global;
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    ConstructWithWaitWhileParked, UniquePtrSharedHeapEmptyTestEmptySharedHeapCrashesTest,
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
    UniquePtrSharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest, allocator, default_delete, make_unique,
    make_unique_bool, unique_ptr,
};
use crate::lib::optional::{OptionalHandleScope, OptionalIsolateWrapper};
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
use crate::src::base::logging::{check, check_eq, fatal, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE,
};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::GCFlag;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, SetCurrentLocalHeapScope};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::parked_scope::{ParkedScope, ParkingSemaphore, ParkingThread};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TrustedFixedArray};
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
    make_unique_prepare_shared_canonical_type_thread, make_unique_shared_fixed_array_allocation_thread,
    make_unique_shared_large_old_space_allocation_thread, make_unique_shared_map_space_allocation_thread,
    make_unique_shared_old_space_allocation_thread, make_unique_shared_trusted_large_object_space_allocation_thread,
    make_unique_shared_trusted_space_allocation_thread, make_unique_trusted_to_shared_trusted_pointer_on_client,
    make_unique_update_external_memory_worker_thread,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_gc_epoch;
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
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_false_2, expect_ge_3,
    expect_true, expect_true_2, expect_true_5,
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
    CodeLocation, SuiteApiResolver, SuiteApiResolverSharedHeapEmptyTestPlatform, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapNoClientsTest {
    pub base: TestJSSharedMemoryWithPlatform,
    pub shared_space_isolate: Ptr<Isolate>,
    pub shared_space_isolate_wrapper: OptionalIsolateWrapper,
}

rt::derives!(SharedHeapNoClientsTest, base: TestJSSharedMemoryWithPlatform);

impl SharedHeapNoClientsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithPlatform::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_HEAP_NO_CLIENTS_TEST_VTABLE));
        self.m().shared_space_isolate_wrapper = OptionalIsolateWrapper::new();
        self.shared_space_isolate_wrapper
            .emplace_with_arg_2::<CountersMode, CountersMode>(Ptr::to(&mut CountersMode::NoCounters));
        self.m().shared_space_isolate = self.shared_space_isolate_wrapper.arrow_mut_2().i_isolate();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_HEAP_NO_CLIENTS_TEST_VTABLE));
        self.m().shared_space_isolate = Ptr::null();
        self.shared_space_isolate_wrapper.destroy();
        TestJSSharedMemoryWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn i_shared_space_isolate(&self) -> Ptr<Isolate> { self.shared_space_isolate }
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
        type_info: ptr::null(),
        slots: SharedHeapNoClientsTestVtable {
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

pub const DEFAULT_NUM_ITERATIONS: i32 = 2000;

pub unsafe fn setup_client_isolate_and_run_callback(callback: impl Fn(Ptr<v8_isolate::Isolate>, Ptr<Isolate>) + Copy) {
    rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, false));
    let client_isolate = isolate_wrapper.isolate();
    let i_client_isolate = client_isolate.cast::<Isolate>();
    let _isolate_scope = rt::scoped(IsolateScope::new(client_isolate));
    callback(client_isolate, i_client_isolate);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedOldSpaceAllocationThread {
    pub base: ParkingThread,
}

rt::derives!(SharedOldSpaceAllocationThread, base: ParkingThread);

impl SharedOldSpaceAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<SharedOldSpaceAllocationThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"SharedOldSpaceAllocationThread".p(), 0)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_OLD_SPACE_ALLOCATION_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self) {
        setup_client_isolate_and_run_callback(
            |client_isolate: Ptr<v8_isolate::Isolate>, i_client_isolate: Ptr<Isolate>| {
                let _scope = rt::scoped(HandleScope::new(i_client_isolate));
                for _ in 0..DEFAULT_NUM_ITERATIONS {
                    i_client_isolate.factory().new_fixed_array(10, AllocationType::SharedOld, AllocationHint::new());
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
        type_info: ptr::null(),
        slots: SharedOldSpaceAllocationThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedOldSpaceTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestConcurrentAllocationInSharedOldSpaceTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestConcurrentAllocationInSharedOldSpaceTest {
    pub unsafe fn test_body(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self).main_thread_local_isolate().execute_main_thread_while_parked(SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure { _empty: 0 });
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationInSharedOldSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 91)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 91), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 91), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestConcurrentAllocationInSharedOldSpaceTest>(TestFactoryImpl::<SharedHeapTestConcurrentAllocationInSharedOldSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_old_space_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) {
        rt::scoped!(VectorSharedOldSpaceAllocationThread, threads = VectorSharedOldSpaceAllocationThread::new());
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>, thread = make_unique_shared_old_space_allocation_thread());
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        ParkingThread::parked_join_all_shared_old_space_allocation_thread(parked, threads.p());
    }
}

impl SharedHeapTestConcurrentAllocationInSharedOldSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_OLD_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestConcurrentAllocationInSharedOldSpaceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest {
    pub base: WithHeapInternals<TestJSSharedMemoryWithIsolate>,
}

rt::derives!(SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest, base: WithHeapInternals<TestJSSharedMemoryWithIsolate>);

impl SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest {
    pub unsafe fn test_body(&self) {
        check!(
            WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)
            .is_shared_space_isolate(),
            c"i_isolate()->is_shared_space_isolate()"
        );
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        WithHeapInternals::<TestJSSharedMemoryWithIsolate>::simulate_full_space(
            self.heap().shared_trusted_space().cast(),
        );
        self.set_force_gc_on_next_allocation(true);
        let initial_gc_count = self.heap().gc_count();
        let array = <DirectHandle<TrustedByteArray>>::from_handle(
            WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)
            .factory()
            .new_trusted_byte_array(16, AllocationType::SharedTrusted),
        );
        let _cmp = matches!(
            MemoryChunk::from_heap_object(array.deref()).metadata().owner().identity(),
            AllocationSpace::SHARED_TRUSTED_SPACE
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"MemoryChunk::FromHeapObject(*array)->Metadata()->owner()->identity() == SHARED_TRUSTED_SPACE"
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_gc_epoch(c"heap()->gc_count()".p(), c"initial_gc_count".p(), Ptr::to(&mut self.heap().gc_count()), initial_gc_count.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/shared-heap-unittest.cc".p(),
                    120,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SHARED_HEAP_TEST_WITH_INTERNALS_ALLOCATION_GC_IN_SHARED_TRUSTED_SPACE_ON_MAIN_ISOLATE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_with_internals_allocation_gc_in_shared_trusted_space_on_main_isolate_test_test_info()
 {
    *SHARED_HEAP_TEST_WITH_INTERNALS_ALLOCATION_GC_IN_SHARED_TRUSTED_SPACE_ON_MAIN_ISOLATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestWithInternals".p(), rt::zeroed!(allocator<i8>))).0), c"AllocationGCInSharedTrustedSpaceOnMainIsolate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 108)).0), get_type_id_test_js_shared_memory_with_isolate_with_heap_internals(), SuiteApiResolver::<WithHeapInternals<TestJSSharedMemoryWithIsolate>>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 108), SuiteApiResolver::<WithHeapInternals<TestJSSharedMemoryWithIsolate>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 108), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest>(TestFactoryImpl::<SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest>::new_shared_heap_test_with_internals_allocation_gc_in_shared_trusted_space_on_main_isolate_test())).0).release().cast())
    };
}

impl SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithHeapInternals::<TestJSSharedMemoryWithIsolate>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_WITH_INTERNALS_ALLOCATION_GC_IN_SHARED_TRUSTED_SPACE_ON_MAIN_ISOLATE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WithHeapInternals::<TestJSSharedMemoryWithIsolate>::destroy(self); }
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
        type_info: ptr::null(),
        slots: SharedHeapTestWithInternalsAllocationGCInSharedTrustedSpaceOnMainIsolateTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpaceAllocationThread {
    pub base: ParkingThread,
}

rt::derives!(SharedTrustedSpaceAllocationThread, base: ParkingThread);

impl SharedTrustedSpaceAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<SharedTrustedSpaceAllocationThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"SharedTrustedSpaceAllocationThread".p(), 0)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_TRUSTED_SPACE_ALLOCATION_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self) {
        let num_iterations: i32 = 2000;
        setup_client_isolate_and_run_callback(
            move |client_isolate: Ptr<v8_isolate::Isolate>, i_client_isolate: Ptr<Isolate>| {
                let _scope = rt::scoped(HandleScope::new(i_client_isolate));
                for _ in 0..num_iterations {
                    i_client_isolate.factory().new_trusted_byte_array(10, AllocationType::SharedTrusted);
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
    type_info: ptr::null(),
    slots: SharedTrustedSpaceAllocationThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest {
    pub unsafe fn test_body(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self).main_thread_local_isolate().execute_main_thread_while_parked(SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure { _empty: 0 });
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_SPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_trusted_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationInSharedTrustedSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 151)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 151), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest>(TestFactoryImpl::<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_trusted_space_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) {
        rt::scoped!(
            VectorSharedTrustedSpaceAllocationThread,
            threads = VectorSharedTrustedSpaceAllocationThread::new()
        );
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>, thread = make_unique_shared_trusted_space_allocation_thread());
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        ParkingThread::parked_join_all_shared_trusted_space_allocation_thread(parked, threads.p());
    }
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeOldSpaceAllocationThread {
    pub base: ParkingThread,
}

rt::derives!(SharedLargeOldSpaceAllocationThread, base: ParkingThread);

impl SharedLargeOldSpaceAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<SharedLargeOldSpaceAllocationThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"SharedOldSpaceAllocationThread".p(), 0)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_LARGE_OLD_SPACE_ALLOCATION_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self) {
        setup_client_isolate_and_run_callback(
            |client_isolate: Ptr<v8_isolate::Isolate>, i_client_isolate: Ptr<Isolate>| {
                let _scope = rt::scoped(HandleScope::new(i_client_isolate));
                let num_iterations: i32 = 50;
                for _ in 0..num_iterations {
                    let _inner_scope = rt::scoped(HandleScope::new(i_client_isolate));
                    let fixed_array =
                        <DirectHandle<FixedArray>>::from_handle(i_client_isolate.factory().new_fixed_array(
                            (MAX_REGULAR_HEAP_OBJECT_SIZE / TAGGED_SIZE) as u32,
                            AllocationType::SharedOld,
                            AllocationHint::new(),
                        ));
                    check!(
                        BasePage::from_heap_object_isolate(i_client_isolate, fixed_array.deref().base).is_large(),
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
    type_info: ptr::null(),
    slots: SharedLargeOldSpaceAllocationThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest {
    pub unsafe fn test_body(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self).main_thread_local_isolate().execute_main_thread_while_parked(SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure { _empty: 0 });
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_LARGE_OLD_SPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_large_old_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_LARGE_OLD_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationInSharedLargeOldSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 200)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 200), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 200), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest>(TestFactoryImpl::<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_large_old_space_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) {
        rt::scoped!(
            VectorSharedLargeOldSpaceAllocationThread,
            threads = VectorSharedLargeOldSpaceAllocationThread::new()
        );
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>, thread = make_unique_shared_large_old_space_allocation_thread());
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        ParkingThread::parked_join_all_shared_large_old_space_allocation_thread(parked, threads.p());
    }
}

impl SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_LARGE_OLD_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpaceAllocationThread {
    pub base: ParkingThread,
}

rt::derives!(SharedTrustedLargeObjectSpaceAllocationThread, base: ParkingThread);

impl SharedTrustedLargeObjectSpaceAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<SharedTrustedLargeObjectSpaceAllocationThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"SharedTrustedLargeObjectSpaceAllocationThread".p(), 0)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_TRUSTED_LARGE_OBJECT_SPACE_ALLOCATION_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self) {
        setup_client_isolate_and_run_callback(
            |client_isolate: Ptr<v8_isolate::Isolate>, i_client_isolate: Ptr<Isolate>| {
                let _scope = rt::scoped(HandleScope::new(i_client_isolate));
                let num_iterations: i32 = 50;
                for _ in 0..num_iterations {
                    let _inner_scope = rt::scoped(HandleScope::new(i_client_isolate));
                    let fixed_array = <DirectHandle<TrustedByteArray>>::from_handle(
                        i_client_isolate
                            .factory()
                            .new_trusted_byte_array(MAX_REGULAR_HEAP_OBJECT_SIZE as u32, AllocationType::SharedTrusted),
                    );
                    check!(
                        BasePage::from_heap_object_isolate(i_client_isolate, fixed_array.deref().base).is_large(),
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
    type_info: ptr::null(),
    slots: SharedTrustedLargeObjectSpaceAllocationThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest {
    pub unsafe fn test_body(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self).main_thread_local_isolate().execute_main_thread_while_parked(SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure { _empty: 0 });
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_LARGE_OBJECT_SPACE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_trusted_large_object_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_LARGE_OBJECT_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationInSharedTrustedLargeObjectSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 249)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 249), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 249), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest>(TestFactoryImpl::<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_trusted_large_object_space_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) {
        rt::scoped!(
            VectorSharedTrustedLargeObjectSpaceAllocationThread,
            threads = VectorSharedTrustedLargeObjectSpaceAllocationThread::new()
        );
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<SharedTrustedLargeObjectSpaceAllocationThread, default_delete<SharedTrustedLargeObjectSpaceAllocationThread>>, thread = make_unique_shared_trusted_large_object_space_allocation_thread());
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        ParkingThread::parked_join_all_shared_trusted_large_object_space_allocation_thread(parked, threads.p());
    }
}

impl SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_TRUSTED_LARGE_OBJECT_SPACE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestTrustedToSharedTrustedPointerTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestTrustedToSharedTrustedPointerTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestTrustedToSharedTrustedPointerTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let factory = isolate.factory();
        let constant_pool =
            <DirectHandle<TrustedFixedArray>>::from_handle(factory.new_trusted_fixed_array(0, AllocationType::Trusted));
        let handler_table = <DirectHandle<TrustedByteArray>>::from_handle(
            factory.new_trusted_byte_array(3, AllocationType::SharedTrusted),
        );
        let _cmp = matches!(
            MemoryChunk::from_heap_object(handler_table.deref()).metadata().owner().identity(),
            AllocationSpace::SHARED_TRUSTED_SPACE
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
        let bc = factory.new_bytecode_array::<Isolate>(
            raw_bytes_size,
            RAW_BYTES.p().cast(),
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
            IsolateForSandbox::from_isolate(WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)),
            bc,
        );
        let _cmp = matches!(
            MemoryChunk::from_heap_object(bc.deref()).metadata().owner().identity(),
            AllocationSpace::TRUSTED_SPACE
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"MemoryChunk::FromHeapObject(*bc)->Metadata()->owner()->identity() == TRUSTED_SPACE"
        );
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::invoke_major_gc(self, isolate);
    }
}

pub static SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_trusted_to_shared_trusted_pointer_test_test_info() {
    *SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TrustedToSharedTrustedPointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 268)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 268), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 268), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestTrustedToSharedTrustedPointerTest>(TestFactoryImpl::<SharedHeapTestTrustedToSharedTrustedPointerTest>::new_shared_heap_test_trusted_to_shared_trusted_pointer_test())).0).release().cast())
    };
}

/// Use random bytes here since we don't ever run the bytecode.
pub static RAW_BYTES: rt::Const<[u8; 4]> = rt::Const::new([1, 2, 3, 4]);

impl SharedHeapTestTrustedToSharedTrustedPointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestTrustedToSharedTrustedPointerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedToSharedTrustedPointerOnClient {
    pub base: ParkingThread,
    pub sema_ready: Ptr<ParkingSemaphore>,
    pub sema_done: Ptr<ParkingSemaphore>,
}

rt::derives!(TrustedToSharedTrustedPointerOnClient, base: ParkingThread);

impl TrustedToSharedTrustedPointerOnClient {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<TrustedToSharedTrustedPointerOnClientVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, sem_ready: Ptr<ParkingSemaphore>, sema_done: Ptr<ParkingSemaphore>) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"TrustedToSharedTrustedPointerOnClient".p(), 0)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_VTABLE));
        self.m().sema_ready = sem_ready;
        self.m().sema_done = sema_done;
    }

    #[inline]
    pub unsafe fn run(&self) {
        setup_client_isolate_and_run_callback(
            move |client_isolate: Ptr<v8_isolate::Isolate>, i_client_isolate: Ptr<Isolate>| {
                let factory = i_client_isolate.factory();
                let _scope = rt::scoped(HandleScope::new(i_client_isolate));
                let keep_alive_bc: DirectHandle<BytecodeArray> = {
                    rt::scoped!(HandleScope, nested_scope = HandleScope::new(i_client_isolate));
                    let constant_pool = <DirectHandle<TrustedFixedArray>>::from_handle(
                        factory.new_trusted_fixed_array(0, AllocationType::Trusted),
                    );
                    let handler_table = <DirectHandle<TrustedByteArray>>::from_handle(
                        factory.new_trusted_byte_array(3, AllocationType::SharedTrusted),
                    );
                    let _cmp = matches!(
                        MemoryChunk::from_heap_object(handler_table.deref()).metadata().owner().identity(),
                        AllocationSpace::SHARED_TRUSTED_SPACE
                    );
                    rt::check!(_cmp, v8_fatal, c"MemoryChunk::FromHeapObject(*handler_table) ->Metadata() ->owner() ->identity() == SHARED_TRUSTED_SPACE");
                    // Use random bytes here since we don't ever run the bytecode.
                    let raw_bytes_size = rt::len(RUN_RAW_BYTES.p()) as i32;
                    let frame_size: i32 = 32;
                    let parameter_count: u16 = 2;
                    let max_arguments: u16 = 0;
                    let bc = factory.new_bytecode_array::<Isolate>(
                        raw_bytes_size,
                        RUN_RAW_BYTES.p().cast(),
                        frame_size,
                        parameter_count,
                        max_arguments,
                        constant_pool,
                        handler_table,
                    );
                    <DirectHandle<BytecodeArray>>::from_handle(nested_scope.close_and_escape(bc))
                };
                self.sema_ready.signal();
                self.sema_done.parked_wait_local_isolate(i_client_isolate.main_thread_local_isolate());
                let handler_table = keep_alive_bc.handler_table();
                check!(is_trusted_byte_array_heap_object(handler_table.base), c"IsTrustedByteArray(handler_table)");
                check_eq!(
                    *Ptr::to(&mut handler_table.length()).value_move(),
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
    type_info: ptr::null(),
    slots: TrustedToSharedTrustedPointerOnClientVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestTrustedToSharedTrustedPointerOnClientTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestTrustedToSharedTrustedPointerOnClientTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestTrustedToSharedTrustedPointerOnClientTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            VectorTrustedToSharedTrustedPointerOnClient,
            threads = VectorTrustedToSharedTrustedPointerOnClient::new()
        );
        let threads_2: i32 = 4;
        rt::object!(sema_ready = ParkingSemaphore::construct(0));
        rt::object!(sema_done = ParkingSemaphore::construct(0));
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>, thread = make_unique_trusted_to_shared_trusted_pointer_on_client(sema_ready, sema_done));
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        let local_isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .main_thread_local_isolate();
        for _ in 0..threads_2 {
            sema_ready.parked_wait_local_isolate(local_isolate);
        }
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::invoke_major_gc(self, WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self));
        for _ in 0..threads_2 {
            sema_done.signal();
        }
        ParkingThread::parked_join_all_local_isolate(local_isolate, threads.p());
    }
}

pub static SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_trusted_to_shared_trusted_pointer_on_client_test_test_info() {
    *SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TrustedToSharedTrustedPointerOnClient".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 364)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 364), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 364), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestTrustedToSharedTrustedPointerOnClientTest>(TestFactoryImpl::<SharedHeapTestTrustedToSharedTrustedPointerOnClientTest>::new_shared_heap_test_trusted_to_shared_trusted_pointer_on_client_test())).0).release().cast())
    };
}

impl SharedHeapTestTrustedToSharedTrustedPointerOnClientTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_TRUSTED_TO_SHARED_TRUSTED_POINTER_ON_CLIENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestTrustedToSharedTrustedPointerOnClientTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMapSpaceAllocationThread {
    pub base: ParkingThread,
}

rt::derives!(SharedMapSpaceAllocationThread, base: ParkingThread);

impl SharedMapSpaceAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<SharedMapSpaceAllocationThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"SharedMapSpaceAllocationThread".p(), 0)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_MAP_SPACE_ALLOCATION_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self) {
        setup_client_isolate_and_run_callback(
            |client_isolate: Ptr<v8_isolate::Isolate>, i_client_isolate: Ptr<Isolate>| {
                let _scope = rt::scoped(HandleScope::new(i_client_isolate));
                for _ in 0..DEFAULT_NUM_ITERATIONS {
                    i_client_isolate.factory().new_contextless_map(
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
        type_info: ptr::null(),
        slots: SharedMapSpaceAllocationThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedMapSpaceTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestConcurrentAllocationInSharedMapSpaceTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestConcurrentAllocationInSharedMapSpaceTest {
    pub unsafe fn test_body(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self).main_thread_local_isolate().execute_main_thread_while_parked(SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure { _empty: 0 });
    }
}

pub static SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_MAP_SPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_concurrent_allocation_in_shared_map_space_test_test_info() {
    *SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_MAP_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationInSharedMapSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 419)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 419), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 419), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestConcurrentAllocationInSharedMapSpaceTest>(TestFactoryImpl::<SharedHeapTestConcurrentAllocationInSharedMapSpaceTest>::new_shared_heap_test_concurrent_allocation_in_shared_map_space_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) {
        rt::scoped!(VectorSharedMapSpaceAllocationThread, threads = VectorSharedMapSpaceAllocationThread::new());
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>, thread = make_unique_shared_map_space_allocation_thread());
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        ParkingThread::parked_join_all_shared_map_space_allocation_thread(parked, threads.p());
    }
}

impl SharedHeapTestConcurrentAllocationInSharedMapSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_CONCURRENT_ALLOCATION_IN_SHARED_MAP_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestConcurrentAllocationInSharedMapSpaceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapNoClientsTestSharedCollectionWithoutClientsTest {
    pub base: SharedHeapNoClientsTest,
}

rt::derives!(SharedHeapNoClientsTestSharedCollectionWithoutClientsTest, base: SharedHeapNoClientsTest);

impl SharedHeapNoClientsTestSharedCollectionWithoutClientsTest {
    pub unsafe fn test_body(&self) {
        // Set a "current isolate" so we can access pointer tables etc during GC.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.i_shared_space_isolate()));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(self.i_shared_space_isolate()));
        invoke_major_gc(self.i_shared_space_isolate());
    }
}

pub static SHARED_HEAP_NO_CLIENTS_TEST_SHARED_COLLECTION_WITHOUT_CLIENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_no_clients_test_shared_collection_without_clients_test_test_info() {
    *SHARED_HEAP_NO_CLIENTS_TEST_SHARED_COLLECTION_WITHOUT_CLIENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapNoClientsTest".p(), rt::zeroed!(allocator<i8>))).0), c"SharedCollectionWithoutClients".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 435)).0), get_type_id_shared_heap_no_clients_test(), SuiteApiResolver::<SharedHeapNoClientsTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 435), SuiteApiResolver::<SharedHeapNoClientsTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 435), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapNoClientsTestSharedCollectionWithoutClientsTest>(TestFactoryImpl::<SharedHeapNoClientsTestSharedCollectionWithoutClientsTest>::new_shared_heap_no_clients_test_shared_collection_without_clients_test())).0).release().cast())
    };
}

impl SharedHeapNoClientsTestSharedCollectionWithoutClientsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapNoClientsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_NO_CLIENTS_TEST_SHARED_COLLECTION_WITHOUT_CLIENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapNoClientsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapNoClientsTestSharedCollectionWithoutClientsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn allocate_in_shared_heap(iterations: i32) {
    setup_client_isolate_and_run_callback(
        move |client_isolate: Ptr<v8_isolate::Isolate>, i_client_isolate: Ptr<Isolate>| {
            let _outer_scope = rt::scoped(HandleScope::new(i_client_isolate));
            rt::scoped!(VectorFixedArrayHandle, arrays_in_handles = VectorFixedArrayHandle::new());
            let kept_alive_in_handle: i32 = 1000;
            let kept_alive_in_heap: i32 = 100;
            let arrays_in_heap = <DirectHandle<FixedArray>>::from_handle(i_client_isolate.factory().new_fixed_array(
                kept_alive_in_heap as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            for i in 0..DEFAULT_NUM_ITERATIONS.wrapping_mul(iterations) {
                rt::scoped!(HandleScope, scope = HandleScope::new(i_client_isolate));
                let array =
                    i_client_isolate.factory().new_fixed_array(100, AllocationType::SharedOld, AllocationHint::new());
                if i < kept_alive_in_handle {
                    // Keep some of those arrays alive across GCs through handles.
                    arrays_in_handles.push_back_move(scope.close_and_escape(array));
                }
                if i < kept_alive_in_heap {
                    // Keep some of those arrays alive across GCs through client heap
                    // references.
                    arrays_in_heap.set_value(
                        i as u32,
                        TaggedObject::from_tagged_impl(array.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
                i_client_isolate.factory().new_fixed_array(100, AllocationType::Young, AllocationHint::new());
            }
            let begin = arrays_in_handles.begin_mut();
            let end = arrays_in_handles.end_mut();
            while !eq_wrap_iter(begin, end) {
                let array = <DirectHandle<FixedArray>>::from_handle(*begin.deref());
                check_eq!(*Ptr::to(&mut array.length()).value_move(), 100, c"array->length().value() == 100u");
                begin.inc();
            }
            for i in 0..kept_alive_in_heap {
                let array = cast::<FixedArray, Object, _, Tagged<FixedArray>>(arrays_in_heap.get(i as u32));
                check_eq!(*Ptr::to(&mut array.length()).value_move(), 100, c"array->length().value() == 100u");
            }
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithOneClientTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestSharedCollectionWithOneClientTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestSharedCollectionWithOneClientTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.max_old_space_size.set(8);
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self).main_thread_local_isolate().execute_main_thread_while_parked(SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure { _empty: 0 });
    }
}

pub static SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_ONE_CLIENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_shared_collection_with_one_client_test_test_info() {
    *SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_ONE_CLIENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SharedCollectionWithOneClient".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 482)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 482), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 482), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestSharedCollectionWithOneClientTest>(TestFactoryImpl::<SharedHeapTestSharedCollectionWithOneClientTest>::new_shared_heap_test_shared_collection_with_one_client_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) { allocate_in_shared_heap(100); }
}

impl SharedHeapTestSharedCollectionWithOneClientTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_ONE_CLIENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestSharedCollectionWithOneClientTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFixedArrayAllocationThread {
    pub base: ParkingThread,
}

rt::derives!(SharedFixedArrayAllocationThread, base: ParkingThread);

impl SharedFixedArrayAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<SharedFixedArrayAllocationThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"SharedFixedArrayAllocationThread".p(), 0)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_FIXED_ARRAY_ALLOCATION_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self) { allocate_in_shared_heap(5); }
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
    type_info: ptr::null(),
    slots: SharedFixedArrayAllocationThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithMultipleClientsTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestSharedCollectionWithMultipleClientsTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestSharedCollectionWithMultipleClientsTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.max_old_space_size.set(8);
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self).main_thread_local_isolate().execute_main_thread_while_parked(SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure { _empty: 0 });
    }
}

pub static SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_MULTIPLE_CLIENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_shared_collection_with_multiple_clients_test_test_info() {
    *SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_MULTIPLE_CLIENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SharedCollectionWithMultipleClients".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 499)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 499), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 499), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestSharedCollectionWithMultipleClientsTest>(TestFactoryImpl::<SharedHeapTestSharedCollectionWithMultipleClientsTest>::new_shared_heap_test_shared_collection_with_multiple_clients_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure {
    pub _empty: u8,
}

impl SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) {
        rt::scoped!(VectorSharedFixedArrayAllocationThread, threads = VectorSharedFixedArrayAllocationThread::new());
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>, thread = make_unique_shared_fixed_array_allocation_thread());
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        ParkingThread::parked_join_all_shared_fixed_array_allocation_thread(parked, threads.p());
    }
}

impl SharedHeapTestSharedCollectionWithMultipleClientsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_SHARED_COLLECTION_WITH_MULTIPLE_CLIENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestSharedCollectionWithMultipleClientsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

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
    pub i_client_isolate: Ptr<Isolate>,
    pub state: Ptr<State>,
    pub sema_ready: Ptr<Semaphore>,
    pub sema_execute_start: Ptr<Semaphore>,
    pub sema_execute_complete: Ptr<Semaphore>,
    pub setup_callback: Option<unsafe fn(*mut ConcurrentThread<State>)>,
    pub execute_callback: Option<unsafe fn(*mut ConcurrentThread<State>)>,
    pub complete_callback: Option<unsafe fn(*mut ConcurrentThread<State>)>,
    pub wait_while_parked: bool,
}

rt::derives!([State: Copy] ConcurrentThread<State>, base: ParkingThread);

impl<State: Copy> ConcurrentThread<State> {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConcurrentThreadVtable<State>>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn run(&self)
    where
        State: rt::Destroy + New,
        FunctionRef<unsafe fn(usize)>: function_ref::New<
                ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<State>>,
                ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<State>>,
            >,
    {
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        self.m().i_client_isolate = isolate_wrapper.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate_wrapper.isolate()));
        // Allocate the state on the stack, so that handles, direct handles or raw
        // pointers are stack-allocated.
        rt::scoped!(State, state = <State as New>::new());
        self.m().state = state.p();
        if self.setup_callback.is_some() {
            rt::known(self.setup_callback)(self.p().raw());
        }
        if !self.sema_ready.is_null() {
            self.sema_ready.signal();
        }
        if !self.sema_execute_start.is_null() {
            if self.wait_while_parked {
                // Park and wait.
                self.i_client_isolate
                    .main_thread_local_isolate()
                    .execute_main_thread_while_parked(ConcurrentThreadRunClosure::<State> { this_: self.p() });
            } else {
                // Do not park, but enter a safepoint every now and then.
                let timeout = TimeDelta::from_milliseconds(100);
                loop {
                    self.i_client_isolate.main_thread_local_isolate().heap_mut().safepoint();
                    if self.sema_execute_start.wait_for(timeout.p()) {
                        break;
                    }
                }
            }
        }
        if self.execute_callback.is_some() {
            rt::known(self.execute_callback)(self.p().raw());
        }
        if !self.sema_execute_complete.is_null() {
            self.sema_execute_complete.signal();
        }
        if self.complete_callback.is_some() {
            rt::known(self.complete_callback)(self.p().raw());
        }
        self.m().i_client_isolate = Ptr::null();
        self.m().state = Ptr::null();
    }

    #[inline]
    // DCHECK_NOT_NULL(i_client_isolate);
    pub unsafe fn i_client_isolate(&self) -> Ptr<Isolate> { self.i_client_isolate }

    #[inline]
    // DCHECK_NOT_NULL(state);
    pub unsafe fn state(&self) -> Ptr<State> { self.state }

    #[inline]
    pub unsafe fn with_setup(&self, callback: Option<unsafe fn(*mut Self)>) { self.m().setup_callback = callback; }

    #[inline]
    pub unsafe fn with_execute(&self, callback: Option<unsafe fn(*mut Self)>) { self.m().execute_callback = callback; }

    #[inline]
    pub unsafe fn with_complete(&self, callback: Option<unsafe fn(*mut Self)>) {
        self.m().complete_callback = callback;
    }
}

impl ConcurrentThread<StateWithHandle> {
    #[inline]
    pub unsafe fn construct(
        &self,
        wait_while_parked: bool,
        sema_ready: Ptr<Semaphore>,
        sema_execute_start: Ptr<Semaphore>,
        sema_execute_complete: Ptr<Semaphore>,
    ) {
        ParkingThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ConcurrentThread".p(), 0)));
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_THREAD_STATE_WITH_HANDLE_VTABLE));
        self.m().i_client_isolate = Ptr::null();
        self.m().state = Ptr::null();
        self.m().sema_ready = sema_ready;
        self.m().sema_execute_start = sema_execute_start;
        self.m().sema_execute_complete = sema_execute_complete;
        self.m().setup_callback = None;
        self.m().execute_callback = None;
        self.m().complete_callback = None;
        self.m().wait_while_parked = wait_while_parked;
    }
}

impl ConcurrentThread<StateWithRawPointer> {
    #[inline]
    pub unsafe fn construct(
        &self,
        wait_while_parked: bool,
        sema_ready: Ptr<Semaphore>,
        sema_execute_start: Ptr<Semaphore>,
        sema_execute_complete: Ptr<Semaphore>,
    ) {
        ParkingThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ConcurrentThread".p(), 0)));
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_THREAD_STATE_WITH_RAW_POINTER_VTABLE));
        self.m().i_client_isolate = Ptr::null();
        self.m().state = Ptr::null();
        self.m().sema_ready = sema_ready;
        self.m().sema_execute_start = sema_execute_start;
        self.m().sema_execute_complete = sema_execute_complete;
        self.m().setup_callback = None;
        self.m().execute_callback = None;
        self.m().complete_callback = None;
        self.m().wait_while_parked = wait_while_parked;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentThreadRunClosure<State> {
    pub this_: Ptr<ConcurrentThread<State>>,
}

impl<State: Copy> ConcurrentThreadRunClosure<State> {
    #[inline]
    pub unsafe fn call(&self) { self.this_.sema_execute_start.wait(); }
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
    type_info: ptr::null(),
    slots: ConcurrentThreadVtable::<StateWithHandle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

pub static CONCURRENT_THREAD_STATE_WITH_RAW_POINTER_VTABLE: rt::Const<(
    rt::VTable<ConcurrentThreadVtable<StateWithRawPointer>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConcurrentThreadVtable::<StateWithRawPointer> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

rt::forward!(ConcurrentThread<StateWithHandle> as ConstructWithWaitWhileParked: construct(&self, wait_while_parked: bool, sema_ready: Ptr<Semaphore>, sema_execute_start: Ptr<Semaphore>, sema_execute_complete: Ptr<Semaphore>) = Self::construct);
rt::forward!(ConcurrentThread<StateWithRawPointer> as ConstructWithWaitWhileParked: construct(&self, wait_while_parked: bool, sema_ready: Ptr<Semaphore>, sema_execute_start: Ptr<Semaphore>, sema_execute_complete: Ptr<Semaphore>) = Self::construct);

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestBase<State, const WAIT_WHILE_PARKED: bool> {
    pub base: TestJSSharedMemoryWithNativeContext,
    pub state: Ptr<State>,
    pub thread: unique_ptr<ConcurrentThread<State>, default_delete<ConcurrentThread<State>>>,
    pub sema_ready: Semaphore,
    pub sema_execute_start: Semaphore,
    pub sema_execute_complete: Semaphore,
    pub setup_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub execute_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub complete_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
    pub teardown_callback: Option<unsafe fn(*mut SharedHeapTestBase<State, WAIT_WHILE_PARKED>)>,
}

rt::derives!([State: Copy, const WAIT_WHILE_PARKED: bool] SharedHeapTestBase<State, WAIT_WHILE_PARKED>, base: TestJSSharedMemoryWithNativeContext);

pub type SharedHeapTestStateWithHandleUnparked = SharedHeapTestBase<StateWithHandle, false>;

impl SharedHeapTestStateWithHandleUnparked {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_NO_WAIT_WHILE_PARKED_VTABLE));
        self.sema_execute_complete.destroy();
        self.sema_execute_start.destroy();
        self.sema_ready.destroy();
        self.thread.destroy::<(), (), (), ()>();
        TestJSSharedMemoryWithNativeContext::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithNativeContext::construct_test_js_shared_memory_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_NO_WAIT_WHILE_PARKED_VTABLE));
        self.m().state = Ptr::null();
        self.m().thread = make_unique_bool::<StateWithHandle>(
            false,
            self.sema_ready.p(),
            self.sema_execute_start.p(),
            self.sema_execute_complete.p(),
        );
        self.sema_ready.construct(0);
        self.sema_execute_start.construct(0);
        self.sema_execute_complete.construct(0);
        self.m().setup_callback = None;
        self.m().execute_callback = None;
        self.m().complete_callback = None;
        self.m().teardown_callback = None;
    }
}

pub type SharedHeapTestStateWithHandleParked = SharedHeapTestBase<StateWithHandle, true>;

impl SharedHeapTestStateWithHandleParked {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_WAIT_WHILE_PARKED_VTABLE));
        self.sema_execute_complete.destroy();
        self.sema_execute_start.destroy();
        self.sema_ready.destroy();
        self.thread.destroy::<(), (), (), ()>();
        TestJSSharedMemoryWithNativeContext::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithNativeContext::construct_test_js_shared_memory_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_WAIT_WHILE_PARKED_VTABLE));
        self.m().state = Ptr::null();
        self.m().thread = make_unique_bool::<StateWithHandle>(
            true,
            self.sema_ready.p(),
            self.sema_execute_start.p(),
            self.sema_execute_complete.p(),
        );
        self.sema_ready.construct(0);
        self.sema_execute_start.construct(0);
        self.sema_execute_complete.construct(0);
        self.m().setup_callback = None;
        self.m().execute_callback = None;
        self.m().complete_callback = None;
        self.m().teardown_callback = None;
    }
}

pub type SharedHeapTestStateWithRawPointerUnparked = SharedHeapTestBase<StateWithRawPointer, false>;

impl SharedHeapTestStateWithRawPointerUnparked {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_NO_WAIT_WHILE_PARKED_VTABLE));
        self.sema_execute_complete.destroy();
        self.sema_execute_start.destroy();
        self.sema_ready.destroy();
        self.thread.destroy::<(), (), (), ()>();
        TestJSSharedMemoryWithNativeContext::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithNativeContext::construct_test_js_shared_memory_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_NO_WAIT_WHILE_PARKED_VTABLE));
        self.m().state = Ptr::null();
        self.m().thread = make_unique_bool::<StateWithRawPointer>(
            false,
            self.sema_ready.p(),
            self.sema_execute_start.p(),
            self.sema_execute_complete.p(),
        );
        self.sema_ready.construct(0);
        self.sema_execute_start.construct(0);
        self.sema_execute_complete.construct(0);
        self.m().setup_callback = None;
        self.m().execute_callback = None;
        self.m().complete_callback = None;
        self.m().teardown_callback = None;
    }
}

pub type SharedHeapTestStateWithRawPointerParked = SharedHeapTestBase<StateWithRawPointer, true>;

impl SharedHeapTestStateWithRawPointerParked {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_WAIT_WHILE_PARKED_VTABLE));
        self.sema_execute_complete.destroy();
        self.sema_execute_start.destroy();
        self.sema_ready.destroy();
        self.thread.destroy::<(), (), (), ()>();
        TestJSSharedMemoryWithNativeContext::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithNativeContext::construct_test_js_shared_memory_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_WAIT_WHILE_PARKED_VTABLE));
        self.m().state = Ptr::null();
        self.m().thread = make_unique_bool::<StateWithRawPointer>(
            true,
            self.sema_ready.p(),
            self.sema_execute_start.p(),
            self.sema_execute_complete.p(),
        );
        self.sema_ready.construct(0);
        self.sema_execute_start.construct(0);
        self.sema_execute_complete.construct(0);
        self.m().setup_callback = None;
        self.m().execute_callback = None;
        self.m().complete_callback = None;
        self.m().teardown_callback = None;
    }
}

impl<State: Copy, const WAIT_WHILE_PARKED: bool> SharedHeapTestBase<State, WAIT_WHILE_PARKED> {
    #[inline]
    pub unsafe fn interact(&self)
    where
        State: rt::Destroy + New,
    {
        // Allocate the state on the stack, so that handles, direct handles or raw
        // pointers are stack-allocated.
        rt::scoped!(State, state = <State as New>::new());
        self.m().state = state.p();
        if self.setup_callback.is_some() {
            rt::known(self.setup_callback)(self.p().raw());
        }
        check!(self.thread().start(), c"thread()->Start()");
        self.sema_ready.wait();
        if self.execute_callback.is_some() {
            rt::known(self.execute_callback)(self.p().raw());
        }
        self.sema_execute_start.signal();
        self.sema_execute_complete.wait();
        if self.complete_callback.is_some() {
            rt::known(self.complete_callback)(self.p().raw());
        }
        self.thread().parked_join_local_isolate(self.i_isolate().main_thread_local_isolate());
        if self.teardown_callback.is_some() {
            rt::known(self.teardown_callback)(self.p().raw());
        }
        self.m().state = Ptr::null();
    }

    #[inline]
    // DCHECK(thread);
    pub unsafe fn thread(&self) -> Ptr<ConcurrentThread<State>> { self.thread.get() }

    #[inline]
    // DCHECK_NOT_NULL(state);
    pub unsafe fn state(&self) -> Ptr<State> { self.state }

    #[inline]
    pub unsafe fn with_setup(&self, callback: Option<unsafe fn(*mut Self)>) { self.m().setup_callback = callback; }

    #[inline]
    pub unsafe fn with_execute(&self, callback: Option<unsafe fn(*mut Self)>) { self.m().execute_callback = callback; }

    #[inline]
    pub unsafe fn with_complete(&self, callback: Option<unsafe fn(*mut Self)>) {
        self.m().complete_callback = callback;
    }

    #[inline]
    pub unsafe fn with_teardown(&self, callback: Option<unsafe fn(*mut Self)>) {
        self.m().teardown_callback = callback;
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedVtable {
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

pub type SharedHeapTestStateWithHandleParkedVtable = SharedHeapTestBaseVtable<StateWithHandle, true>;

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_HANDLE_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithHandleParkedVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedVtable {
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

pub type SharedHeapTestStateWithRawPointerUnparkedVtable = SharedHeapTestBaseVtable<StateWithRawPointer, false>;

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_NO_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerUnparkedVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedVtable {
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

pub type SharedHeapTestStateWithRawPointerParkedVtable = SharedHeapTestBaseVtable<StateWithRawPointer, true>;

pub static SHARED_HEAP_TEST_BASE_STATE_WITH_RAW_POINTER_WAIT_WHILE_PARKED_VTABLE: rt::Const<(
    rt::VTable<SharedHeapTestStateWithRawPointerParkedVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedVtable {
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

// Testing the shared heap using ordinary (indirect) handles.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateWithHandle {
    pub scope: OptionalHandleScope,
    pub handle: Handle_2<FixedArray>,
    pub weak: Global<v8_data::FixedArray>,
}

impl StateWithHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { scope: OptionalHandleScope::new(), handle: Handle_2::new(), weak: Global::new() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.weak.destroy();
        self.scope.destroy();
    }
}

rt::forward!(StateWithHandle as New: new() -> Self = Self::new);

impl rt::Destroy for StateWithHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateWithHandle) { StateWithHandle::destroy(&*this) }
}

pub unsafe fn allocate_with_handle<const ALLOCATION: u8, const N: u32>(
    mut isolate: Ptr<Isolate>,
    state: Ptr<StateWithHandle>,
) {
    // Install a handle scope.
    state.scope.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
    // Allocate a fixed array, keep a handle and a weak reference.
    state.m().handle =
        isolate.factory().new_fixed_array(N, AllocationType::from_raw(ALLOCATION), AllocationHint::new());
    let l = Utils::fixed_array_to_local(state.handle);
    state.weak.reset_with_isolate(isolate.cast(), l.p());
    state.weak.set_weak();
}

pub unsafe fn invoke_gc(space: AllocationSpace, isolate: Ptr<Isolate>) {
    if matches!(space, AllocationSpace::NEW_SPACE) {
        invoke_minor_gc(isolate);
    } else {
        invoke_major_gc(isolate);
    }
}

pub unsafe fn to_each_their_own_with_handle<const ALLOCATION: u8, const SPACE: u32, const N: bool>(
    test: Ptr<SharedHeapTestBase<StateWithHandle, N>>,
) {
    let thread = test.thread();
    // Install all the callbacks.
    test.with_setup(Some(|test: *mut SharedHeapTestBase<StateWithHandle, N>| {
        let test = Ptr::new(test);
        allocate_with_handle::<ALLOCATION, 10>(test.i_isolate(), test.state());
    }));
    thread.with_setup(Some(|thread: *mut ConcurrentThread<StateWithHandle>| {
        let thread = Ptr::new(thread);
        allocate_with_handle::<ALLOCATION, 20>(thread.i_client_isolate(), thread.state());
    }));
    test.with_execute(Some(|test: *mut SharedHeapTestBase<StateWithHandle, N>| {
        let test = Ptr::new(test);
        invoke_gc(AllocationSpace::from_raw(SPACE), test.i_isolate());
    }));
    thread.with_execute(Some(|thread: *mut ConcurrentThread<StateWithHandle>| {
        let thread = Ptr::new(thread);
        invoke_gc(AllocationSpace::from_raw(SPACE), thread.i_client_isolate());
    }));
    test.with_complete(Some(|test: *mut SharedHeapTestBase<StateWithHandle, N>| {
        let test = Ptr::new(test);
        // The handle should keep the fixed array from being reclaimed.
        expect_false_2!(
            test.state().weak.is_empty(),
            c"../../test/unittests/heap/shared-heap-unittest.cc",
            c"test->state()->weak.IsEmpty()",
            770
        );
    }));
    thread.with_complete(Some(|thread: *mut ConcurrentThread<StateWithHandle>| {
        let thread = Ptr::new(thread);
        // The handle should keep the fixed array from being reclaimed.
        expect_false!(
            thread.state().weak.is_empty(),
            c"../../test/unittests/heap/shared-heap-unittest.cc",
            c"thread->state()->weak.IsEmpty()",
            775
        );
        thread.state().scope.base.reset_handle_scope(); // Deallocate the handle scope.
        invoke_gc(AllocationSpace::from_raw(SPACE), thread.i_client_isolate());
    }));
    test.with_teardown(Some(|test: *mut SharedHeapTestBase<StateWithHandle, N>| {
        let test = Ptr::new(test);
        test.state().scope.base.reset_handle_scope(); // Deallocate the handle scope.
        invoke_gc(AllocationSpace::from_raw(SPACE), test.i_isolate());
    }));
    // Perform the test.
    test.interact();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

rt::derives!(SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest, base: SharedHeapTestStateWithHandleParked);

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<{ AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }, true>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnOldOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 792)).0), get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_old_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

rt::derives!(SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest, base: SharedHeapTestStateWithHandleParked);

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<{ AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }, true>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnOldYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 792)).0), get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_old_young_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

rt::derives!(SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest, base: SharedHeapTestStateWithHandleParked);

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<{ AllocationType::SharedOld as u8 }, { AllocationSpace::OLD_SPACE as u32 }, true>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnSharedOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 792)).0), get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

rt::derives!(SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest, base: SharedHeapTestStateWithHandleParked);

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<{ AllocationType::SharedOld as u8 }, { AllocationSpace::NEW_SPACE as u32 }, true>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnSharedYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 792)).0), get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_shared_young_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

rt::derives!(SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest, base: SharedHeapTestStateWithHandleParked);

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<{ AllocationType::Young as u8 }, { AllocationSpace::OLD_SPACE as u32 }, true>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnYoungOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 792)).0), get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_young_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestStateWithHandleParked,
}

rt::derives!(SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest, base: SharedHeapTestStateWithHandleParked);

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<{ AllocationType::Young as u8 }, { AllocationSpace::NEW_SPACE as u32 }, true>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_parked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnYoungYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 792)).0), get_type_id_shared_heap_test_state_with_handle_parked(), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), SuiteApiResolver::<SharedHeapTestStateWithHandleParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 792), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_handle_parked_to_each_their_own_young_young_test())).0).release().cast())
    };
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleParked::destroy(self); }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleParked::destroy(self); }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleParked::destroy(self); }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleParked::destroy(self); }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleParked::destroy(self); }
}

impl SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleParked::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnOldOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnOldYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnSharedYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleParkedToEachTheirOwnYoungYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

rt::derives!(SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest, base: SharedHeapTestStateWithHandleUnparked);

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<{ AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }, false>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnOldOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 794)).0), get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

rt::derives!(SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest, base: SharedHeapTestStateWithHandleUnparked);

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<{ AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }, false>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnOldYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 794)).0), get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_old_young_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

rt::derives!(SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest, base: SharedHeapTestStateWithHandleUnparked);

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
            false,
        >(self.p().cast());
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnSharedOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 794)).0), get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

rt::derives!(SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest, base: SharedHeapTestStateWithHandleUnparked);

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
            false,
        >(self.p().cast());
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnSharedYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 794)).0), get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_shared_young_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

rt::derives!(SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest, base: SharedHeapTestStateWithHandleUnparked);

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<{ AllocationType::Young as u8 }, { AllocationSpace::OLD_SPACE as u32 }, false>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnYoungOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 794)).0), get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestStateWithHandleUnparked,
}

rt::derives!(SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest, base: SharedHeapTestStateWithHandleUnparked);

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_handle::<{ AllocationType::Young as u8 }, { AllocationSpace::NEW_SPACE as u32 }, false>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithHandleUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnYoungYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 794)).0), get_type_id_shared_heap_test_state_with_handle_unparked(), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), SuiteApiResolver::<SharedHeapTestStateWithHandleUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 794), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_handle_unparked_to_each_their_own_young_young_test())).0).release().cast())
    };
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleUnparked::destroy(self); }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleUnparked::destroy(self); }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleUnparked::destroy(self); }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleUnparked::destroy(self); }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleUnparked::destroy(self); }
}

impl SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithHandleUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_HANDLE_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithHandleUnparked::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnOldYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnSharedYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithHandleUnparkedToEachTheirOwnYoungYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    pub unsafe fn new() -> Self { Self { ptr: 0, weak: Global::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.weak.destroy(); }
}

rt::forward!(StateWithRawPointer as New: new() -> Self = Self::new);

impl rt::Destroy for StateWithRawPointer {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateWithRawPointer) { StateWithRawPointer::destroy(&*this) }
}

pub unsafe fn allocate_with_raw_pointer<const ALLOCATION: u8, const N: u32>(
    isolate: Ptr<Isolate>,
    state: Ptr<StateWithRawPointer>,
) {
    // Allocate a fixed array, keep a raw pointer and a weak reference.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let h = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        N,
        AllocationType::from_raw(ALLOCATION),
        AllocationHint::new(),
    ));
    state.m().ptr = h.deref().base.base.ptr();
    let l = Utils::fixed_array_to_local_direct_handle(h);
    state.weak.reset_with_isolate(isolate.cast(), l.p());
    state.weak.set_weak();
}

pub unsafe fn to_each_their_own_with_raw_pointer<const ALLOCATION: u8, const SPACE: u32, const N: bool>(
    test: Ptr<SharedHeapTestBase<StateWithRawPointer, N>>,
) {
    if !V8_FLAGS.conservative_stack_scanning.to_value() {
        return;
    }
    let thread = test.thread();
    // Install all the callbacks.
    test.with_setup(Some(|test: *mut SharedHeapTestBase<StateWithRawPointer, N>| {
        let test = Ptr::new(test);
        allocate_with_raw_pointer::<ALLOCATION, 10>(test.i_isolate(), test.state());
    }));
    thread.with_setup(Some(|thread: *mut ConcurrentThread<StateWithRawPointer>| {
        let thread = Ptr::new(thread);
        allocate_with_raw_pointer::<ALLOCATION, 20>(thread.i_client_isolate(), thread.state());
    }));
    test.with_execute(Some(|test: *mut SharedHeapTestBase<StateWithRawPointer, N>| {
        let test = Ptr::new(test);
        invoke_gc(AllocationSpace::from_raw(SPACE), test.i_isolate());
    }));
    thread.with_execute(Some(|thread: *mut ConcurrentThread<StateWithRawPointer>| {
        let thread = Ptr::new(thread);
        invoke_gc(AllocationSpace::from_raw(SPACE), thread.i_client_isolate());
    }));
    test.with_complete(Some(|test: *mut SharedHeapTestBase<StateWithRawPointer, N>| {
        let test = Ptr::new(test);
        // With conservative stack scanning, the raw pointer should keep the fixed
        // array from being reclaimed.
        expect_false_2!(
            test.state().weak.is_empty(),
            c"../../test/unittests/heap/shared-heap-unittest.cc",
            c"test->state()->weak.IsEmpty()",
            850
        );
    }));
    thread.with_complete(Some(|thread: *mut ConcurrentThread<StateWithRawPointer>| {
        let thread = Ptr::new(thread);
        // With conservative stack scanning, the raw pointer should keep the fixed
        // array from being reclaimed.
        expect_false!(
            thread.state().weak.is_empty(),
            c"../../test/unittests/heap/shared-heap-unittest.cc",
            c"thread->state()->weak.IsEmpty()",
            856
        );
        invoke_gc(AllocationSpace::from_raw(SPACE), thread.i_client_isolate());
    }));
    test.with_teardown(Some(|test: *mut SharedHeapTestBase<StateWithRawPointer, N>| {
        let test = Ptr::new(test);
        invoke_gc(AllocationSpace::from_raw(SPACE), test.i_isolate());
    }));
    // Perform the test.
    test.interact();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

rt::derives!(SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest, base: SharedHeapTestStateWithRawPointerParked);

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<{ AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }, true>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnOldOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 870)).0), get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

rt::derives!(SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest, base: SharedHeapTestStateWithRawPointerParked);

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<{ AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }, true>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnOldYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 870)).0), get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_old_young_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

rt::derives!(SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest, base: SharedHeapTestStateWithRawPointerParked);

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
            true,
        >(self.p().cast());
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnSharedOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 870)).0), get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

rt::derives!(SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest, base: SharedHeapTestStateWithRawPointerParked);

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
            true,
        >(self.p().cast());
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnSharedYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 870)).0), get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_shared_young_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

rt::derives!(SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest, base: SharedHeapTestStateWithRawPointerParked);

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<
            { AllocationType::Young as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
            true,
        >(self.p().cast());
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnYoungOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 870)).0), get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestStateWithRawPointerParked,
}

rt::derives!(SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest, base: SharedHeapTestStateWithRawPointerParked);

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<
            { AllocationType::Young as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
            true,
        >(self.p().cast());
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerParked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnYoungYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 870)).0), get_type_id_shared_heap_test_state_with_raw_pointer_parked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), SuiteApiResolver::<SharedHeapTestStateWithRawPointerParked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 870), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_raw_pointer_parked_to_each_their_own_young_young_test())).0).release().cast())
    };
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerParked::destroy(self); }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerParked::destroy(self); }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerParked::destroy(self); }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerParked::destroy(self); }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerParked::destroy(self); }
}

impl SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerParked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_PARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerParked::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnOldYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnSharedYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerParkedToEachTheirOwnYoungYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

rt::derives!(SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest, base: SharedHeapTestStateWithRawPointerUnparked);

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<{ AllocationType::Old as u8 }, { AllocationSpace::OLD_SPACE as u32 }, false>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnOldOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 872)).0), get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

rt::derives!(SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest, base: SharedHeapTestStateWithRawPointerUnparked);

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<{ AllocationType::Old as u8 }, { AllocationSpace::NEW_SPACE as u32 }, false>(
            self.p().cast(),
        );
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnOldYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 872)).0), get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_old_young_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

rt::derives!(SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest, base: SharedHeapTestStateWithRawPointerUnparked);

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
            false,
        >(self.p().cast());
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnSharedOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 872)).0), get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

rt::derives!(SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest, base: SharedHeapTestStateWithRawPointerUnparked);

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<
            { AllocationType::SharedOld as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
            false,
        >(self.p().cast());
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnSharedYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 872)).0), get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_shared_young_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

rt::derives!(SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest, base: SharedHeapTestStateWithRawPointerUnparked);

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<
            { AllocationType::Young as u8 },
            { AllocationSpace::OLD_SPACE as u32 },
            false,
        >(self.p().cast());
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_old_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnYoungOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 872)).0), get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_old_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest {
    pub base: SharedHeapTestStateWithRawPointerUnparked,
}

rt::derives!(SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest, base: SharedHeapTestStateWithRawPointerUnparked);

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest {
    pub unsafe fn test_body(&self) {
        to_each_their_own_with_raw_pointer::<
            { AllocationType::Young as u8 },
            { AllocationSpace::NEW_SPACE as u32 },
            false,
        >(self.p().cast());
    }
}

pub static SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_young_test_test_info() {
    *SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTestStateWithRawPointerUnparked".p(), rt::zeroed!(allocator<i8>))).0), c"ToEachTheirOwnYoungYoung".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 872)).0), get_type_id_shared_heap_test_state_with_raw_pointer_unparked(), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), SuiteApiResolver::<SharedHeapTestStateWithRawPointerUnparked>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 872), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest>(TestFactoryImpl::<SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest>::new_shared_heap_test_state_with_raw_pointer_unparked_to_each_their_own_young_young_test())).0).release().cast())
    };
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_OLD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerUnparked::destroy(self); }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_OLD_YOUNG_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerUnparked::destroy(self); }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_OLD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerUnparked::destroy(self); }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_SHARED_YOUNG_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerUnparked::destroy(self); }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_OLD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerUnparked::destroy(self); }
}

impl SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedHeapTestStateWithRawPointerUnparked::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SHARED_HEAP_TEST_STATE_WITH_RAW_POINTER_UNPARKED_TO_EACH_THEIR_OWN_YOUNG_YOUNG_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedHeapTestStateWithRawPointerUnparked::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnOldYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnSharedYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungOldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: SharedHeapTestStateWithRawPointerUnparkedToEachTheirOwnYoungYoungTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateExternalMemoryWorkerThread {
    pub base: ParkingThread,
    pub sema_done: Ptr<ParkingSemaphore>,
}

rt::derives!(UpdateExternalMemoryWorkerThread, base: ParkingThread);

impl UpdateExternalMemoryWorkerThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<UpdateExternalMemoryWorkerThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, sema_done: Ptr<ParkingSemaphore>) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"UpdateExternalMemoryWorkerThread".p(), 0)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(UPDATE_EXTERNAL_MEMORY_WORKER_THREAD_VTABLE));
        self.m().sema_done = sema_done;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let client = isolate_wrapper.isolate();
        let i_client = client.cast::<Isolate>();
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(client));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            let shared_heap = i_client.shared_space_isolate().heap_mut();
            shared_heap.update_external_memory(ALLOCATED_SIZE);
            expect_ge_3!(
                Ptr::to(&mut shared_heap.external_memory()),
                Ptr::to(&mut (ALLOCATED_SIZE as usize)),
                c"shared_heap->external_memory()",
                c"static_cast<uint64_t>(kAllocatedSize)",
                c"../../test/unittests/heap/shared-heap-unittest.cc",
                896
            );
            shared_heap.update_external_memory(-(GB as isize));
        }
        self.sema_done.signal();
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
    type_info: ptr::null(),
    slots: UpdateExternalMemoryWorkerThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestUpdateExternalMemoryWorkerIsolateTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestUpdateExternalMemoryWorkerIsolateTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestUpdateExternalMemoryWorkerIsolateTest {
    pub unsafe fn test_body(&self) {
        rt::object!(sema_done = ParkingSemaphore::construct(0));
        rt::scoped!(unique_ptr<UpdateExternalMemoryWorkerThread, default_delete<UpdateExternalMemoryWorkerThread>>, thread = make_unique_update_external_memory_worker_thread(sema_done));
        check!(thread.start(), c"thread->Start()");
        let local_isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .main_thread_local_isolate();
        sema_done.parked_wait_local_isolate(local_isolate);
        thread.parked_join_local_isolate(local_isolate);
    }
}

pub static SHARED_HEAP_TEST_UPDATE_EXTERNAL_MEMORY_WORKER_ISOLATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_update_external_memory_worker_isolate_test_test_info() {
    *SHARED_HEAP_TEST_UPDATE_EXTERNAL_MEMORY_WORKER_ISOLATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"UpdateExternalMemoryWorkerIsolate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 908)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 908), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 908), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestUpdateExternalMemoryWorkerIsolateTest>(TestFactoryImpl::<SharedHeapTestUpdateExternalMemoryWorkerIsolateTest>::new_shared_heap_test_update_external_memory_worker_isolate_test())).0).release().cast())
    };
}

impl SharedHeapTestUpdateExternalMemoryWorkerIsolateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_UPDATE_EXTERNAL_MEMORY_WORKER_ISOLATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestUpdateExternalMemoryWorkerIsolateTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let source = isolate.factory().new_fixed_array(10, AllocationType::SharedOld, AllocationHint::new());
        let value = isolate.factory().new_fixed_array(10, AllocationType::SharedOld, AllocationHint::new());
        // Start incremental marking (shared GC) on the main isolate.
        isolate.heap_mut().start_incremental_marking(
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".p(),
        );
        // Setup client isolate and run the write barrier.
        let raw_source = source.deref();
        let raw_value = value.deref();
        setup_client_isolate_and_run_callback(
            move |client_isolate: Ptr<v8_isolate::Isolate>, i_client_isolate: Ptr<Isolate>| {
                let _scope_2 = rt::scoped(HandleScope::new(i_client_isolate));
                // Perform a raw store. The write barrier will be triggered manually.
                let slot = raw_source.raw_field_of_element_at(0);
                slot.store(TaggedObject::from_tagged_impl(raw_value.base.base));
                // Assert that object and value are still unmarked before the write barrier.
                expect_true!(
                    i_client_isolate.heap_mut().marking_state().is_unmarked(raw_value.base),
                    c"../../test/unittests/heap/shared-heap-unittest.cc",
                    c"i_client_isolate->heap()->marking_state()->IsUnmarked(raw_value)",
                    945
                );
                expect_true!(
                    i_client_isolate.heap_mut().marking_state().is_unmarked(raw_source.base),
                    c"../../test/unittests/heap/shared-heap-unittest.cc",
                    c"i_client_isolate->heap()->marking_state()->IsUnmarked(raw_source)",
                    947
                );
                // Invoke the range write barrier on the client isolate.
                WriteBarrier::for_range(i_client_isolate.heap_mut(), raw_source.base, slot, slot.add(1));
                // The range write barrier should unconditionally mark the value.
                expect_true_2!(
                    i_client_isolate.heap_mut().marking_state().is_marked(raw_value.base),
                    c"../../test/unittests/heap/shared-heap-unittest.cc",
                    c"i_client_isolate->heap()->marking_state()->IsMarked(raw_value)",
                    954
                );
            },
        );
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::invoke_major_gc(self, isolate);
    }
}

pub static SHARED_HEAP_TEST_WRITE_BARRIER_FOR_RANGE_SHARED_HEAP_MARKING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_write_barrier_for_range_shared_heap_marking_test_test_info() {
    *SHARED_HEAP_TEST_WRITE_BARRIER_FOR_RANGE_SHARED_HEAP_MARKING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierForRange_SharedHeapMarking".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 919)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 919), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 919), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest>(TestFactoryImpl::<SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest>::new_shared_heap_test_write_barrier_for_range_shared_heap_marking_test())).0).release().cast())
    };
}

impl SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_WRITE_BARRIER_FOR_RANGE_SHARED_HEAP_MARKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestWriteBarrierForRangeSharedHeapMarkingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    pub sema_mutex_held: Ptr<Semaphore>,
    pub sema_done: Ptr<Semaphore>,
}

rt::derives!(PrepareSharedCanonicalTypeThread, base: ParkingThread);

impl PrepareSharedCanonicalTypeThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<PrepareSharedCanonicalTypeThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, sema_mutex_held: Ptr<Semaphore>, sema_done: Ptr<Semaphore>) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"PrepareSharedCanonicalTypeThread".p(), 0)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PREPARE_SHARED_CANONICAL_TYPE_THREAD_VTABLE));
        self.m().sema_mutex_held = sema_mutex_held;
        self.m().sema_done = sema_done;
    }

    #[inline]
    pub unsafe fn run(&self) {
        setup_client_isolate_and_run_callback(
            move |client_isolate: Ptr<v8_isolate::Isolate>, i_client_isolate: Ptr<Isolate>| {
                let _scope = rt::scoped(HandleScope::new(i_client_isolate));
                // Only start once the main thread holds the mutex, so that this call
                // is guaranteed to block on it.
                self.sema_mutex_held.wait();
                TypeCanonicalizer::prepare_for_canonical_type_id(
                    i_client_isolate,
                    CanonicalTypeIndex { base: TypeIndex { index: BLOCKING_TYPE_INDEX } },
                    SharedFlag::new(true),
                );
                self.sema_done.signal();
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
    type_info: ptr::null(),
    slots: PrepareSharedCanonicalTypeThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

/// Fails the process if the interaction below does not finish. The deadlocked
/// threads cannot report anything themselves, and a hung test would otherwise
/// only be caught by the test runner's global timeout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadlockWatchdogThread {
    pub base: Thread,
    pub sema_done: Ptr<Semaphore>,
}

rt::derives!(DeadlockWatchdogThread, base: Thread);

impl DeadlockWatchdogThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, sema_done: Ptr<Semaphore>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"DeadlockWatchdogThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(DEADLOCK_WATCHDOG_THREAD_VTABLE));
        self.m().sema_done = sema_done;
    }

    #[inline]
    pub unsafe fn run(&self) {
        if !self.sema_done.wait_for(Ptr::to(&mut TimeDelta::from_seconds(30))) {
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
    unsafe fn destroy(this: *mut DeadlockWatchdogThread) { DeadlockWatchdogThread::destroy(&*this) }
}

pub static DEADLOCK_WATCHDOG_THREAD_VTABLE: rt::Const<(rt::VTable<DeadlockWatchdogThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeadlockWatchdogThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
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

rt::derives!(SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest, base: TestJSSharedMemoryWithIsolate);

impl SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        check!(isolate.is_shared_space_isolate(), c"isolate->is_shared_space_isolate()");
        let local_isolate = isolate.main_thread_local_isolate();
        // Grow the shared rtts array once, so that the background thread's request
        // for a larger index gets past the fast path and has to take the mutex.
        TypeCanonicalizer::prepare_for_canonical_type_id(
            isolate,
            CanonicalTypeIndex { base: TypeIndex { index: PREPARED_TYPE_INDEX } },
            SharedFlag::new(true),
        );
        rt::object!(sema_mutex_held = Semaphore::construct(0));
        rt::object!(sema_done = Semaphore::construct(0));
        rt::scoped!(unique_ptr<PrepareSharedCanonicalTypeThread, default_delete<PrepareSharedCanonicalTypeThread>>, blocker = make_unique_prepare_shared_canonical_type_thread(sema_mutex_held, sema_done));
        check!(blocker.start(), c"blocker->Start()");
        rt::object!(watchdog = DeadlockWatchdogThread::construct(sema_done));
        check!(watchdog.start(), c"watchdog.Start()");
        {
            let _lock = rt::scoped(MutexGuard::new(isolate.wasm_shared_canonical_types_mutex()));
            sema_mutex_held.signal();
            // There is no way to observe that the other thread is blocked inside
            // base::Mutex::Lock, so give it a moment to get there. Losing this race
            // makes the test pass spuriously, never fail spuriously.
            OS::sleep(TimeDelta::from_milliseconds(200));
            // Waits for a global safepoint, which the blocked isolate cannot reach.
            isolate
                .heap_mut()
                .collect_garbage_shared(isolate.main_thread_local_heap(), GarbageCollectionReason::Testing);
        }
        blocker.parked_join_local_isolate(local_isolate);
        watchdog.join();
    }
}

pub static SHARED_HEAP_TEST_SHARED_CANONICAL_TYPES_MUTEX_IS_SAFEPOINT_AWARE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_test_shared_canonical_types_mutex_is_safepoint_aware_test_test_info() {
    *SHARED_HEAP_TEST_SHARED_CANONICAL_TYPES_MUTEX_IS_SAFEPOINT_AWARE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SharedCanonicalTypesMutexIsSafepointAware".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1024)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 1024), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 1024), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest>(TestFactoryImpl::<SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest>::new_shared_heap_test_shared_canonical_types_mutex_is_safepoint_aware_test())).0).release().cast())
    };
}

impl SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_TEST_SHARED_CANONICAL_TYPES_MUTEX_IS_SAFEPOINT_AWARE_TEST_VTABLE));
        // Regression test for b/538572369: wasm_shared_canonical_types_mutex is held
        // across shared-heap allocations in prepare_for_canonical_type_id and
        // create_map_for_type, so it has to be acquired in a parked state. A client
        // isolate blocked on it without parking never reaches the safepoint that a
        // concurrent shared GC waits for, and both threads hang.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedHeapTestSharedCanonicalTypesMutexIsSafepointAwareTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithEmptySharedHeapFlagsMixin {
    pub base: Test,
}

rt::derives!(WithEmptySharedHeapFlagsMixin, base: Test);

impl WithEmptySharedHeapFlagsMixin {
    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE));
        V8_FLAGS.empty_shared_heap.set(true);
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
        type_info: ptr::null(),
        slots: WithEmptySharedHeapFlagsMixinVtable {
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
pub struct SharedHeapEmptyTestFlagImplicationsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >,
}

rt::derives!(SharedHeapEmptyTestFlagImplicationsTest, base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>>);

impl SharedHeapEmptyTestFlagImplicationsTest {
    pub unsafe fn test_body(&self) {
        expect_true_5!(
            V8_FLAGS.empty_shared_heap,
            c"../../test/unittests/heap/shared-heap-unittest.cc",
            c"v8_flags.empty_shared_heap",
            1074
        );
        expect_true_5!(
            V8_FLAGS.shared_heap,
            c"../../test/unittests/heap/shared-heap-unittest.cc",
            c"v8_flags.shared_heap",
            1075
        );
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool_flag_value_2(FlagValues::SHARED_STRING_TABLE),
                expected_result: false
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/heap/shared-heap-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"v8_flags.shared_string_table".p(),
                    c"true".p(),
                    c"false".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    1076,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static SHARED_HEAP_EMPTY_TEST_FLAG_IMPLICATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_empty_test_flag_implications_test_test_info() {
    *SHARED_HEAP_EMPTY_TEST_FLAG_IMPLICATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapEmptyTest".p(), rt::zeroed!(allocator<i8>))).0), c"FlagImplications".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1073)).0), get_type_id_shared_heap_empty_test_platform(), SuiteApiResolverSharedHeapEmptyTestPlatform::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 1073), SuiteApiResolverSharedHeapEmptyTestPlatform::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 1073), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapEmptyTestFlagImplicationsTest>(TestFactoryImpl::<SharedHeapEmptyTestFlagImplicationsTest>::new_shared_heap_empty_test_flag_implications_test())).0).release().cast())
    };
}

impl SharedHeapEmptyTestFlagImplicationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::construct_shared_heap_empty_test_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_EMPTY_TEST_FLAG_IMPLICATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::destroy(self);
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
    type_info: ptr::null(),
    slots: SharedHeapEmptyTestFlagImplicationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTestEmptySharedHeapPassesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >,
}

rt::derives!(SharedHeapEmptyTestEmptySharedHeapPassesTest, base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>>);

impl SharedHeapEmptyTestEmptySharedHeapPassesTest {
    pub unsafe fn test_body(&self) {
        self.i_isolate().factory().new_fixed_array(10, AllocationType::Young, AllocationHint::new());
        self.i_isolate().factory().new_fixed_array(10, AllocationType::Old, AllocationHint::new());
        self.invoke_major_gc(self.i_isolate());
    }
}

pub static SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_PASSES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_shared_heap_empty_test_empty_shared_heap_passes_test_test_info() {
    *SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_PASSES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapEmptyTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptySharedHeapPasses".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1079)).0), get_type_id_shared_heap_empty_test_platform(), SuiteApiResolverSharedHeapEmptyTestPlatform::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 1079), SuiteApiResolverSharedHeapEmptyTestPlatform::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 1079), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapEmptyTestEmptySharedHeapPassesTest>(TestFactoryImpl::<SharedHeapEmptyTestEmptySharedHeapPassesTest>::new_shared_heap_empty_test_empty_shared_heap_passes_test())).0).release().cast())
    };
}

impl SharedHeapEmptyTestEmptySharedHeapPassesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::construct_shared_heap_empty_test_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_PASSES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::destroy(self);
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
    type_info: ptr::null(),
    slots: SharedHeapEmptyTestEmptySharedHeapPassesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTestEmptySharedHeapCrashesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >,
}

rt::derives!(SharedHeapEmptyTestEmptySharedHeapCrashesTest, base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>>);

impl SharedHeapEmptyTestEmptySharedHeapCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"{ i_isolate()->factory()->NewFixedArray(10, AllocationType::kSharedOld); InvokeMajorGC(i_isolate()); }".p(), t, c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 1091, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                self.i_isolate().factory().new_fixed_array(
                                    10,
                                    AllocationType::SharedOld,
                                    AllocationHint::new(),
                                );
                                self.invoke_major_gc(self.i_isolate());
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/shared-heap-unittest.cc".p(),
                        1091,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_CRASHES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_heap_empty_test_empty_shared_heap_crashes_test_test_info() {
    *SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_CRASHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedHeapEmptyTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptySharedHeapCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1085)).0), get_type_id_shared_heap_empty_test_platform(), SuiteApiResolverSharedHeapEmptyTestPlatform::get_set_up_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 1085), SuiteApiResolverSharedHeapEmptyTestPlatform::get_tear_down_case_or_suite(c"../../test/unittests/heap/shared-heap-unittest.cc".p(), 1085), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedHeapEmptyTestEmptySharedHeapCrashesTest>(TestFactoryImpl::<SharedHeapEmptyTestEmptySharedHeapCrashesTest>::new_shared_heap_empty_test_empty_shared_heap_crashes_test())).0).release().cast())
    };
}

impl SharedHeapEmptyTestEmptySharedHeapCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::construct_shared_heap_empty_test_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_HEAP_EMPTY_TEST_EMPTY_SHARED_HEAP_CRASHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::destroy(self);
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
    type_info: ptr::null(),
    slots: SharedHeapEmptyTestEmptySharedHeapCrashesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

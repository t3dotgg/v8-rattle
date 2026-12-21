// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/allocation-unittest.cc

use std::ptr;
use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{make_garbage_collected, make_garbage_collected_4};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::explicit_management::free_unreferenced_object;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::{HeapMarkingType, HeapOptions, HeapSweepingType};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::BasicMemberMovableSampledGCed;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{count, find_void, find_wrap_iter};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    UniquePtrCppgcAllocationTestAlignToDoubleWordFromAlignedTest,
    UniquePtrCppgcAllocationTestAlignToDoubleWordFromUnalignedTest,
    UniquePtrCppgcAllocationTestAllocationSamplerCompactionTest,
    UniquePtrCppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest,
    UniquePtrCppgcAllocationTestAllocationSamplerTest,
    UniquePtrCppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest,
    UniquePtrCppgcAllocationTestDoubleWordAlignedAllocationTest,
    UniquePtrCppgcAllocationTestLargeDoubleWordAlignedAllocationTest,
    UniquePtrCppgcAllocationTestLargePagesAreZeroedOutTest,
    UniquePtrCppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest,
    UniquePtrCppgcAllocationTestReuseMemoryFromFreelistTest, allocator, default_delete, make_shared, make_unique,
    shared_ptr, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::heap::cppgc_internal::globals::{AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::NormalPage;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_175_VALUE, SOURCE_LOCATION_IMPL_317_VALUE, SOURCE_LOCATION_IMPL_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_u32, cmp_helper_ne_large_sampled_object, cmp_helper_ne_void_ptrrtcvoid, cmp_helper_ne_void_void,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_cppgc_allocation_test;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq_2, expect_eq, expect_eq_2,
    expect_false_2, expect_ne, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTest {
    pub base: TestWithHeap,
}

rt::derives!(CppgcAllocationTest, base: TestWithHeap);

impl CppgcAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CPPGC_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTest),
    pub delete: unsafe fn(*mut CppgcAllocationTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTest),
    pub setup: unsafe fn(*mut CppgcAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_VTABLE: rt::Const<(rt::VTable<CppgcAllocationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CppgcAllocationTestVtable {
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
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatedArray {
    pub array: [i8; HeapAllocatedArray::ARRAY_SIZE as usize],
}

impl HeapAllocatedArray {
    #[inline]
    pub unsafe fn construct(&self) {
        for i in 0..Self::ARRAY_SIZE {
            *self.array.p().cast::<i8>().offset(i as isize).m() = (i % 128) as i8;
        }
    }

    #[inline]
    pub unsafe fn at(&self, i: usize) -> i8 { *self.array.p().cast::<i8>().add(i) }

    pub const ARRAY_SIZE: i32 = 1000;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest, base: CppgcAllocationTest);

impl CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest {
    pub unsafe fn test_body(&self) {
        // Allocate an object in the heap.
        let array = make_garbage_collected::<HeapAllocatedArray>(self.get_allocation_handle());
        // Sanity check of the contents in the heap.
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i32(c"0".p(), c"array->at(0)".p(), Ptr::to(&mut 0), Ptr::to(&mut array.at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        58,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i32(c"42".p(), c"array->at(42)".p(), Ptr::to(&mut 42), Ptr::to(&mut array.at(42))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        59,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i32(c"0".p(), c"array->at(128)".p(), Ptr::to(&mut 0), Ptr::to(&mut array.at(128))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        60,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i32(c"999 % 128".p(), c"array->at(999)".p(), Ptr::to(&mut (999 % 128)), Ptr::to(&mut array.at(999))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                    61,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"MakeGarbageCollectedPreservesPayload".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 52)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 52), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 52), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest>(TestFactoryImpl::<CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest>::new_cppgc_allocation_test_make_garbage_collected_preserves_payload_test())).0).release().cast())
    };
}

impl CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPPGC_ALLOCATION_TEST_MAKE_GARBAGE_COLLECTED_PRESERVES_PAYLOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest),
    pub setup: unsafe fn(
        *mut CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_MAKE_GARBAGE_COLLECTED_PRESERVES_PAYLOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestMakeGarbageCollectedPreservesPayloadTestVtable {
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
pub struct CppgcAllocationTestReuseMemoryFromFreelistTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestReuseMemoryFromFreelistTest, base: CppgcAllocationTest);

impl CppgcAllocationTestReuseMemoryFromFreelistTest {
    pub unsafe fn test_body(&self) {
        // Allocate 3 objects so that the address we look for below is not at the
        // start of the page.
        make_garbage_collected::<GCed>(self.get_allocation_handle());
        make_garbage_collected::<GCed>(self.get_allocation_handle());
        let p1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        // GC reclaims all objects. LABs are reset during the GC. Use a GC that does
        // not release memory back to the OS to ensure that memory is reused.
        Heap::from_mut(self.get_heap()).collect_garbage(GCConfig {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::Forced,
        });
        // Now the freed memory in the first GC should be reused. Allocating 3
        // objects again should suffice but allocating 5 to give the test some slack.
        let mut reused_memory_found = false;
        for _ in 0..5i32 {
            let p2 = make_garbage_collected::<GCed>(self.get_allocation_handle());
            if p1 == p2 {
                reused_memory_found = true;
                break;
            }
        }
        expect_true_2!(
            reused_memory_found,
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"reused_memory_found",
            87
        );
    }
}

pub static CPPGC_ALLOCATION_TEST_REUSE_MEMORY_FROM_FREELIST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_reuse_memory_from_freelist_test_test_info() {
    *CPPGC_ALLOCATION_TEST_REUSE_MEMORY_FROM_FREELIST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReuseMemoryFromFreelist".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 64)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 64), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 64), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestReuseMemoryFromFreelistTest>(TestFactoryImpl::<CppgcAllocationTestReuseMemoryFromFreelistTest>::new_cppgc_allocation_test_reuse_memory_from_freelist_test())).0).release().cast())
    };
}

impl CppgcAllocationTestReuseMemoryFromFreelistTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPPGC_ALLOCATION_TEST_REUSE_MEMORY_FROM_FREELIST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestReuseMemoryFromFreelistTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest),
    pub setup: unsafe fn(*mut CppgcAllocationTestReuseMemoryFromFreelistTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_REUSE_MEMORY_FROM_FREELIST_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestReuseMemoryFromFreelistTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestReuseMemoryFromFreelistTestVtable {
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
pub struct CallbackInCtor {
    pub _empty: u8,
}

impl CallbackInCtor {
    #[inline]
    pub unsafe fn new(
        callback: CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure,
    ) -> Self {
        let this = Self { _empty: 0 };
        callback.call();
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest, base: CppgcAllocationTest);

impl CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected_4::<CallbackInCtor, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure {
                this_: self.p(),
            }),
        );
        expect_false_2!(
            HeapObjectHeader::from_object_mut(obj.cast()).is_free::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"HeapObjectHeader::FromObject(obj).IsFree()",
            106
        );
    }
}

pub static CPPGC_ALLOCATION_TEST_CONSERVATIVE_GC_DURING_ALLOCATION_DOES_NOT_RECLAIM_OBJECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_conservative_gc_during_allocation_does_not_reclaim_object_test_test_info() {
    *CPPGC_ALLOCATION_TEST_CONSERVATIVE_GC_DURING_ALLOCATION_DOES_NOT_RECLAIM_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConservativeGCDuringAllocationDoesNotReclaimObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 103)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 103), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest>(TestFactoryImpl::<CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest>::new_cppgc_allocation_test_conservative_gc_during_allocation_does_not_reclaim_object_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure {
    pub this_: Ptr<CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest>,
}

impl CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.conservative_gc(); }
}

impl CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CPPGC_ALLOCATION_TEST_CONSERVATIVE_GC_DURING_ALLOCATION_DOES_NOT_RECLAIM_OBJECT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest),
    pub setup: unsafe fn(
        *mut CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_CONSERVATIVE_GC_DURING_ALLOCATION_DOES_NOT_RECLAIM_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestConservativeGCDuringAllocationDoesNotReclaimObjectTestVtable {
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

// The test below requires that a large object is reused in the GC. This only
// reliably works on 64-bit builds using caged heap. On 32-bit builds large
// objects are mapped in individually and returned to the OS as a whole on
// reclamation.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectCheckingPayloadForZeroMemory {
    pub data: [i8; LargeObjectCheckingPayloadForZeroMemory::DATA_SIZE],
}

impl LargeObjectCheckingPayloadForZeroMemory {
    pub const DATA_SIZE: usize = LARGE_OBJECT_SIZE_THRESHOLD + 1;

    #[inline]
    pub unsafe fn construct(&self) {
        for i in 0..Self::DATA_SIZE {
            expect_eq_2!(
                Ptr::to(&mut 0),
                self.data.p().cast::<i8>().add(i),
                i32,
                i8,
                c"0",
                c"data[i]",
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
                124
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { *DESTRUCTOR_CALLS.p().m() = (*DESTRUCTOR_CALLS.p()).wrapping_add(1); }
}

pub static DESTRUCTOR_CALLS: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestLargePagesAreZeroedOutTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestLargePagesAreZeroedOutTest, base: CppgcAllocationTest);

impl CppgcAllocationTestLargePagesAreZeroedOutTest {
    pub unsafe fn test_body(&self) {
        *DESTRUCTOR_CALLS.p().m() = 0;
        let initial_object =
            make_garbage_collected::<LargeObjectCheckingPayloadForZeroMemory>(self.get_allocation_handle());
        rt::memset_inline(
            initial_object.data.p().cast::<rt::c_void>(),
            0xffi32,
            LargeObjectCheckingPayloadForZeroMemory::DATA_SIZE,
        );
        // GC ignores stack and thus frees the object.
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALLS.p(),
            u32,
            usize,
            c"1u",
            c"LargeObjectCheckingPayloadForZeroMemory::destructor_calls",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            144
        );
        let new_object =
            make_garbage_collected::<LargeObjectCheckingPayloadForZeroMemory>(self.get_allocation_handle());
        // If the following check fails, then the GC didn't reuse the underlying page
        // and the test doesn't check anything.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<LargeObjectCheckingPayloadForZeroMemory>, Ptr<LargeObjectCheckingPayloadForZeroMemory>, ()>(c"initial_object".p(), c"new_object".p(), initial_object.p(), new_object.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                    150,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_LARGE_PAGES_ARE_ZEROED_OUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_large_pages_are_zeroed_out_test_test_info() {
    *CPPGC_ALLOCATION_TEST_LARGE_PAGES_ARE_ZEROED_OUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargePagesAreZeroedOut".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 135)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 135), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 135), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestLargePagesAreZeroedOutTest>(TestFactoryImpl::<CppgcAllocationTestLargePagesAreZeroedOutTest>::new_cppgc_allocation_test_large_pages_are_zeroed_out_test())).0).release().cast())
    };
}

impl CppgcAllocationTestLargePagesAreZeroedOutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPPGC_ALLOCATION_TEST_LARGE_PAGES_ARE_ZEROED_OUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestLargePagesAreZeroedOutTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest),
    pub setup: unsafe fn(*mut CppgcAllocationTestLargePagesAreZeroedOutTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_LARGE_PAGES_ARE_ZEROED_OUT_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestLargePagesAreZeroedOutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestLargePagesAreZeroedOutTestVtable {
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

pub const DOUBLE_WORD: usize = 2 * size_of::<Ptr<rt::c_void>>();

pub const WORD: usize = size_of::<Ptr<rt::c_void>>();

pub static WORD_STATIC: rt::Const<usize> = rt::Const::new(WORD);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct DoubleWordAligned {
    pub _empty: [u8; 16],
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct LargeDoubleWordAligned {
    pub vptr: Ptr<rt::Table>,
    pub array: [i8; LARGE_OBJECT_SIZE_THRESHOLD],
}

impl LargeDoubleWordAligned {
    #[inline]
    pub unsafe fn construct(&self) { self.m().vptr = Ptr::new(rt::table!(LARGE_DOUBLE_WORD_ALIGNED_VTABLE)); }

    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeDoubleWordAlignedVtable {
    pub trace: unsafe fn(*const LargeDoubleWordAligned, *mut Visitor),
}

pub static LARGE_DOUBLE_WORD_ALIGNED_VTABLE: rt::Const<(rt::VTable<LargeDoubleWordAlignedVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LargeDoubleWordAlignedVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
    },));

rt::derives!(LargeDoubleWordAligned as GarbageCollected<LargeDoubleWordAligned>);

rt::forward!(LargeDoubleWordAligned as Trace: trace(&self, p1: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPadding {
    /// Gets allocated in using RegularSpaceType::Normal4.
    pub base_size: [i8; 128],
    pub padding: [i8; 16],
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct AlignedCustomPadding {
    /// Gets allocated in using RegularSpaceType::Normal4.
    pub base_size: [i8; 128],
    pub padding: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestDoubleWordAlignedAllocationTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestDoubleWordAlignedAllocationTest, base: CppgcAllocationTest);

impl CppgcAllocationTestDoubleWordAlignedAllocationTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<DoubleWordAligned>(self.get_allocation_handle());
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut (gced.raw() as usize & ALIGNMENT_MASK)),
            u32,
            usize,
            c"0u",
            c"reinterpret_cast<uintptr_t>(gced) & kAlignmentMask",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            195
        );
    }
}

pub static CPPGC_ALLOCATION_TEST_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_double_word_aligned_allocation_test_test_info() {
    *CPPGC_ALLOCATION_TEST_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoubleWordAlignedAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 192), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestDoubleWordAlignedAllocationTest>(TestFactoryImpl::<CppgcAllocationTestDoubleWordAlignedAllocationTest>::new_cppgc_allocation_test_double_word_aligned_allocation_test())).0).release().cast())
    };
}

pub const ALIGNMENT_MASK: usize = DOUBLE_WORD - 1;

impl CppgcAllocationTestDoubleWordAlignedAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPPGC_ALLOCATION_TEST_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestDoubleWordAlignedAllocationTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest),
    pub setup: unsafe fn(*mut CppgcAllocationTestDoubleWordAlignedAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestDoubleWordAlignedAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestDoubleWordAlignedAllocationTestVtable {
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
pub struct CppgcAllocationTestLargeDoubleWordAlignedAllocationTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestLargeDoubleWordAlignedAllocationTest, base: CppgcAllocationTest);

impl CppgcAllocationTestLargeDoubleWordAlignedAllocationTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<LargeDoubleWordAligned>(self.get_allocation_handle());
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut (gced.raw() as usize & TEST_BODY_ALIGNMENT_MASK)),
            u32,
            usize,
            c"0u",
            c"reinterpret_cast<uintptr_t>(gced) & kAlignmentMask",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            202
        );
    }
}

pub static CPPGC_ALLOCATION_TEST_LARGE_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_large_double_word_aligned_allocation_test_test_info() {
    *CPPGC_ALLOCATION_TEST_LARGE_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargeDoubleWordAlignedAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 198)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 198), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 198), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestLargeDoubleWordAlignedAllocationTest>(TestFactoryImpl::<CppgcAllocationTestLargeDoubleWordAlignedAllocationTest>::new_cppgc_allocation_test_large_double_word_aligned_allocation_test())).0).release().cast())
    };
}

pub const TEST_BODY_ALIGNMENT_MASK: usize = DOUBLE_WORD - 1;

impl CppgcAllocationTestLargeDoubleWordAlignedAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPPGC_ALLOCATION_TEST_LARGE_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestLargeDoubleWordAlignedAllocationTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest),
    pub setup:
        unsafe fn(*mut CppgcAllocationTestLargeDoubleWordAlignedAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_LARGE_DOUBLE_WORD_ALIGNED_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestLargeDoubleWordAlignedAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestLargeDoubleWordAlignedAllocationTestVtable {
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
pub struct CppgcAllocationTestAlignToDoubleWordFromUnalignedTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestAlignToDoubleWordFromUnalignedTest, base: CppgcAllocationTest);

impl CppgcAllocationTestAlignToDoubleWordFromUnalignedTest {
    pub unsafe fn test_body(&self) {
        // The address from which the next object can be allocated, i.e. the end of
        // |padding_object|, should not be double-word aligned. Allocate extra objects
        // to ensure padding in case payload start is 16-byte aligned.
        const { assert!((size_of::<HeapObjectHeader>() + size_of::<CustomPadding>()) % DOUBLE_WORD == WORD) };
        let mut padding_object: Ptr<rt::c_void> = Ptr::null();
        if NormalPage::payload_size() % DOUBLE_WORD == 0 {
            padding_object = make_garbage_collected::<CustomPadding>(self.get_allocation_handle()).cast();
            assert_eq_2!(
                WORD_STATIC.p(),
                Ptr::to(
                    &mut ((padding_object.raw() as usize).wrapping_add(size_of::<CustomPadding>())
                        & CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK)
                ),
                usize,
                usize,
                c"kWord",
                c"(reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject)) & kAlignmentMask",
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
                219
            );
        }
        let aligned_object = make_garbage_collected::<AlignedCustomPadding>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut (aligned_object.raw() as usize
                    & CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK)
            ),
            u32,
            usize,
            c"0u",
            c"reinterpret_cast<uintptr_t>(aligned_object) & kAlignmentMask",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            224
        );
        if !padding_object.is_null() {
            // Test only yielded a reliable result if objects are adjacent to each
            // other.
            assert_eq_2!(
                Ptr::to(
                    &mut (padding_object.raw() as usize)
                        .wrapping_add(size_of::<CustomPadding>())
                        .wrapping_add(size_of::<HeapObjectHeader>())
                ),
                Ptr::to(&mut (aligned_object.raw() as usize)),
                usize,
                usize,
                c"reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject) + sizeof(HeapObjectHeader)",
                c"reinterpret_cast<uintptr_t>(aligned_object)",
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
                230
            );
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_align_to_double_word_from_unaligned_test_test_info() {
    *CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AlignToDoubleWordFromUnaligned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 205), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestAlignToDoubleWordFromUnalignedTest>(TestFactoryImpl::<CppgcAllocationTestAlignToDoubleWordFromUnalignedTest>::new_cppgc_allocation_test_align_to_double_word_from_unaligned_test())).0).release().cast())
    };
}

pub const CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK: usize =
    DOUBLE_WORD - 1;

impl CppgcAllocationTestAlignToDoubleWordFromUnalignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAlignToDoubleWordFromUnalignedTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest),
    pub setup:
        unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromUnalignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_UNALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestAlignToDoubleWordFromUnalignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestAlignToDoubleWordFromUnalignedTestVtable {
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
pub struct CppgcAllocationTestAlignToDoubleWordFromAlignedTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestAlignToDoubleWordFromAlignedTest, base: CppgcAllocationTest);

impl CppgcAllocationTestAlignToDoubleWordFromAlignedTest {
    pub unsafe fn test_body(&self) {
        // The address from which the next object can be allocated, i.e. the end of
        // |padding_object|, should be double-word aligned. Allocate extra objects to
        // ensure padding in case payload start is 8-byte aligned.
        const { assert!((size_of::<HeapObjectHeader>() + size_of::<CustomPadding>()) % DOUBLE_WORD == WORD) };
        let mut padding_object: Ptr<rt::c_void> = Ptr::null();
        if NormalPage::payload_size() % DOUBLE_WORD == WORD {
            padding_object = make_garbage_collected::<CustomPadding>(self.get_allocation_handle()).cast();
            assert_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(
                    &mut ((padding_object.raw() as usize).wrapping_add(size_of::<CustomPadding>())
                        & CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK)
                ),
                u32,
                usize,
                c"0u",
                c"(reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject)) & kAlignmentMask",
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
                248
            );
        }
        let aligned_object = make_garbage_collected::<AlignedCustomPadding>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut (aligned_object.raw() as usize
                    & CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK)
            ),
            u32,
            usize,
            c"0u",
            c"reinterpret_cast<uintptr_t>(aligned_object) & kAlignmentMask",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            253
        );
        if !padding_object.is_null() {
            // Test only yielded a reliable result if objects are adjacent to each
            // other.
            assert_eq_2!(
                Ptr::to(
                    &mut (padding_object.raw() as usize)
                        .wrapping_add(size_of::<CustomPadding>())
                        .wrapping_add(2 * size_of::<HeapObjectHeader>())
                ),
                Ptr::to(&mut (aligned_object.raw() as usize)),
                usize,
                usize,
                c"reinterpret_cast<uintptr_t>(padding_object) + sizeof(PaddingObject) + 2 * sizeof(HeapObjectHeader)",
                c"reinterpret_cast<uintptr_t>(aligned_object)",
                c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
                259
            );
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_align_to_double_word_from_aligned_test_test_info() {
    *CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AlignToDoubleWordFromAligned".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 234), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestAlignToDoubleWordFromAlignedTest>(TestFactoryImpl::<CppgcAllocationTestAlignToDoubleWordFromAlignedTest>::new_cppgc_allocation_test_align_to_double_word_from_aligned_test())).0).release().cast())
    };
}

pub const CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_TEST_BODY_ALIGNMENT_MASK: usize =
    DOUBLE_WORD - 1;

impl CppgcAllocationTestAlignToDoubleWordFromAlignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAlignToDoubleWordFromAlignedTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest),
    pub setup:
        unsafe fn(*mut CppgcAllocationTestAlignToDoubleWordFromAlignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_ALIGN_TO_DOUBLE_WORD_FROM_ALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestAlignToDoubleWordFromAlignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestAlignToDoubleWordFromAlignedTestVtable {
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
pub struct TestAllocationSampler {
    pub base: AllocationSampler,
    pub sample_interval: usize,
    pub allocations: vector<TestAllocationSamplerAllocation, allocator<TestAllocationSamplerAllocation>>,
    pub freed: vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>,
}

rt::derives!(TestAllocationSampler, base: AllocationSampler);

impl TestAllocationSampler {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: AllocationSampler::new(),
            sample_interval: 0,
            allocations: vector::new(),
            freed: vector::new(),
        };
        this.vptr = Ptr::new(rt::table!(TEST_ALLOCATION_SAMPLER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_ALLOCATION_SAMPLER_VTABLE));
        self.freed.destroy();
        self.allocations.destroy();
        AllocationSampler::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocationSamplerAllocation {
    pub address: Ptr<rt::c_void>,
    pub size: usize,
}

impl TestAllocationSampler {
    #[inline]
    pub unsafe fn get_sample_interval(&self) -> usize { self.sample_interval }

    #[inline]
    pub unsafe fn on_allocated(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        self.allocations.push_back_move(TestAllocationSamplerAllocation { address, size });
        true
    }

    #[inline]
    pub unsafe fn on_freed(&self, address: Ptr<rt::c_void>) { self.freed.push_back_copy(address); }

    #[inline]
    pub unsafe fn on_move(&self, from: Ptr<rt::c_void>, to: Ptr<rt::c_void>, size: usize) -> bool {
        self.on_freed(from);
        self.on_allocated(to, size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocationSamplerVtable {
    pub destroy: unsafe fn(*mut TestAllocationSampler),
    pub delete: unsafe fn(*mut TestAllocationSampler),
    pub get_sample_interval: unsafe fn(*const TestAllocationSampler) -> usize,
    pub on_allocated: unsafe fn(*mut TestAllocationSampler, *mut rt::c_void, usize) -> bool,
    pub on_freed: unsafe fn(*mut TestAllocationSampler, *mut rt::c_void),
    pub on_move: unsafe fn(*mut TestAllocationSampler, *mut rt::c_void, *mut rt::c_void, usize) -> bool,
}

impl rt::Destroy for TestAllocationSampler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestAllocationSampler) { TestAllocationSampler::destroy(&*this) }
}

pub static TEST_ALLOCATION_SAMPLER_VTABLE: rt::Const<(rt::VTable<TestAllocationSamplerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestAllocationSamplerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_sample_interval: |p0| unsafe { (*p0).get_sample_interval() },
            on_allocated: |p0, p1, p2| unsafe { (*p0).on_allocated(Ptr::new(p1), p2) },
            on_freed: |p0, p1| unsafe { (*p0).on_freed(Ptr::new(p1)) },
            on_move: |p0, p1, p2, p3| unsafe { (*p0).on_move(Ptr::new(p1), Ptr::new(p2), p3) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampledObject {
    pub data: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeSampledObject {
    pub data: [i8; LARGE_OBJECT_SIZE_THRESHOLD + 1024],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestAllocationSamplerTest, base: CppgcAllocationTest);

impl CppgcAllocationTestAllocationSamplerTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TestAllocationSampler, sampler = TestAllocationSampler::new());
        sampler.sample_interval = 1024; // Clamp LAB to 1KB.
        rt::scoped!(shared_ptr<TestPlatform>, platform = make_shared::<TestPlatform>());
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        options.allocation_sampler = sampler.p().cast();
        rt::scoped!(unique_ptr<heap::Heap, default_delete<heap::Heap>>, heap = heap::Heap::create(shared_ptr::from_shared_ptr_copy(platform), Ptr::to(&mut rt::scoped(HeapOptions::new_move(options.p())).0)));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut sampler.allocations.size()),
            u32,
            usize,
            c"0u",
            c"sampler.allocations.size()",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            307
        );
        // Allocate an object in regular space, which triggers a clamped LAB refill
        // and samples the object crossing the LAB boundary.
        let obj1 = make_garbage_collected::<SampledObject>(heap.get_allocation_handle());
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            obj1.p(),
            SampledObject,
            c"obj1",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            312
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_usize_u32(c"sampler.allocations.size()".p(), c"1u".p(), Ptr::to(&mut sampler.allocations.size()), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                            313,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<SampledObject>(c"obj1".p(), c"sampler.allocations[0].address".p(), obj1.p(), sampler.allocations.index_mut(0).address.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        314,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (size_of::<SampledObject>() + size_of::<HeapObjectHeader>())),
            sampler.allocations.index_mut(0).size.p(),
            usize,
            usize,
            c"sizeof(SampledObject) + sizeof(HeapObjectHeader)",
            c"sampler.allocations[0].size",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            316
        );
        // Allocate a large object (> LARGE_OBJECT_SIZE_THRESHOLD).
        let prev_allocations = sampler.allocations.size();
        let large_obj = make_garbage_collected::<LargeSampledObject>(heap.get_allocation_handle());
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            large_obj.p(),
            LargeSampledObject,
            c"large_obj",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            322
        );
        expect_eq!(
            Ptr::to(&mut sampler.allocations.size()),
            Ptr::to(&mut prev_allocations.wrapping_add(1)),
            usize,
            usize,
            c"sampler.allocations.size()",
            c"prev_allocations + 1",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            323
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<LargeSampledObject>(c"large_obj".p(), c"sampler.allocations.back().address".p(), large_obj.p(), sampler.allocations.back_mut().address.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        324,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (size_of::<LargeSampledObject>() + size_of::<HeapObjectHeader>())),
            sampler.allocations.back_mut().size.p(),
            usize,
            usize,
            c"sizeof(LargeSampledObject) + sizeof(HeapObjectHeader)",
            c"sampler.allocations.back().size",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            326
        );
        // Allocate a large object that is kept alive through GC.
        rt::object!(
            surviving_obj =
                BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::construct_large_sampled_object(
                    make_garbage_collected::<LargeSampledObject>(heap.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_317_VALUE.p() })
                )
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_large_sampled_object(c"nullptr".p(), c"surviving_obj".p(), Ptr::to(&mut Ptr::null()), surviving_obj));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        331,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<LargeSampledObject>(c"surviving_obj.Get()".p(), c"sampler.allocations.back().address".p(), Ptr::to(&mut surviving_obj.get()), sampler.allocations.back_mut().address.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        332,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Trigger GC to verify unreachable objects notify on_freed, while reachable
        // objects remain alive.
        heap.force_garbage_collection_slow(c"Testing".p(), c"Testing".p(), EmbedderStackState::NoHeapPointers);
        expect_true!(
            !eq_wrap_iter(
                find_void(sampler.freed.begin_mut(), sampler.freed.end_mut(), obj1.p()),
                sampler.freed.end_mut()
            ),
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"std::find(sampler.freed.begin(), sampler.freed.end(), obj1) != sampler.freed.end()",
            339
        );
        expect_true!(
            !eq_wrap_iter(
                find_void(sampler.freed.begin_mut(), sampler.freed.end_mut(), large_obj.p()),
                sampler.freed.end_mut()
            ),
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"std::find(sampler.freed.begin(), sampler.freed.end(), large_obj) != sampler.freed.end()",
            341
        );
        expect_true!(
            eq_wrap_iter(
                find_void(sampler.freed.begin_mut(), sampler.freed.end_mut(), Ptr::to(&mut surviving_obj.get())),
                sampler.freed.end_mut()
            ),
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"std::find(sampler.freed.begin(), sampler.freed.end(), surviving_obj.Get()) == sampler.freed.end()",
            343
        );
        // Clear root and trigger second GC. The object should now be freed.
        let surviving_address = surviving_obj.get().cast::<rt::c_void>();
        surviving_obj.clear();
        heap.force_garbage_collection_slow(c"Testing".p(), c"Testing".p(), EmbedderStackState::NoHeapPointers);
        expect_true!(
            !eq_wrap_iter(
                find_wrap_iter::<_, _, *mut rt::c_void>(
                    sampler.freed.begin_mut(),
                    sampler.freed.end_mut(),
                    surviving_address.p()
                ),
                sampler.freed.end_mut()
            ),
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"std::find(sampler.freed.begin(), sampler.freed.end(), surviving_address) != sampler.freed.end()",
            351
        );
        // Explicitly freeing a sampled object should immediately notify on_freed and
        // remove it from tracked objects.
        let explicitly_freed_obj = make_garbage_collected::<LargeSampledObject>(heap.get_allocation_handle());
        let explicitly_freed_address = explicitly_freed_obj.cast::<rt::c_void>();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"explicitly_freed_address".p(), c"sampler.allocations.back().address".p(), explicitly_freed_address.p(), sampler.allocations.back_mut().address.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        358,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        sampler.freed.clear();
        free_unreferenced_object(heap.get_heap_handle(), explicitly_freed_obj);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count(sampler.freed.begin_mut(), sampler.freed.end_mut(), explicitly_freed_address.p())),
            i32,
            isize,
            c"1",
            c"std::count(sampler.freed.begin(), sampler.freed.end(), explicitly_freed_address)",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            362
        );
        sampler.freed.clear();
        heap.force_garbage_collection_slow(c"Testing".p(), c"Testing".p(), EmbedderStackState::NoHeapPointers);
        expect_true!(
            sampler.freed.empty(),
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"sampler.freed.empty()",
            366
        );
        // Allocate an object that stays alive until heap destruction.
        rt::object!(
            teardown_obj =
                BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::construct_large_sampled_object(
                    make_garbage_collected::<LargeSampledObject>(heap.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_175_VALUE.p() })
                )
        );
        let teardown_address = teardown_obj.get().cast::<rt::c_void>();
        expect_true!(
            eq_wrap_iter(
                find_wrap_iter::<_, _, *mut rt::c_void>(
                    sampler.freed.begin_mut(),
                    sampler.freed.end_mut(),
                    teardown_address.p()
                ),
                sampler.freed.end_mut()
            ),
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"std::find(sampler.freed.begin(), sampler.freed.end(), teardown_address) == sampler.freed.end()",
            373
        );
        // Destroy the heap. Remaining sampled objects should notify on_freed.
        heap.reset::<(), (), (), ()>(Ptr::null());
        expect_true_2!(
            !eq_wrap_iter(
                find_wrap_iter::<_, _, *mut rt::c_void>(
                    sampler.freed.begin_mut(),
                    sampler.freed.end_mut(),
                    teardown_address.p()
                ),
                sampler.freed.end_mut()
            ),
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"std::find(sampler.freed.begin(), sampler.freed.end(), teardown_address) != sampler.freed.end()",
            378
        );
    }
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_allocation_sampler_test_test_info() {
    *CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocationSampler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 299)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 299), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 299), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestAllocationSamplerTest>(TestFactoryImpl::<CppgcAllocationTestAllocationSamplerTest>::new_cppgc_allocation_test_allocation_sampler_test())).0).release().cast())
    };
}

impl CppgcAllocationTestAllocationSamplerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest),
    pub setup: unsafe fn(*mut CppgcAllocationTestAllocationSamplerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestAllocationSamplerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestAllocationSamplerTestVtable {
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
pub struct CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest, base: CppgcAllocationTest);

impl CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TestAllocationSampler, sampler = TestAllocationSampler::new());
        sampler.sample_interval = 1024;
        rt::scoped!(shared_ptr<TestPlatform>, platform = make_shared::<TestPlatform>());
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        options.allocation_sampler = sampler.p().cast();
        rt::scoped!(unique_ptr<heap::Heap, default_delete<heap::Heap>>, heap = heap::Heap::create(shared_ptr::from_shared_ptr_copy(platform), Ptr::to(&mut rt::scoped(HeapOptions::new_move(options.p())).0)));
        // Allocating an object in normal space larger than sample_interval should
        // succeed without infinite recursion or crashing, and clamp LAB
        // appropriately.
        let obj = make_garbage_collected::<LargeNormalObject>(heap.get_allocation_handle());
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            obj.p(),
            LargeNormalObject,
            c"obj",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            399
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_usize_u32(c"sampler.allocations.size()".p(), c"1u".p(), Ptr::to(&mut sampler.allocations.size()), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                            400,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<LargeNormalObject>(c"obj".p(), c"sampler.allocations.back().address".p(), obj.p(), sampler.allocations.back_mut().address.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                    401,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_OBJECT_LARGER_THAN_SAMPLE_INTERVAL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_allocation_sampler_object_larger_than_sample_interval_test_test_info() {
    *CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_OBJECT_LARGER_THAN_SAMPLE_INTERVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocationSamplerObjectLargerThanSampleInterval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 381)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 381), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 381), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest>(TestFactoryImpl::<CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest>::new_cppgc_allocation_test_allocation_sampler_object_larger_than_sample_interval_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeNormalObject {
    pub data: [i8; 2048],
}

impl CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_OBJECT_LARGER_THAN_SAMPLE_INTERVAL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest),
    pub setup: unsafe fn(
        *mut CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_OBJECT_LARGER_THAN_SAMPLE_INTERVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestAllocationSamplerObjectLargerThanSampleIntervalTestVtable {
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
pub struct CompactableCustomSpaceForSampler {
    pub base: CustomSpace<CompactableCustomSpaceForSampler>,
}

rt::derives!(CompactableCustomSpaceForSampler, base: CustomSpace<CompactableCustomSpaceForSampler>);

impl CompactableCustomSpaceForSampler {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.vptr = Ptr::new(rt::table!(COMPACTABLE_CUSTOM_SPACE_FOR_SAMPLER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<CompactableCustomSpaceForSamplerVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { CustomSpace::<Self>::destroy(self); }

    pub const SPACE_INDEX: CustomSpaceIndex = CustomSpaceIndex { value: 0 };

    pub const SUPPORTS_COMPACTION: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpaceForSamplerVtable {
    pub destroy: unsafe fn(*mut CompactableCustomSpaceForSampler),
    pub delete: unsafe fn(*mut CompactableCustomSpaceForSampler),
    pub get_custom_space_index: unsafe fn(*const CompactableCustomSpaceForSampler) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const CompactableCustomSpaceForSampler) -> bool,
}

pub static COMPACTABLE_CUSTOM_SPACE_FOR_SAMPLER_VTABLE: rt::Const<(
    rt::VTable<CompactableCustomSpaceForSamplerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompactableCustomSpaceForSamplerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_custom_space_index: |p0| unsafe {
            Ptr::new(p0 as *mut CustomSpace<CompactableCustomSpaceForSampler>)
                .get_custom_space_index_compactable_custom_space_for_sampler()
        },
        is_compactable: |p0| unsafe {
            Ptr::new(p0 as *mut CustomSpace<CompactableCustomSpaceForSampler>)
                .is_compactable::<{ CompactableCustomSpaceForSampler::SUPPORTS_COMPACTION }>()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovableSampledGCed {
    pub id: usize,
}

impl MovableSampledGCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { id: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovableSampledHolder {
    pub objects: [BasicMemberMovableSampledGCed; 2],
}

impl MovableSampledHolder {
    #[inline]
    pub unsafe fn construct(&self, allocation_handle: Ptr<AllocationHandle>) {
        self.m().objects = [BasicMemberMovableSampledGCed::new(), BasicMemberMovableSampledGCed::new()];
        self.objects[0].assign_ptr(make_garbage_collected::<MovableSampledGCed>(allocation_handle));
        self.objects[1].assign_ptr(make_garbage_collected::<MovableSampledGCed>(allocation_handle));
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        for i in 0..2i32 {
            visitor.trace_3(self.objects.p().cast::<BasicMemberMovableSampledGCed>().offset(i as isize));
            visitor.register_movable_reference(
                self.objects.p().cast::<BasicMemberMovableSampledGCed>().offset(i as isize).get_slot_for_testing(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerCompactionTest {
    pub base: CppgcAllocationTest,
}

rt::derives!(CppgcAllocationTestAllocationSamplerCompactionTest, base: CppgcAllocationTest);

impl CppgcAllocationTestAllocationSamplerCompactionTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(TestAllocationSampler, sampler = TestAllocationSampler::new());
        sampler.sample_interval = size_of::<MovableSampledGCed>();
        rt::scoped!(shared_ptr<TestPlatform>, platform = make_shared::<TestPlatform>());
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        options.allocation_sampler = sampler.p().cast();
        options.custom_spaces.emplace_back_with_arg::<unique_ptr<
            CompactableCustomSpaceForSampler,
            default_delete<CompactableCustomSpaceForSampler>,
        >, Ptr<
            unique_ptr<CompactableCustomSpaceForSampler, default_delete<CompactableCustomSpaceForSampler>>,
        >>(Ptr::to(
            &mut rt::scoped(make_unique::<
                _,
                unique_ptr<CompactableCustomSpaceForSampler, default_delete<CompactableCustomSpaceForSampler>>,
            >(CompactableCustomSpaceForSampler::new()))
            .0,
        ));
        rt::scoped!(unique_ptr<heap::Heap, default_delete<heap::Heap>>, heap = heap::Heap::create(shared_ptr::from_shared_ptr_copy(platform), Ptr::to(&mut rt::scoped(HeapOptions::new_move(options.p())).0)));
        rt::object!(
            holder = BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::construct_movable_sampled_holder(
                make_garbage_collected_4::<MovableSampledHolder, _, _>(
                    heap.get_allocation_handle(),
                    heap.get_allocation_handle()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() })
            )
        );
        let first_address = holder.objects[0].get().cast::<rt::c_void>();
        let original_address = holder.objects[1].get().cast::<rt::c_void>();
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void_ptrrtcvoid(c"nullptr".p(), c"original_address".p(), Ptr::to(&mut Ptr::null()), original_address.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        456,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void_void(c"first_address".p(), c"original_address".p(), first_address.p(), original_address.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        457,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"original_address".p(), c"sampler.allocations.back().address".p(), original_address.p(), sampler.allocations.back_mut().address.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        458,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let expected_size = sampler.allocations.back_mut().size;
        // Start incremental GC with compaction enabled, free objects[0], and compact
        // so that objects[1] is relocated to objects[0]'s former address.
        let internal_heap = Heap::from_mut(heap.get());
        let compactor = internal_heap.compactor();
        compactor.enable_for_next_gc_for_testing();
        compactor.initialize_if_should_compact(HeapMarkingType::Incremental, EmbedderStackState::NoHeapPointers);
        internal_heap.start_incremental_garbage_collection(GCConfig::precise_incremental_config());
        holder.objects[0].assign_ptrrtcvoid(Ptr::null());
        internal_heap.marker().finish_marking(EmbedderStackState::NoHeapPointers);
        internal_heap.get_marker_ref_for_testing().reset::<(), (), (), ()>(Ptr::null());
        internal_heap.filter_sampled_objects();
        let compactable_space_handling = compactor.compact_spaces_if_enabled();
        internal_heap.sweeper_mut().start(SweepingConfig {
            sweeping_type: HeapSweepingType::Atomic,
            compactable_space_handling,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
        });
        internal_heap.sweeper_mut().finish_if_running();
        let current_address = holder.objects[1].get().cast::<rt::c_void>();
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void_void(c"current_address".p(), c"original_address".p(), current_address.p(), original_address.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        480,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"current_address".p(), c"first_address".p(), current_address.p(), first_address.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        481,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true!(
            !eq_wrap_iter(
                find_wrap_iter::<_, _, *mut rt::c_void>(
                    sampler.freed.begin_mut(),
                    sampler.freed.end_mut(),
                    original_address.p()
                ),
                sampler.freed.end_mut()
            ),
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"std::find(sampler.freed.begin(), sampler.freed.end(), original_address) != sampler.freed.end()",
            483
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"current_address".p(), c"sampler.allocations.back().address".p(), current_address.p(), sampler.allocations.back_mut().address.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(),
                        484,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            expected_size.p(),
            sampler.allocations.back_mut().size.p(),
            usize,
            usize,
            c"expected_size",
            c"sampler.allocations.back().size",
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            485
        );
        // Clear root and trigger GC. The object at its relocated address should now
        // be freed.
        sampler.freed.clear();
        holder.clear();
        heap.force_garbage_collection_slow(c"Testing".p(), c"Testing".p(), EmbedderStackState::NoHeapPointers);
        expect_true_2!(
            !eq_wrap_iter(
                find_wrap_iter::<_, _, *mut rt::c_void>(
                    sampler.freed.begin_mut(),
                    sampler.freed.end_mut(),
                    current_address.p()
                ),
                sampler.freed.end_mut()
            ),
            c"../../test/unittests/heap/cppgc/allocation-unittest.cc",
            c"std::find(sampler.freed.begin(), sampler.freed.end(), current_address) != sampler.freed.end()",
            494
        );
    }
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_COMPACTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cppgc_allocation_test_allocation_sampler_compaction_test_test_info() {
    *CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_COMPACTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CppgcAllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocationSamplerCompaction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 441)).0), get_type_id_cppgc_allocation_test(), SuiteApiResolver::<CppgcAllocationTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 441), SuiteApiResolver::<CppgcAllocationTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/allocation-unittest.cc".p(), 441), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCppgcAllocationTestAllocationSamplerCompactionTest>(TestFactoryImpl::<CppgcAllocationTestAllocationSamplerCompactionTest>::new_cppgc_allocation_test_allocation_sampler_compaction_test())).0).release().cast())
    };
}

impl CppgcAllocationTestAllocationSamplerCompactionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CppgcAllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_COMPACTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppgcAllocationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppgcAllocationTestAllocationSamplerCompactionTestVtable {
    pub destroy: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest),
    pub delete: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest),
    pub set_up: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest),
    pub tear_down: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest),
    pub test_body: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest),
    pub setup: unsafe fn(*mut CppgcAllocationTestAllocationSamplerCompactionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CPPGC_ALLOCATION_TEST_ALLOCATION_SAMPLER_COMPACTION_TEST_VTABLE: rt::Const<(
    rt::VTable<CppgcAllocationTestAllocationSamplerCompactionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppgcAllocationTestAllocationSamplerCompactionTestVtable {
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

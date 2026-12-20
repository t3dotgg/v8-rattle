// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marking-verifier-unittest.cc

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, ConstructWithCallback,
    ConstructWithCallbackRegisterInConstructionObjectClosure, New, make_garbage_collected, make_garbage_collected_3,
    make_garbage_collected_move,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::memory::{
    UniquePtrMarkingVerifierDeathTestDieOnUnmarkedMemberTest,
    UniquePtrMarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest,
    UniquePtrMarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest,
    UniquePtrMarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest,
    UniquePtrMarkingVerifierTestDoesNotDieOnMarkedMemberTest,
    UniquePtrMarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest,
    UniquePtrMarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest,
    UniquePtrMarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::Call_2;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::base::logging::check;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, GCConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::marking_verifier::{MarkingVerifier, MarkingVerifierBase};
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_172_VALUE, SOURCE_LOCATION_IMPL_412_VALUE, SOURCE_LOCATION_IMPL_451_VALUE,
    SOURCE_LOCATION_IMPL_547_VALUE, SOURCE_LOCATION_IMPL_599_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_marking_verifier_death_test, get_type_id_marking_verifier_test,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest {
    pub base: TestWithHeap,
}

impl MarkingVerifierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VERIFIER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    #[inline(never)]
    pub unsafe fn verify_marking(
        this: *mut Self,
        heap: *mut HeapBase,
        stack_state: EmbedderStackState,
        expected_marked_bytes: usize,
    ) {
        ObjectAllocator::reset_linear_allocation_buffers(HeapBase::object_allocator(Heap::from_mut(
            TestWithHeap::get_heap(this as *const TestWithHeap),
        ) as *mut HeapBase));
        Stack::set_marker_and_callback(
            HeapBase::stack(Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase),
            FunctionRef::<unsafe fn(usize)>::new::<*mut VerifyMarkingClosure, VerifyMarkingClosure>(
                &mut VerifyMarkingClosure { heap, stack_state, expected_marked_bytes },
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyMarkingClosure {
    pub heap: *mut HeapBase,
    pub stack_state: EmbedderStackState,
    pub expected_marked_bytes: usize,
}

impl VerifyMarkingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::object!(verifier = MarkingVerifier::construct((*this).heap, CollectionType::Major));
        MarkingVerifierBase::run(
            verifier as *mut MarkingVerifierBase,
            (*this).stack_state,
            optional::<usize>::from_v_2((*this).expected_marked_bytes),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTest),
    pub delete: unsafe fn(*mut MarkingVerifierTest),
    pub set_up: unsafe fn(*mut MarkingVerifierTest),
    pub tear_down: unsafe fn(*mut MarkingVerifierTest),
    pub test_body: unsafe fn(*mut MarkingVerifierTest),
    pub setup: unsafe fn(*mut MarkingVerifierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VERIFIER_TEST_VTABLE: rt::Const<(rt::VTable<MarkingVerifierTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkingVerifierTestVtable {
            destroy: MarkingVerifierTest::destroy,
            delete: |p0| unsafe {
                MarkingVerifierTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(VerifyMarkingClosure as Call_2: call(this: *const Self) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub child: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub weak_child: BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            child: <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
            weak_child: <BasicMember<Self, WeakMemberTag, DijkstraWriteBarrierPolicy>>::new(),
        }
    }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

impl GCed {
    #[inline]
    pub unsafe fn set_child(this: *mut Self, child: *mut Self) {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(&raw mut (*this).child, child);
    }

    #[inline]
    pub unsafe fn set_weak_child(this: *mut Self, child: *mut Self) {
        <BasicMember<Self, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(&raw mut (*this).weak_child, child);
    }

    #[inline]
    pub unsafe fn child(this: *const Self) -> *mut Self {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const (*this).child)
    }

    #[inline]
    pub unsafe fn weak_child(this: *const Self) -> *mut Self {
        <BasicMember<Self, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const (*this).weak_child)
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<Self>(visitor, &raw const (*this).child);
        Visitor::trace_g_ced_2(visitor, &raw const (*this).weak_child);
    }
}

#[inline(never)]
pub unsafe fn access(t: *const *mut GCed) -> *mut GCed { rt::load_volatile::<*mut GCed>(t) }

pub unsafe fn mark_header(header: *mut HeapObjectHeader) -> bool {
    if HeapObjectHeader::try_mark_atomic(header) {
        BasePage::increment_marked_bytes(
            BasePage::from_payload_mut(header as *mut rt::c_void),
            HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header),
        );
        return true;
    }
    false
}

// Following tests should not crash.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest {
    pub base: MarkingVerifierTest,
}

impl MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let header = HeapObjectHeader::from_object_mut(object as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(mark_header(header)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc"),
                        72,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"MarkHeader(header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        MarkingVerifierTest::verify_marking(
            this as *mut MarkingVerifierTest,
            Heap::as_base_mut(Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base))),
            EmbedderStackState::MayContainHeapPointers,
            HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header),
        );
        access(&raw const object);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoesNotDieOnMarkedOnStackReference".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_marking_verifier_test(), SuiteApiResolver::<MarkingVerifierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 69), SuiteApiResolver::<MarkingVerifierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 69), UniquePtrMarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest>, UniquePtrMarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest>(TestFactoryImpl::<MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest>::new_marking_verifier_test_does_not_die_on_marked_on_stack_reference_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVerifierTest::construct(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_ON_STACK_REFERENCE_TEST_VTABLE);
        // Following tests should not crash.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVerifierTest::destroy(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTestVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest),
    pub delete: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest),
    pub set_up: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest),
    pub tear_down: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest),
    pub test_body: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest),
    pub setup:
        unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_ON_STACK_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTestVtable {
        destroy: MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest::destroy,
        delete: |p0| unsafe {
            MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnMarkedMemberTest {
    pub base: MarkingVerifierTest,
}

impl MarkingVerifierTestDoesNotDieOnMarkedMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_451_VALUE.p() })
            )
        );
        let parent_header = HeapObjectHeader::from_object_mut(BasicPersistent::<GCed, StrongPersistentPolicy>::get(
            parent,
        ) as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(mark_header(parent_header)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc"),
                        81,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"MarkHeader(parent_header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        GCed::set_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
            make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            ),
        );
        let child_header = HeapObjectHeader::from_object_mut(GCed::child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
        ) as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(mark_header(child_header)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc"),
                        84,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"MarkHeader(child_header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        MarkingVerifierTest::verify_marking(
            this as *mut MarkingVerifierTest,
            Heap::as_base_mut(Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base))),
            EmbedderStackState::NoHeapPointers,
            HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(parent_header)
                .wrapping_add(HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(child_header)),
        );
    }
}

pub static MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_test_does_not_die_on_marked_member_test_test_info() {
    *MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_MEMBER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoesNotDieOnMarkedMember".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 78)).0, get_type_id_marking_verifier_test(), SuiteApiResolver::<MarkingVerifierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 78), SuiteApiResolver::<MarkingVerifierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 78), UniquePtrMarkingVerifierTestDoesNotDieOnMarkedMemberTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVerifierTestDoesNotDieOnMarkedMemberTest>, UniquePtrMarkingVerifierTestDoesNotDieOnMarkedMemberTest>(TestFactoryImpl::<MarkingVerifierTestDoesNotDieOnMarkedMemberTest>::new_marking_verifier_test_does_not_die_on_marked_member_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVerifierTestDoesNotDieOnMarkedMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVerifierTest::construct(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_MEMBER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVerifierTest::destroy(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnMarkedMemberTestVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedMemberTest),
    pub delete: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedMemberTest),
    pub set_up: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedMemberTest),
    pub tear_down: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedMemberTest),
    pub test_body: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedMemberTest),
    pub setup: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierTestDoesNotDieOnMarkedMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierTestDoesNotDieOnMarkedMemberTestVtable {
        destroy: MarkingVerifierTestDoesNotDieOnMarkedMemberTest::destroy,
        delete: |p0| unsafe {
            MarkingVerifierTestDoesNotDieOnMarkedMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVerifierTestDoesNotDieOnMarkedMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest {
    pub base: MarkingVerifierTest,
}

impl MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_172_VALUE.p() })
            )
        );
        let parent_header = HeapObjectHeader::from_object_mut(BasicPersistent::<GCed, StrongPersistentPolicy>::get(
            parent,
        ) as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(mark_header(parent_header)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc"),
                        92,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"MarkHeader(parent_header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        GCed::set_weak_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
            make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            ),
        );
        let child_header = HeapObjectHeader::from_object_mut(GCed::weak_child(BasicPersistent::<
            GCed,
            StrongPersistentPolicy,
        >::arrow(parent)) as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(mark_header(child_header)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc"),
                        95,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"MarkHeader(child_header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        MarkingVerifierTest::verify_marking(
            this as *mut MarkingVerifierTest,
            Heap::as_base_mut(Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base))),
            EmbedderStackState::NoHeapPointers,
            HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(parent_header)
                .wrapping_add(HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(child_header)),
        );
    }
}

pub static MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_WEAK_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_test_does_not_die_on_marked_weak_member_test_test_info() {
    *MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_WEAK_MEMBER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkingVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DoesNotDieOnMarkedWeakMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                89,
            ))
            .0,
            get_type_id_marking_verifier_test(),
            SuiteApiResolver::<MarkingVerifierTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<MarkingVerifierTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrMarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest>,
                    UniquePtrMarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest,
                >(TestFactoryImpl::<
                    MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest,
                >::new_marking_verifier_test_does_not_die_on_marked_weak_member_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVerifierTest::construct(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_WEAK_MEMBER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVerifierTest::destroy(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTestVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest),
    pub delete: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest),
    pub set_up: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest),
    pub tear_down: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest),
    pub test_body: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest),
    pub setup:
        unsafe fn(*mut MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_WEAK_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTestVtable {
        destroy: MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest::destroy,
        delete: |p0| unsafe {
            MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCallback {
    pub _empty: u8,
}

impl GCedWithCallback {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        callback: MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure,
    ) {
        MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure::call(&raw const callback, this);
    }
}

rt::forward!(GCedWithCallback as ConstructWithCallback<MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure>: construct(this: *mut Self, callback: MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest {
    pub base: MarkingVerifierTest,
}

impl MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected_3::<
            *mut MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure,
            GCedWithCallback,
            MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure { this_: this },
        );
    }
}

pub static MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_IN_CONSTRUCTION_ON_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_test_does_not_die_on_in_construction_on_object_test_test_info() {
    *MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_IN_CONSTRUCTION_ON_OBJECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoesNotDieOnInConstructionOnObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 113)).0, get_type_id_marking_verifier_test(), SuiteApiResolver::<MarkingVerifierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 113), SuiteApiResolver::<MarkingVerifierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 113), UniquePtrMarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest>, UniquePtrMarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest>(TestFactoryImpl::<MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest>::new_marking_verifier_test_does_not_die_on_in_construction_on_object_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure {
    pub this_: *mut MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest,
}

impl MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        let header = HeapObjectHeader::from_object_mut(obj as *mut rt::c_void);
        check!(mark_header(header), c"MarkHeader(header)");
        MarkingVerifierTest::verify_marking(
            (*this).this_ as *mut MarkingVerifierTest,
            Heap::as_base_mut(Heap::from_mut(TestWithHeap::get_heap(&raw const (*(*this).this_).base.base))),
            EmbedderStackState::MayContainHeapPointers,
            HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header),
        );
    }
}

impl MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVerifierTest::construct(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_IN_CONSTRUCTION_ON_OBJECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVerifierTest::destroy(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest),
    pub delete: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest),
    pub set_up: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest),
    pub tear_down: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest),
    pub test_body: unsafe fn(*mut MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest),
    pub setup:
        unsafe fn(*mut MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_IN_CONSTRUCTION_ON_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestVtable {
        destroy: MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest::destroy,
        delete: |p0| unsafe {
            MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCallbackAndChild {
    pub child: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        gced: *mut GCed,
        callback: MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure,
    ) {
        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(&raw mut (*this).child, gced);
        MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure::call(
            &raw const callback,
            this,
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<GCed>(visitor, &raw const (*this).child);
    }
}

rt::forward!(GCedWithCallbackAndChild as ConstructWithCallbackRegisterInConstructionObjectClosure<*mut GCed, MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure, MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure>: construct(this: *mut Self, gced: *mut GCed, callback: MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder {
    pub object: BasicMember<GCedWithCallbackAndChild, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl Holder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            object:
                <BasicMember<GCedWithCallbackAndChild, StrongMemberTag, DijkstraWriteBarrierPolicy>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
        }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<GCedWithCallbackAndChild>(visitor, &raw const (*this).object);
    }
}

rt::forward!(Holder as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest {
    pub base: MarkingVerifierTest,
}

impl MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Regression test: https://crbug.com/v8/10989.
        // GCedWithCallbackAndChild is marked by write barrier and then discarded by
        // flush_not_fully_constructed_objects because it is already marked.
        rt::object!(
            persistent = BasicPersistent::<Holder, StrongPersistentPolicy>::construct_g_ced_with_callback_and_child(
                make_garbage_collected::<Holder, AllocationDispatcher<Holder, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_599_VALUE.p() })
            )
        );
        let config = GCConfig::precise_incremental_config();
        Heap::start_incremental_garbage_collection(
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)),
            config,
        );
        make_garbage_collected_move::<
            *mut GCed,
            MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure,
            GCedWithCallbackAndChild,
            MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure,
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            ),
            &mut MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure { persistent },
        );
        MarkerBase::incremental_marking_step_for_testing(
            (*TestWithHeap::get_marker_ref(&raw mut (*this).base.base)).arrow(),
            EmbedderStackState::NoHeapPointers,
        );
        Heap::finalize_incremental_garbage_collection_if_running(
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)),
            config,
        );
    }
}

pub static MARKING_VERIFIER_TEST_DOESNT_DIE_ON_IN_CONSTRUCTION_OBJECT_WITH_WRITE_BARRIER_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_marking_verifier_test_doesnt_die_on_in_construction_object_with_write_barrier_test_test_info() {
    *MARKING_VERIFIER_TEST_DOESNT_DIE_ON_IN_CONSTRUCTION_OBJECT_WITH_WRITE_BARRIER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoesntDieOnInConstructionObjectWithWriteBarrier".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 146)).0, get_type_id_marking_verifier_test(), SuiteApiResolver::<MarkingVerifierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 146), SuiteApiResolver::<MarkingVerifierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 146), UniquePtrMarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest>, UniquePtrMarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest>(TestFactoryImpl::<MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest>::new_marking_verifier_test_doesnt_die_on_in_construction_object_with_write_barrier_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure {
    pub persistent: *mut BasicPersistent<Holder, StrongPersistentPolicy>,
}

impl MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallbackAndChild) {
        <BasicMember<GCedWithCallbackAndChild, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(
            &raw mut (*BasicPersistent::<Holder, StrongPersistentPolicy>::arrow((*this).persistent)).object,
            obj,
        );
    }
}

impl MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVerifierTest::construct(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKING_VERIFIER_TEST_DOESNT_DIE_ON_IN_CONSTRUCTION_OBJECT_WITH_WRITE_BARRIER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVerifierTest::destroy(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest),
    pub delete: unsafe fn(*mut MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest),
    pub set_up: unsafe fn(*mut MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest),
    pub tear_down: unsafe fn(*mut MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest),
    pub test_body: unsafe fn(*mut MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest),
    pub setup: unsafe fn(
        *mut MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VERIFIER_TEST_DOESNT_DIE_ON_IN_CONSTRUCTION_OBJECT_WITH_WRITE_BARRIER_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestVtable {
        destroy: MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest::destroy,
        delete: |p0| unsafe {
            MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Death tests.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTest {
    pub base: MarkingVerifierTest,
}

impl MarkingVerifierDeathTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVerifierTest::construct(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VERIFIER_DEATH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVerifierTest::destroy(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTestVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierDeathTest),
    pub delete: unsafe fn(*mut MarkingVerifierDeathTest),
    pub set_up: unsafe fn(*mut MarkingVerifierDeathTest),
    pub tear_down: unsafe fn(*mut MarkingVerifierDeathTest),
    pub test_body: unsafe fn(*mut MarkingVerifierDeathTest),
    pub setup: unsafe fn(*mut MarkingVerifierDeathTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VERIFIER_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<MarkingVerifierDeathTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkingVerifierDeathTestVtable {
            destroy: MarkingVerifierDeathTest::destroy,
            delete: |p0| unsafe {
                MarkingVerifierDeathTest::destroy(p0);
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
pub struct MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest {
    pub base: MarkingVerifierDeathTest,
}

impl MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let object = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
        );
        let header = HeapObjectHeader::from_object_mut(object as *mut rt::c_void);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"VerifyMarking(Heap::From(GetHeap())->AsBase(), StackState::kMayContainHeapPointers, header.AllocatedSize())".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 183, &raw mut gtest_dt)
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
                                MarkingVerifierTest::verify_marking(
                                    &raw mut (*this).base.base,
                                    Heap::as_base_mut(Heap::from_mut(TestWithHeap::get_heap(
                                        &raw const (*this).base.base.base,
                                    ))),
                                    EmbedderStackState::MayContainHeapPointers,
                                    HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header),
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
                        c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                        183,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        access(&raw const object);
    }
}

pub static MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_ON_STACK_REFERENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_death_test_die_on_unmarked_on_stack_reference_test_test_info() {
    *MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_ON_STACK_REFERENCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVerifierDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DieOnUnmarkedOnStackReference".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 176)).0, get_type_id_marking_verifier_death_test(), SuiteApiResolver::<MarkingVerifierDeathTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 176), SuiteApiResolver::<MarkingVerifierDeathTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 176), UniquePtrMarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest>, UniquePtrMarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest>(TestFactoryImpl::<MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest>::new_marking_verifier_death_test_die_on_unmarked_on_stack_reference_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVerifierDeathTest::construct(this as *mut MarkingVerifierDeathTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_ON_STACK_REFERENCE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVerifierDeathTest::destroy(this as *mut MarkingVerifierDeathTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTestVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest),
    pub delete: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest),
    pub set_up: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest),
    pub tear_down: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest),
    pub test_body: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest),
    pub setup:
        unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_ON_STACK_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTestVtable {
        destroy: MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest::destroy,
        delete: |p0| unsafe {
            MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTestDieOnUnmarkedMemberTest {
    pub base: MarkingVerifierDeathTest,
}

impl MarkingVerifierDeathTestDieOnUnmarkedMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_547_VALUE.p() })
            )
        );
        let parent_header = HeapObjectHeader::from_object_mut(
            BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(parent) as *mut rt::c_void,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(parent_header)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc"),
                        190,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parent_header.TryMarkAtomic()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        GCed::set_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
            make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
            ),
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"VerifyMarking(Heap::From(GetHeap())->AsBase(), StackState::kNoHeapPointers, parent_header.AllocatedSize())".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 195, &raw mut gtest_dt)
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
                                MarkingVerifierTest::verify_marking(
                                    &raw mut (*this).base.base,
                                    Heap::as_base_mut(Heap::from_mut(TestWithHeap::get_heap(
                                        &raw const (*this).base.base.base,
                                    ))),
                                    EmbedderStackState::NoHeapPointers,
                                    HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(parent_header),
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
                        c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                        195,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_death_test_die_on_unmarked_member_test_test_info() {
    *MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_MEMBER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkingVerifierDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DieOnUnmarkedMember".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 187)).0, get_type_id_marking_verifier_death_test(), SuiteApiResolver::<MarkingVerifierDeathTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 187), SuiteApiResolver::<MarkingVerifierDeathTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 187), UniquePtrMarkingVerifierDeathTestDieOnUnmarkedMemberTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkingVerifierDeathTestDieOnUnmarkedMemberTest>, UniquePtrMarkingVerifierDeathTestDieOnUnmarkedMemberTest>(TestFactoryImpl::<MarkingVerifierDeathTestDieOnUnmarkedMemberTest>::new_marking_verifier_death_test_die_on_unmarked_member_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkingVerifierDeathTestDieOnUnmarkedMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVerifierDeathTest::construct(this as *mut MarkingVerifierDeathTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_MEMBER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVerifierDeathTest::destroy(this as *mut MarkingVerifierDeathTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTestDieOnUnmarkedMemberTestVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedMemberTest),
    pub delete: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedMemberTest),
    pub set_up: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedMemberTest),
    pub tear_down: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedMemberTest),
    pub test_body: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedMemberTest),
    pub setup: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierDeathTestDieOnUnmarkedMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierDeathTestDieOnUnmarkedMemberTestVtable {
        destroy: MarkingVerifierDeathTestDieOnUnmarkedMemberTest::destroy,
        delete: |p0| unsafe {
            MarkingVerifierDeathTestDieOnUnmarkedMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVerifierDeathTestDieOnUnmarkedMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest {
    pub base: MarkingVerifierDeathTest,
}

impl MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_412_VALUE.p() })
            )
        );
        let parent_header = HeapObjectHeader::from_object_mut(
            BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(parent) as *mut rt::c_void,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(parent_header)),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc"),
                        201,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parent_header.TryMarkAtomic()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        GCed::set_weak_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
            make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
            ),
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"VerifyMarking(Heap::From(GetHeap())->AsBase(), StackState::kNoHeapPointers, parent_header.AllocatedSize())".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 206, &raw mut gtest_dt)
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
                                MarkingVerifierTest::verify_marking(
                                    &raw mut (*this).base.base,
                                    Heap::as_base_mut(Heap::from_mut(TestWithHeap::get_heap(
                                        &raw const (*this).base.base.base,
                                    ))),
                                    EmbedderStackState::NoHeapPointers,
                                    HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(parent_header),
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
                        c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                        206,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_WEAK_MEMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_death_test_die_on_unmarked_weak_member_test_test_info() {
    *MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_WEAK_MEMBER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkingVerifierDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DieOnUnmarkedWeakMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                198,
            ))
            .0,
            get_type_id_marking_verifier_death_test(),
            SuiteApiResolver::<MarkingVerifierDeathTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver::<MarkingVerifierDeathTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                198,
            ),
            UniquePtrMarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest>,
                    UniquePtrMarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest,
                >(TestFactoryImpl::<
                    MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest,
                >::new_marking_verifier_death_test_die_on_unmarked_weak_member_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkingVerifierDeathTest::construct(this as *mut MarkingVerifierDeathTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_WEAK_MEMBER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVerifierDeathTest::destroy(this as *mut MarkingVerifierDeathTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTestVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest),
    pub delete: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest),
    pub set_up: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest),
    pub tear_down: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest),
    pub test_body: unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest),
    pub setup:
        unsafe fn(*mut MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_WEAK_MEMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTestVtable {
        destroy: MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest::destroy,
        delete: |p0| unsafe {
            MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

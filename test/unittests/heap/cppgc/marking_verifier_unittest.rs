// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marking-verifier-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{
    New, make_garbage_collected, make_garbage_collected_4, make_garbage_collected_allocation_handle,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrMarkingVerifierDeathTestDieOnUnmarkedMemberTest,
    UniquePtrMarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest,
    UniquePtrMarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest,
    UniquePtrMarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest,
    UniquePtrMarkingVerifierTestDoesNotDieOnMarkedMemberTest,
    UniquePtrMarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest,
    UniquePtrMarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest,
    UniquePtrMarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest, allocator, make_unique,
};
use crate::lib::optional::optional_2;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::base::logging::check;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, GCConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marking_verifier::MarkingVerifier;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_218_VALUE, SOURCE_LOCATION_IMPL_284_VALUE, SOURCE_LOCATION_IMPL_320_VALUE,
    SOURCE_LOCATION_IMPL_422_VALUE, SOURCE_LOCATION_IMPL_461_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_marking_verifier_death_test, get_type_id_marking_verifier_test,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::expect_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest {
    pub base: TestWithHeap,
}

rt::derives!(MarkingVerifierTest, base: TestWithHeap);

impl MarkingVerifierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKING_VERIFIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    #[inline(never)]
    pub unsafe fn verify_marking(
        &self,
        heap: Ptr<HeapBase>,
        stack_state: EmbedderStackState,
        expected_marked_bytes: usize,
    ) {
        Heap::from_mut(self.get_heap()).object_allocator().reset_linear_allocation_buffers();
        Heap::from_mut(self.get_heap()).stack().set_marker_and_callback(rt::function_ref!(move || {
            rt::object!(verifier = MarkingVerifier::construct(heap, CollectionType::Major));
            verifier.run(stack_state, optional_2::from_value_2(expected_marked_bytes));
        }));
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
        type_info: ptr::null(),
        slots: MarkingVerifierTestVtable {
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
    pub child: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub weak_child: BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { child: BasicMember::new(), weak_child: BasicMember::new() } }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

impl GCed {
    #[inline]
    pub unsafe fn set_child(&self, child: Ptr<Self>) { self.child.assign_ptr(child); }

    #[inline]
    pub unsafe fn set_weak_child(&self, child: Ptr<Self>) { self.weak_child.assign_ptr(child); }

    #[inline]
    pub unsafe fn child(&self) -> Ptr<Self> { self.child.get() }

    #[inline]
    pub unsafe fn weak_child(&self) -> Ptr<Self> { self.weak_child.get() }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace(self.child.p());
        visitor.trace_g_ced_2(self.weak_child.p());
    }
}

#[inline(never)]
pub unsafe fn access(t: Ptr<Ptr<GCed>>) -> Ptr<GCed> { rt::load_volatile::<Ptr<GCed>>(t) }

pub unsafe fn mark_header(header: Ptr<HeapObjectHeader>) -> bool {
    if header.try_mark_atomic() {
        BasePage::from_payload_mut(header.cast())
            .increment_marked_bytes(header.allocated_size::<{ AccessMode::NonAtomic as u8 }>());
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

rt::derives!(MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest, base: MarkingVerifierTest);

impl MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let header = HeapObjectHeader::from_object_mut(object.cast());
        assert_true!(
            mark_header(header),
            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc",
            c"MarkHeader(header)",
            72
        );
        self.verify_marking(
            Heap::from_mut(self.get_heap()).as_base_mut(),
            EmbedderStackState::MayContainHeapPointers,
            header.allocated_size::<{ AccessMode::NonAtomic as u8 }>(),
        );
        access(object.p());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoesNotDieOnMarkedOnStackReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 69)).0), get_type_id_marking_verifier_test(), SuiteApiResolver::<MarkingVerifierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 69), SuiteApiResolver::<MarkingVerifierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 69), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest>(TestFactoryImpl::<MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest>::new_marking_verifier_test_does_not_die_on_marked_on_stack_reference_test())).0).release().cast())
    };
}

impl MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_ON_STACK_REFERENCE_TEST_VTABLE));
        // Following tests should not crash.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVerifierTestDoesNotDieOnMarkedOnStackReferenceTestVtable {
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
pub struct MarkingVerifierTestDoesNotDieOnMarkedMemberTest {
    pub base: MarkingVerifierTest,
}

rt::derives!(MarkingVerifierTestDoesNotDieOnMarkedMemberTest, base: MarkingVerifierTest);

impl MarkingVerifierTestDoesNotDieOnMarkedMemberTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_218_VALUE.p() })
            )
        );
        let parent_header = HeapObjectHeader::from_object_mut(parent.get().cast());
        assert_true!(
            mark_header(parent_header),
            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc",
            c"MarkHeader(parent_header)",
            81
        );
        parent.set_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        let child_header = HeapObjectHeader::from_object_mut(parent.child().cast());
        assert_true!(
            mark_header(child_header),
            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc",
            c"MarkHeader(child_header)",
            84
        );
        self.verify_marking(
            Heap::from_mut(self.get_heap()).as_base_mut(),
            EmbedderStackState::NoHeapPointers,
            parent_header
                .allocated_size::<{ AccessMode::NonAtomic as u8 }>()
                .wrapping_add(child_header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()),
        );
    }
}

pub static MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_test_does_not_die_on_marked_member_test_test_info() {
    *MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoesNotDieOnMarkedMember".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_marking_verifier_test(), SuiteApiResolver::<MarkingVerifierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 78), SuiteApiResolver::<MarkingVerifierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVerifierTestDoesNotDieOnMarkedMemberTest>(TestFactoryImpl::<MarkingVerifierTestDoesNotDieOnMarkedMemberTest>::new_marking_verifier_test_does_not_die_on_marked_member_test())).0).release().cast())
    };
}

impl MarkingVerifierTestDoesNotDieOnMarkedMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_MEMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVerifierTestDoesNotDieOnMarkedMemberTestVtable {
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
pub struct MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest {
    pub base: MarkingVerifierTest,
}

rt::derives!(MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest, base: MarkingVerifierTest);

impl MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_422_VALUE.p() })
            )
        );
        let parent_header = HeapObjectHeader::from_object_mut(parent.get().cast());
        assert_true!(
            mark_header(parent_header),
            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc",
            c"MarkHeader(parent_header)",
            92
        );
        parent.set_weak_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        let child_header = HeapObjectHeader::from_object_mut(parent.weak_child().cast());
        assert_true!(
            mark_header(child_header),
            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc",
            c"MarkHeader(child_header)",
            95
        );
        self.verify_marking(
            Heap::from_mut(self.get_heap()).as_base_mut(),
            EmbedderStackState::NoHeapPointers,
            parent_header
                .allocated_size::<{ AccessMode::NonAtomic as u8 }>()
                .wrapping_add(child_header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()),
        );
    }
}

pub static MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_WEAK_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_test_does_not_die_on_marked_weak_member_test_test_info() {
    *MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_WEAK_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoesNotDieOnMarkedWeakMember".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_marking_verifier_test(), SuiteApiResolver::<MarkingVerifierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 89), SuiteApiResolver::<MarkingVerifierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest>(TestFactoryImpl::<MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest>::new_marking_verifier_test_does_not_die_on_marked_weak_member_test())).0).release().cast())
    };
}

impl MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_MARKED_WEAK_MEMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVerifierTestDoesNotDieOnMarkedWeakMemberTestVtable {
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
pub struct GCedWithCallback {
    pub _empty: u8,
}

impl GCedWithCallback {
    #[inline]
    pub unsafe fn construct(&self, callback: MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure) {
        callback.call(self.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest {
    pub base: MarkingVerifierTest,
}

rt::derives!(MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest, base: MarkingVerifierTest);

impl MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected_4::<GCedWithCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure { this_: self.p() }),
        );
    }
}

pub static MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_IN_CONSTRUCTION_ON_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_test_does_not_die_on_in_construction_on_object_test_test_info() {
    *MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_IN_CONSTRUCTION_ON_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoesNotDieOnInConstructionOnObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_type_id_marking_verifier_test(), SuiteApiResolver::<MarkingVerifierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 113), SuiteApiResolver::<MarkingVerifierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest>(TestFactoryImpl::<MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest>::new_marking_verifier_test_does_not_die_on_in_construction_on_object_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure {
    pub this_: Ptr<MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest>,
}

impl MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<GCedWithCallback>) {
        let header = HeapObjectHeader::from_object_mut(obj.cast());
        check!(mark_header(header), c"MarkHeader(header)");
        self.this_.verify_marking(
            Heap::from_mut(self.this_.get_heap()).as_base_mut(),
            EmbedderStackState::MayContainHeapPointers,
            header.allocated_size::<{ AccessMode::NonAtomic as u8 }>(),
        );
    }
}

impl MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VERIFIER_TEST_DOES_NOT_DIE_ON_IN_CONSTRUCTION_ON_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVerifierTestDoesNotDieOnInConstructionOnObjectTestVtable {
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
pub struct GCedWithCallbackAndChild {
    pub child: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn construct(
        &self,
        gced: Ptr<GCed>,
        callback: MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure,
    ) {
        self.child.construct(gced);
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.child.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder {
    pub object: BasicMember<GCedWithCallbackAndChild, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl Holder {
    #[inline]
    pub unsafe fn new() -> Self { Self { object: BasicMember::from_ptrrtcvoid(Ptr::null()) } }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.object.p()); }
}

rt::forward!(Holder as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest {
    pub base: MarkingVerifierTest,
}

rt::derives!(MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest, base: MarkingVerifierTest);

impl MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest {
    pub unsafe fn test_body(&self) {
        // Regression test: https://crbug.com/v8/10989.
        // GCedWithCallbackAndChild is marked by write barrier and then discarded by
        // flush_not_fully_constructed_objects because it is already marked.
        rt::object!(
            persistent = BasicPersistent::<Holder, StrongPersistentPolicy>::construct_g_ced_with_callback_and_child(
                make_garbage_collected::<Holder>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_461_VALUE.p() })
            )
        );
        let config = GCConfig::precise_incremental_config();
        Heap::from_mut(self.get_heap()).start_incremental_garbage_collection(config);
        make_garbage_collected_allocation_handle::<GCedWithCallbackAndChild, _, _, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut make_garbage_collected::<GCed>(self.get_allocation_handle())),
            Ptr::to(&mut MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure {
                persistent,
            }),
        );
        self.get_marker_ref().incremental_marking_step_for_testing(EmbedderStackState::NoHeapPointers);
        Heap::from_mut(self.get_heap()).finalize_incremental_garbage_collection_if_running(config);
    }
}

pub static MARKING_VERIFIER_TEST_DOESNT_DIE_ON_IN_CONSTRUCTION_OBJECT_WITH_WRITE_BARRIER_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_marking_verifier_test_doesnt_die_on_in_construction_object_with_write_barrier_test_test_info() {
    *MARKING_VERIFIER_TEST_DOESNT_DIE_ON_IN_CONSTRUCTION_OBJECT_WITH_WRITE_BARRIER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVerifierTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoesntDieOnInConstructionObjectWithWriteBarrier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 146)).0), get_type_id_marking_verifier_test(), SuiteApiResolver::<MarkingVerifierTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 146), SuiteApiResolver::<MarkingVerifierTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 146), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest>(TestFactoryImpl::<MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest>::new_marking_verifier_test_doesnt_die_on_in_construction_object_with_write_barrier_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure {
    pub persistent: Ptr<BasicPersistent<Holder, StrongPersistentPolicy>>,
}

impl MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<GCedWithCallbackAndChild>) { self.persistent.object.assign_ptr(obj); }
}

impl MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MARKING_VERIFIER_TEST_DOESNT_DIE_ON_IN_CONSTRUCTION_OBJECT_WITH_WRITE_BARRIER_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVerifierTestDoesntDieOnInConstructionObjectWithWriteBarrierTestVtable {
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

// Death tests.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTest {
    pub base: MarkingVerifierTest,
}

rt::derives!(MarkingVerifierDeathTest, base: MarkingVerifierTest);

impl MarkingVerifierDeathTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVerifierTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKING_VERIFIER_DEATH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: MarkingVerifierDeathTestVtable {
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
pub struct MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest {
    pub base: MarkingVerifierDeathTest,
}

rt::derives!(MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest, base: MarkingVerifierDeathTest);

impl MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let object = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let header = HeapObjectHeader::from_object_mut(object.cast());
        expect_death_if_supported!(self.verify_marking(Heap::from_mut(self.get_heap()).as_base_mut(), EmbedderStackState::MayContainHeapPointers, header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()), Ptr::new(rt::EMPTY.as_ptr()), jump, c"VerifyMarking(Heap::From(GetHeap())->AsBase(), StackState::kMayContainHeapPointers, header.AllocatedSize())", c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc", 183);
        access(object.p());
    }
}

pub static MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_ON_STACK_REFERENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_death_test_die_on_unmarked_on_stack_reference_test_test_info() {
    *MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_ON_STACK_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVerifierDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"DieOnUnmarkedOnStackReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 176)).0), get_type_id_marking_verifier_death_test(), SuiteApiResolver::<MarkingVerifierDeathTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 176), SuiteApiResolver::<MarkingVerifierDeathTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 176), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest>(TestFactoryImpl::<MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest>::new_marking_verifier_death_test_die_on_unmarked_on_stack_reference_test())).0).release().cast())
    };
}

impl MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVerifierDeathTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_ON_STACK_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierDeathTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVerifierDeathTestDieOnUnmarkedOnStackReferenceTestVtable {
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
pub struct MarkingVerifierDeathTestDieOnUnmarkedMemberTest {
    pub base: MarkingVerifierDeathTest,
}

rt::derives!(MarkingVerifierDeathTestDieOnUnmarkedMemberTest, base: MarkingVerifierDeathTest);

impl MarkingVerifierDeathTestDieOnUnmarkedMemberTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_320_VALUE.p() })
            )
        );
        let parent_header = HeapObjectHeader::from_object_mut(parent.to_ptr().cast());
        assert_true!(
            parent_header.try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc",
            c"parent_header.TryMarkAtomic()",
            190
        );
        parent.set_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        expect_death_if_supported!(self.verify_marking(Heap::from_mut(self.get_heap()).as_base_mut(), EmbedderStackState::NoHeapPointers, parent_header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()), Ptr::new(rt::EMPTY.as_ptr()), jump, c"VerifyMarking(Heap::From(GetHeap())->AsBase(), StackState::kNoHeapPointers, parent_header.AllocatedSize())", c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc", 195);
    }
}

pub static MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_death_test_die_on_unmarked_member_test_test_info() {
    *MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVerifierDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"DieOnUnmarkedMember".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 187)).0), get_type_id_marking_verifier_death_test(), SuiteApiResolver::<MarkingVerifierDeathTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 187), SuiteApiResolver::<MarkingVerifierDeathTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 187), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVerifierDeathTestDieOnUnmarkedMemberTest>(TestFactoryImpl::<MarkingVerifierDeathTestDieOnUnmarkedMemberTest>::new_marking_verifier_death_test_die_on_unmarked_member_test())).0).release().cast())
    };
}

impl MarkingVerifierDeathTestDieOnUnmarkedMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVerifierDeathTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_MEMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierDeathTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVerifierDeathTestDieOnUnmarkedMemberTestVtable {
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
pub struct MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest {
    pub base: MarkingVerifierDeathTest,
}

rt::derives!(MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest, base: MarkingVerifierDeathTest);

impl MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_284_VALUE.p() })
            )
        );
        let parent_header = HeapObjectHeader::from_object_mut(parent.to_ptr().cast());
        assert_true!(
            parent_header.try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc",
            c"parent_header.TryMarkAtomic()",
            201
        );
        parent.set_weak_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        expect_death_if_supported!(self.verify_marking(Heap::from_mut(self.get_heap()).as_base_mut(), EmbedderStackState::NoHeapPointers, parent_header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()), Ptr::new(rt::EMPTY.as_ptr()), jump, c"VerifyMarking(Heap::From(GetHeap())->AsBase(), StackState::kNoHeapPointers, parent_header.AllocatedSize())", c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc", 206);
    }
}

pub static MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_WEAK_MEMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_verifier_death_test_die_on_unmarked_weak_member_test_test_info() {
    *MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_WEAK_MEMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingVerifierDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"DieOnUnmarkedWeakMember".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 198)).0), get_type_id_marking_verifier_death_test(), SuiteApiResolver::<MarkingVerifierDeathTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 198), SuiteApiResolver::<MarkingVerifierDeathTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".p(), 198), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest>(TestFactoryImpl::<MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest>::new_marking_verifier_death_test_die_on_unmarked_weak_member_test())).0).release().cast())
    };
}

impl MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkingVerifierDeathTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VERIFIER_DEATH_TEST_DIE_ON_UNMARKED_WEAK_MEMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierDeathTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkingVerifierDeathTestDieOnUnmarkedWeakMemberTestVtable {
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

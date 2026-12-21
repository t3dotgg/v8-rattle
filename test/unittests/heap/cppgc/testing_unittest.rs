// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/testing-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::make_garbage_collected;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::testing::{OverrideEmbedderStackStateScope, StandaloneTestingHeap};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrTestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest,
    UniquePtrTestingTestStandaloneTestingHeapTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_184_VALUE, SOURCE_LOCATION_IMPL_240_VALUE, SOURCE_LOCATION_IMPL_45_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_testing_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false_3, expect_true_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTest {
    pub base: TestWithHeap,
}

rt::derives!(TestingTest, base: TestWithHeap);

impl TestingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TESTING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTestVtable {
    pub destroy: unsafe fn(*mut TestingTest),
    pub delete: unsafe fn(*mut TestingTest),
    pub set_up: unsafe fn(*mut TestingTest),
    pub tear_down: unsafe fn(*mut TestingTest),
    pub test_body: unsafe fn(*mut TestingTest),
    pub setup: unsafe fn(*mut TestingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TESTING_TEST_VTABLE: rt::Const<(rt::VTable<TestingTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestingTestVtable {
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
pub struct TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest {
    pub base: TestingTest,
}

rt::derives!(TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest, base: TestingTest);

impl TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest {
    pub unsafe fn test_body(&self) {
        {
            let gced = make_garbage_collected::<GCed>(self.get_heap().get_allocation_handle());
            rt::object!(
                weak = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_184_VALUE.p() })
                )
            );
            Heap::from_mut(self.get_heap()).collect_garbage(GCConfig::precise_atomic_config());
            expect_false_3!(weak, c"../../test/unittests/heap/cppgc/testing-unittest.cc", c"weak", 32);
        }
        {
            let gced = make_garbage_collected::<GCed>(self.get_heap().get_allocation_handle());
            rt::object!(
                weak = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                    gced,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_240_VALUE.p() })
                )
            );
            rt::object!(
                override_stack = OverrideEmbedderStackStateScope::construct(
                    self.get_heap().get_heap_handle(),
                    EmbedderStackState::MayContainHeapPointers
                )
            );
            Heap::from_mut(self.get_heap()).collect_garbage(GCConfig::precise_atomic_config());
            expect_false_3!(weak, c"../../test/unittests/heap/cppgc/testing-unittest.cc", c"weak", 42);
        }
        let gced = make_garbage_collected::<GCed>(self.get_heap().get_allocation_handle());
        rt::object!(
            weak = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                gced,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_45_VALUE.p() })
            )
        );
        rt::object!(
            override_stack = OverrideEmbedderStackStateScope::construct(
                self.get_heap().get_heap_handle(),
                EmbedderStackState::NoHeapPointers
            )
        );
        Heap::from_mut(self.get_heap()).collect_garbage(GCConfig::conservative_atomic_config());
        expect_true_4!(weak, c"../../test/unittests/heap/cppgc/testing-unittest.cc", c"weak", 51);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestingTest".p(), rt::zeroed!(allocator<i8>))).0), c"OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/testing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 26)).0), get_type_id_testing_test(), SuiteApiResolver::<TestingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/testing-unittest.cc".p(), 26), SuiteApiResolver::<TestingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/testing-unittest.cc".p(), 26), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest>(TestFactoryImpl::<TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest>::new_testing_test_override_embeddertack_state_scope_does_not_override_explicit_calls_test())).0).release().cast())
    };
}

impl TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            TESTING_TEST_OVERRIDE_EMBEDDERTACK_STATE_SCOPE_DOES_NOT_OVERRIDE_EXPLICIT_CALLS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTestVtable {
    pub destroy: unsafe fn(*mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest),
    pub delete: unsafe fn(*mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest),
    pub set_up: unsafe fn(*mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest),
    pub tear_down: unsafe fn(*mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest),
    pub test_body: unsafe fn(*mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest),
    pub setup: unsafe fn(
        *mut TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TESTING_TEST_OVERRIDE_EMBEDDERTACK_STATE_SCOPE_DOES_NOT_OVERRIDE_EXPLICIT_CALLS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestingTestOverrideEmbeddertackStateScopeDoesNotOverrideExplicitCallsTestVtable {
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
pub struct TestingTestStandaloneTestingHeapTest {
    pub base: TestingTest,
}

rt::derives!(TestingTestStandaloneTestingHeapTest, base: TestingTest);

impl TestingTestStandaloneTestingHeapTest {
    pub unsafe fn test_body(&self) {
        // Perform garbage collection through the StandaloneTestingHeap API.
        rt::local!(heap = StandaloneTestingHeap::construct(self.get_heap().get_heap_handle()));
        heap.start_garbage_collection();
        heap.perform_marking_step(EmbedderStackState::NoHeapPointers);
        heap.finalize_garbage_collection(EmbedderStackState::NoHeapPointers);
    }
}

pub static TESTING_TEST_STANDALONE_TESTING_HEAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_testing_test_standalone_testing_heap_test_test_info() {
    *TESTING_TEST_STANDALONE_TESTING_HEAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestingTest".p(), rt::zeroed!(allocator<i8>))).0), c"StandaloneTestingHeap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/testing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_testing_test(), SuiteApiResolver::<TestingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/testing-unittest.cc".p(), 55), SuiteApiResolver::<TestingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/testing-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestingTestStandaloneTestingHeapTest>(TestFactoryImpl::<TestingTestStandaloneTestingHeapTest>::new_testing_test_standalone_testing_heap_test())).0).release().cast())
    };
}

impl TestingTestStandaloneTestingHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TESTING_TEST_STANDALONE_TESTING_HEAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTestStandaloneTestingHeapTestVtable {
    pub destroy: unsafe fn(*mut TestingTestStandaloneTestingHeapTest),
    pub delete: unsafe fn(*mut TestingTestStandaloneTestingHeapTest),
    pub set_up: unsafe fn(*mut TestingTestStandaloneTestingHeapTest),
    pub tear_down: unsafe fn(*mut TestingTestStandaloneTestingHeapTest),
    pub test_body: unsafe fn(*mut TestingTestStandaloneTestingHeapTest),
    pub setup: unsafe fn(*mut TestingTestStandaloneTestingHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TESTING_TEST_STANDALONE_TESTING_HEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<TestingTestStandaloneTestingHeapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestingTestStandaloneTestingHeapTestVtable {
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

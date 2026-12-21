// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/caged-heap-unittest.cc

use std::ptr;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTableAge, CagedHeapLocalData};
use crate::lib::memory::{
    UniquePtrCagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest,
    UniquePtrCagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_caged_heap_death_test, get_type_id_caged_heap_test,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::expect_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapDeathTest {
    pub base: TestWithHeap,
}

rt::derives!(CagedHeapDeathTest, base: TestWithHeap);

impl CagedHeapDeathTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CAGED_HEAP_DEATH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapDeathTestVtable {
    pub destroy: unsafe fn(*mut CagedHeapDeathTest),
    pub delete: unsafe fn(*mut CagedHeapDeathTest),
    pub set_up: unsafe fn(*mut CagedHeapDeathTest),
    pub tear_down: unsafe fn(*mut CagedHeapDeathTest),
    pub test_body: unsafe fn(*mut CagedHeapDeathTest),
    pub setup: unsafe fn(*mut CagedHeapDeathTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CAGED_HEAP_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<CagedHeapDeathTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CagedHeapDeathTestVtable {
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
pub struct CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest {
    pub base: CagedHeapDeathTest,
}

rt::derives!(CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest, base: CagedHeapDeathTest);

impl CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        // Test cannot run if Generational GC was already enabled.
        assert_false!(
            Heap::from_mut(self.get_heap()).generational_gc_supported(),
            c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc",
            c"Heap::From(GetHeap())->generational_gc_supported()",
            20
        );
        expect_death_if_supported!(
            CagedHeapLocalData::get().age_table.set_age(0, AgeTableAge::Old),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"CagedHeapLocalData::Get().age_table.SetAge(0, AgeTable::Age::kOld)",
            c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc",
            23
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CagedHeapDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"AgeTableUncommittedBeforeGenerationalGCEnabled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 18)).0), get_type_id_caged_heap_death_test(), SuiteApiResolver::<CagedHeapDeathTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".p(), 18), SuiteApiResolver::<CagedHeapDeathTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".p(), 18), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest>(TestFactoryImpl::<CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest>::new_caged_heap_death_test_age_table_uncommitted_before_generational_gc_enabled_test())).0).release().cast())
    };
}

impl CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CagedHeapDeathTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CAGED_HEAP_DEATH_TEST_AGE_TABLE_UNCOMMITTED_BEFORE_GENERATIONAL_GC_ENABLED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CagedHeapDeathTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTestVtable {
    pub destroy: unsafe fn(*mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest),
    pub delete: unsafe fn(*mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest),
    pub set_up: unsafe fn(*mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest),
    pub tear_down: unsafe fn(*mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest),
    pub test_body: unsafe fn(*mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest),
    pub setup: unsafe fn(
        *mut CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CAGED_HEAP_DEATH_TEST_AGE_TABLE_UNCOMMITTED_BEFORE_GENERATIONAL_GC_ENABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CagedHeapDeathTestAgeTableUncommittedBeforeGenerationalGCEnabledTestVtable {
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
pub struct CagedHeapTest {
    pub base: TestWithHeap,
}

rt::derives!(CagedHeapTest, base: TestWithHeap);

impl CagedHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CAGED_HEAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapTestVtable {
    pub destroy: unsafe fn(*mut CagedHeapTest),
    pub delete: unsafe fn(*mut CagedHeapTest),
    pub set_up: unsafe fn(*mut CagedHeapTest),
    pub tear_down: unsafe fn(*mut CagedHeapTest),
    pub test_body: unsafe fn(*mut CagedHeapTest),
    pub setup: unsafe fn(*mut CagedHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CAGED_HEAP_TEST_VTABLE: rt::Const<(rt::VTable<CagedHeapTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CagedHeapTestVtable {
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
pub struct CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest {
    pub base: CagedHeapTest,
}

rt::derives!(CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest, base: CagedHeapTest);

impl CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest {
    pub unsafe fn test_body(&self) {
        // Test cannot run if Generational GC was already enabled.
        assert_false!(
            Heap::from_mut(self.get_heap()).generational_gc_supported(),
            c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc",
            c"Heap::From(GetHeap())->generational_gc_supported()",
            30
        );
        CagedHeap::commit_age_table(self.get_platform().get_page_allocator());
        expect_eq_2!(
            Ptr::to(&mut CagedHeapLocalData::get().age_table.get_age(0)),
            Ptr::to(&mut AgeTableAge::Old),
            AgeTableAge,
            AgeTableAge,
            c"CagedHeapLocalData::Get().age_table.GetAge(0)",
            c"AgeTable::Age::kOld",
            c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc",
            33
        );
    }
}

pub static CAGED_HEAP_TEST_AGE_TABLE_COMMITTED_AFTER_GENERATIONAL_GC_ENABLED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_caged_heap_test_age_table_committed_after_generational_gc_enabled_test_test_info() {
    *CAGED_HEAP_TEST_AGE_TABLE_COMMITTED_AFTER_GENERATIONAL_GC_ENABLED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CagedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"AgeTableCommittedAfterGenerationalGCEnabled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 28)).0), get_type_id_caged_heap_test(), SuiteApiResolver::<CagedHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".p(), 28), SuiteApiResolver::<CagedHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".p(), 28), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest>(TestFactoryImpl::<CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest>::new_caged_heap_test_age_table_committed_after_generational_gc_enabled_test())).0).release().cast())
    };
}

impl CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CagedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CAGED_HEAP_TEST_AGE_TABLE_COMMITTED_AFTER_GENERATIONAL_GC_ENABLED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CagedHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTestVtable {
    pub destroy: unsafe fn(*mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest),
    pub delete: unsafe fn(*mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest),
    pub set_up: unsafe fn(*mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest),
    pub tear_down: unsafe fn(*mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest),
    pub test_body: unsafe fn(*mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest),
    pub setup: unsafe fn(
        *mut CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CAGED_HEAP_TEST_AGE_TABLE_COMMITTED_AFTER_GENERATIONAL_GC_ENABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CagedHeapTestAgeTableCommittedAfterGenerationalGCEnabledTestVtable {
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

// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/basic-slot-set-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrBasicSlotSetInsertAndLookup1Test, UniquePtrBasicSlotSetInsertAndLookup2Test,
    UniquePtrBasicSlotSetIterateFromHalfwayTest, UniquePtrBasicSlotSetIterateTest,
    UniquePtrBasicSlotSetRemoveRangeTest, UniquePtrBasicSlotSetRemoveTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false_2, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

pub const TEST_GRANULARITY: usize = size_of::<Ptr<rt::c_void>>();

pub const TEST_PAGE_SIZE: usize = 1 << 17;

pub const BUCKETS_TEST_PAGE: usize = (TEST_PAGE_SIZE + 8 * BasicSlotSet::<8>::BITS_PER_BUCKET as usize - 1)
    / (8 * BasicSlotSet::<8>::BITS_PER_BUCKET as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetInsertAndLookup1Test {
    pub base: Test,
}

rt::derives!(BasicSlotSetInsertAndLookup1Test, base: Test);

impl BasicSlotSetInsertAndLookup1Test {
    pub unsafe fn test_body(&self) {
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            {
                expect_false_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    24
                );
            }
            i += TEST_GRANULARITY;
        }
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            set.insert::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(i);
            i += TEST_GRANULARITY;
        }
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            {
                expect_true_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    30
                );
            }
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::delete(set);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BasicSlotSet".p(), rt::zeroed!(allocator<i8>))).0),
            c"InsertAndLookup1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    21,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                21,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                21,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBasicSlotSetInsertAndLookup1Test>(
                    TestFactoryImpl::<BasicSlotSetInsertAndLookup1Test>::new_basic_slot_set_insert_and_lookup1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BasicSlotSetInsertAndLookup1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BASIC_SLOT_SET_INSERT_AND_LOOKUP1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetInsertAndLookup1TestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test),
    pub delete: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test),
    pub set_up: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test),
    pub tear_down: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test),
    pub test_body: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test),
    pub setup: unsafe fn(*mut BasicSlotSetInsertAndLookup1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_INSERT_AND_LOOKUP1_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicSlotSetInsertAndLookup1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BasicSlotSetInsertAndLookup1TestVtable {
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
pub struct BasicSlotSetInsertAndLookup2Test {
    pub base: Test,
}

rt::derives!(BasicSlotSetInsertAndLookup2Test, base: Test);

impl BasicSlotSetInsertAndLookup2Test {
    pub unsafe fn test_body(&self) {
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 7 == 0 {
                set.insert::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(i);
            }
            i += TEST_GRANULARITY;
        }
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 7 == 0 {
                expect_true_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    44
                );
            } else {
                expect_false_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    46
                );
            }
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::delete(set);
    }
}

pub static BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_basic_slot_set_insert_and_lookup2_test_test_info() {
    *BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BasicSlotSet".p(), rt::zeroed!(allocator<i8>))).0),
            c"InsertAndLookup2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    35,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                35,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                35,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBasicSlotSetInsertAndLookup2Test>(
                    TestFactoryImpl::<BasicSlotSetInsertAndLookup2Test>::new_basic_slot_set_insert_and_lookup2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BasicSlotSetInsertAndLookup2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetInsertAndLookup2TestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test),
    pub delete: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test),
    pub set_up: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test),
    pub tear_down: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test),
    pub test_body: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test),
    pub setup: unsafe fn(*mut BasicSlotSetInsertAndLookup2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_INSERT_AND_LOOKUP2_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicSlotSetInsertAndLookup2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BasicSlotSetInsertAndLookup2TestVtable {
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
pub struct BasicSlotSetIterateTest {
    pub base: Test,
}

rt::derives!(BasicSlotSetIterateTest, base: Test);

impl BasicSlotSetIterateTest {
    pub unsafe fn test_body(&self) {
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 7 == 0 {
                set.insert::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(i);
            }
            i += TEST_GRANULARITY;
        }
        set.iterate::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(
            0,
            0,
            BUCKETS_TEST_PAGE,
            |slot: usize| if slot % 3 == 0 { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT },
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 21 == 0 {
                expect_true_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    74
                );
            } else {
                expect_false_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    76
                );
            }
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::delete(set);
    }
}

pub static BASIC_SLOT_SET_ITERATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_basic_slot_set_iterate_test_test_info() {
    *BASIC_SLOT_SET_ITERATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BasicSlotSet".p(), rt::zeroed!(allocator<i8>))).0),
            c"Iterate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    52,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                52,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                52,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBasicSlotSetIterateTest>(TestFactoryImpl::<
                    BasicSlotSetIterateTest,
                >::new_basic_slot_set_iterate_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BasicSlotSetIterateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BASIC_SLOT_SET_ITERATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetIterateTestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetIterateTest),
    pub delete: unsafe fn(*mut BasicSlotSetIterateTest),
    pub set_up: unsafe fn(*mut BasicSlotSetIterateTest),
    pub tear_down: unsafe fn(*mut BasicSlotSetIterateTest),
    pub test_body: unsafe fn(*mut BasicSlotSetIterateTest),
    pub setup: unsafe fn(*mut BasicSlotSetIterateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_ITERATE_TEST_VTABLE: rt::Const<(rt::VTable<BasicSlotSetIterateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BasicSlotSetIterateTestVtable {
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
pub struct BasicSlotSetIterateFromHalfwayTest {
    pub base: Test,
}

rt::derives!(BasicSlotSetIterateFromHalfwayTest, base: Test);

impl BasicSlotSetIterateFromHalfwayTest {
    pub unsafe fn test_body(&self) {
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 7 == 0 {
                set.insert::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(i);
            }
            i += TEST_GRANULARITY;
        }
        set.iterate::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(
            0,
            BUCKETS_TEST_PAGE / 2,
            BUCKETS_TEST_PAGE,
            |slot: usize| if slot % 3 == 0 { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT },
            EmptyBucketMode::KEEP_EMPTY_BUCKETS,
        );
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i < TEST_PAGE_SIZE / 2 && i % 7 == 0 {
                expect_true_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    105
                );
            } else if i >= TEST_PAGE_SIZE / 2 && i % 21 == 0 {
                expect_true_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    107
                );
            } else {
                expect_false_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    109
                );
            }
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::delete(set);
    }
}

pub static BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_basic_slot_set_iterate_from_halfway_test_test_info() {
    *BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BasicSlotSet".p(), rt::zeroed!(allocator<i8>))).0),
            c"IterateFromHalfway".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    83,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                83,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                83,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBasicSlotSetIterateFromHalfwayTest>(
                    TestFactoryImpl::<BasicSlotSetIterateFromHalfwayTest>::new_basic_slot_set_iterate_from_halfway_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BasicSlotSetIterateFromHalfwayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetIterateFromHalfwayTestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest),
    pub delete: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest),
    pub set_up: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest),
    pub tear_down: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest),
    pub test_body: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest),
    pub setup: unsafe fn(*mut BasicSlotSetIterateFromHalfwayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_ITERATE_FROM_HALFWAY_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicSlotSetIterateFromHalfwayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BasicSlotSetIterateFromHalfwayTestVtable {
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
pub struct BasicSlotSetRemoveTest {
    pub base: Test,
}

rt::derives!(BasicSlotSetRemoveTest, base: Test);

impl BasicSlotSetRemoveTest {
    pub unsafe fn test_body(&self) {
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 7 == 0 {
                set.insert::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(i);
            }
            i += TEST_GRANULARITY;
        }
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 3 != 0 {
                set.remove(i);
            }
            i += TEST_GRANULARITY;
        }
        let mut i: usize = 0;
        while i < TEST_PAGE_SIZE {
            if i % 21 == 0 {
                expect_true_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    133
                );
            } else {
                expect_false_2!(
                    set.lookup(i),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(i)",
                    135
                );
            }
            i += TEST_GRANULARITY;
        }
        BasicSlotSet::delete(set);
    }
}

pub static BASIC_SLOT_SET_REMOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_basic_slot_set_remove_test_test_info() {
    *BASIC_SLOT_SET_REMOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BasicSlotSet".p(), rt::zeroed!(allocator<i8>))).0),
            c"Remove".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    116,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                116,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                116,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBasicSlotSetRemoveTest>(TestFactoryImpl::<
                    BasicSlotSetRemoveTest,
                >::new_basic_slot_set_remove_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BasicSlotSetRemoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BASIC_SLOT_SET_REMOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetRemoveTestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetRemoveTest),
    pub delete: unsafe fn(*mut BasicSlotSetRemoveTest),
    pub set_up: unsafe fn(*mut BasicSlotSetRemoveTest),
    pub tear_down: unsafe fn(*mut BasicSlotSetRemoveTest),
    pub test_body: unsafe fn(*mut BasicSlotSetRemoveTest),
    pub setup: unsafe fn(*mut BasicSlotSetRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_REMOVE_TEST_VTABLE: rt::Const<(rt::VTable<BasicSlotSetRemoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BasicSlotSetRemoveTestVtable {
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

pub unsafe fn check_remove_range_on(start: u32, end: u32) {
    let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
    let first = if start == 0 { 0usize } else { (start as usize).wrapping_sub(TEST_GRANULARITY) } as u32;
    let last = if end as usize == TEST_PAGE_SIZE { end as usize - TEST_GRANULARITY } else { end as usize } as u32;
    {
        let mut t = rt::room!([EmptyBucketMode; 2]);
        *t.p().cast::<EmptyBucketMode>().m() = EmptyBucketMode::FREE_EMPTY_BUCKETS;
        *t.p().cast::<EmptyBucketMode>().add(1).m() = EmptyBucketMode::KEEP_EMPTY_BUCKETS;
        let range = initializer_list::<EmptyBucketMode>::of(t.p().raw());
        for mode in rt::values(range.begin(), range.end()) {
            let mut i = first;
            while i <= last {
                set.insert::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(
                    i as usize,
                );
                i = i.wrapping_add(TEST_GRANULARITY as u32);
            }
            set.remove_range::<{ BasicSlotSet::<8>::BITS_PER_BUCKET }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(
                start as usize,
                end as usize,
                BUCKETS_TEST_PAGE,
                mode,
            );
            if first != start {
                expect_true_2!(
                    set.lookup(first as usize),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(first)",
                    154
                );
            }
            if last == end {
                expect_true_2!(
                    set.lookup(last as usize),
                    c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                    c"set->Lookup(last)",
                    157
                );
            }
            let mut i = start as usize;
            while i < end as usize {
                {
                    expect_false_2!(
                        set.lookup(i),
                        c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                        c"set->Lookup(i)",
                        160
                    );
                }
                i += TEST_GRANULARITY;
            }
        }
    }
    BasicSlotSet::delete(set);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetRemoveRangeTest {
    pub base: Test,
}

rt::derives!(BasicSlotSetRemoveRangeTest, base: Test);

impl BasicSlotSetRemoveRangeTest {
    pub unsafe fn test_body(&self) {
        check_remove_range_on(0, TEST_PAGE_SIZE as u32);
        check_remove_range_on((1 * TEST_GRANULARITY) as u32, (1023 * TEST_GRANULARITY) as u32);
        let mut start: u32 = 0;
        while start <= 32 {
            check_remove_range_on(
                start.wrapping_mul(TEST_GRANULARITY as u32),
                (start + 1).wrapping_mul(TEST_GRANULARITY as u32),
            );
            check_remove_range_on(
                start.wrapping_mul(TEST_GRANULARITY as u32),
                (start + 2).wrapping_mul(TEST_GRANULARITY as u32),
            );
            for i in 0..rt::len(TEST_BODY_ENDS.p()) {
                let mut k: i32 = -3;
                while k <= 3 {
                    let end = (*TEST_BODY_ENDS.p().cast::<u32>().add(i)).wrapping_add(k as u32);
                    if start < end {
                        check_remove_range_on(
                            start.wrapping_mul(TEST_GRANULARITY as u32),
                            end.wrapping_mul(TEST_GRANULARITY as u32),
                        );
                    }
                    k += 1;
                }
            }
            start += 1;
        }
        let set = BasicSlotSet::<8>::allocate(BUCKETS_TEST_PAGE);
        {
            let mut t = rt::room!([EmptyBucketMode; 2]);
            *t.p().cast::<EmptyBucketMode>().m() = EmptyBucketMode::FREE_EMPTY_BUCKETS;
            *t.p().cast::<EmptyBucketMode>().add(1).m() = EmptyBucketMode::KEEP_EMPTY_BUCKETS;
            let range = initializer_list::<EmptyBucketMode>::of(t.p().raw());
            for mode in rt::values(range.begin(), range.end()) {
                set.insert::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(
                    TEST_PAGE_SIZE / 2,
                );
                set.remove_range::<{ BasicSlotSet::<8>::BITS_PER_BUCKET }, { BasicSlotSet::<8>::BITS_PER_BUCKET_LOG2 }>(0, TEST_PAGE_SIZE, BUCKETS_TEST_PAGE, mode);
                let mut i: u32 = 0;
                while (i as usize) < TEST_PAGE_SIZE {
                    {
                        expect_false_2!(
                            set.lookup(i as usize),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc",
                            c"set->Lookup(i)",
                            191
                        );
                    }
                    i += TEST_GRANULARITY as u32;
                }
            }
        }
        BasicSlotSet::delete(set);
    }
}

pub static BASIC_SLOT_SET_REMOVE_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_basic_slot_set_remove_range_test_test_info() {
    *BASIC_SLOT_SET_REMOVE_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BasicSlotSet".p(), rt::zeroed!(allocator<i8>))).0),
            c"RemoveRange".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    167,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                167,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".p(),
                167,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBasicSlotSetRemoveRangeTest>(
                    TestFactoryImpl::<BasicSlotSetRemoveRangeTest>::new_basic_slot_set_remove_range_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static TEST_BODY_ENDS: rt::Const<[u32; 7]> = rt::Const::new([32, 64, 100, 128, 1024, 1500, 2048]);

impl BasicSlotSetRemoveRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BASIC_SLOT_SET_REMOVE_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSetRemoveRangeTestVtable {
    pub destroy: unsafe fn(*mut BasicSlotSetRemoveRangeTest),
    pub delete: unsafe fn(*mut BasicSlotSetRemoveRangeTest),
    pub set_up: unsafe fn(*mut BasicSlotSetRemoveRangeTest),
    pub tear_down: unsafe fn(*mut BasicSlotSetRemoveRangeTest),
    pub test_body: unsafe fn(*mut BasicSlotSetRemoveRangeTest),
    pub setup: unsafe fn(*mut BasicSlotSetRemoveRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_SLOT_SET_REMOVE_RANGE_TEST_VTABLE: rt::Const<(rt::VTable<BasicSlotSetRemoveRangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BasicSlotSetRemoveRangeTestVtable {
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

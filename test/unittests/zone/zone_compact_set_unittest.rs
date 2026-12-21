// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-compact-set-unittest.cc

use crate::src::zone::zone_compact_set::{HandleToPointer, PointerToHandle};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, expect_eq, expect_false, expect_false_2, expect_true, expect_true_2,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrZoneCompactSetTestContainsEmptySubsetTest, UniquePtrZoneCompactSetTestContainsMultiElementSubsetTest,
    UniquePtrZoneCompactSetTestContainsSingleElementSubsetTest,
    UniquePtrZoneCompactSetTestDoesNotContainsNonSubsetTest, UniquePtrZoneCompactSetTestDuplicateValueTest,
    UniquePtrZoneCompactSetTestEmptyTest, UniquePtrZoneCompactSetTestMultipleValueTest,
    UniquePtrZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest,
    UniquePtrZoneCompactSetTestRemoveFromMultipleValueTest, UniquePtrZoneCompactSetTestRemoveNonExistentTest,
    UniquePtrZoneCompactSetTestRemoveSingleValueTest, UniquePtrZoneCompactSetTestSingleValueTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_zone_compact_set_test;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::TestWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{EqHelper, TestSetupShouldBeSpelledSetUp};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleLike {
    pub ptr: Ptr<i32>,
}

pub unsafe fn eq(lhs: HandleLike, rhs: HandleLike) -> bool { lhs.ptr == rhs.ptr }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTraitsHandleLike {
    pub _empty: u8,
}

impl ZoneCompactSetTraitsHandleLike {
    #[inline]
    pub unsafe fn handle_to_pointer(handle: HandleLike) -> Ptr<i32> { handle.ptr }

    #[inline]
    pub unsafe fn pointer_to_handle(ptr: Ptr<i32>) -> HandleLike { HandleLike { ptr } }
}

rt::forward!(ZoneCompactSetTraitsHandleLike as HandleToPointer<HandleLike, i32>: handle_to_pointer(handle: HandleLike) -> Ptr<i32> = Self::handle_to_pointer);
rt::forward!(ZoneCompactSetTraitsHandleLike as PointerToHandle<i32, HandleLike>: pointer_to_handle(ptr: Ptr<i32>) -> HandleLike = Self::pointer_to_handle);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTest {
    pub base: TestWithZone,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTest, base: TestWithZone);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn new_handle_like(&self, value: i32) -> HandleLike { HandleLike { ptr: self.zone().make(value) } }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_VTABLE: rt::Const<(rt::VTable<ZoneCompactSetTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ZoneCompactSetTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestEmptyTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestEmptyTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestEmptyTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"0u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            39
        );
        expect_true_2!(
            zone_compact_set.is_empty(),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.is_empty()",
            40
        );
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    36,
                ))
                .0,
            ),
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(),
                36,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(),
                36,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestEmptyTest>(
                    TestFactoryImpl::<ZoneCompactSetTestEmptyTest>::new_zone_compact_set_test_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestEmptyTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestEmptyTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestEmptyTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestEmptyTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestEmptyTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<ZoneCompactSetTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ZoneCompactSetTestEmptyTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestSingleValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestSingleValueTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestSingleValueTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle = self.new_handle_like(5);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle, self.zone());
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"1u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            49
        );
        expect_false!(
            zone_compact_set.is_empty(),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.is_empty()",
            50
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_handle_like(c"zone_compact_set.at(0)".p(), c"handle".p(), Ptr::to(&mut zone_compact_set.at::<ZoneCompactSetTraitsHandleLike, i32>(0)), handle.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(),
                        51,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(
            zone_compact_set.contains_handle(handle),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle)",
            52
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_SINGLE_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_single_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_SINGLE_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SingleValue".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    43,
                ))
                .0,
            ),
            get_type_id_zone_compact_set_test(),
            SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(),
                43,
            ),
            SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(),
                43,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestSingleValueTest>(
                    TestFactoryImpl::<ZoneCompactSetTestSingleValueTest>::new_zone_compact_set_test_single_value_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestSingleValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_SINGLE_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestSingleValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestSingleValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestSingleValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestSingleValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestSingleValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestSingleValueTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestSingleValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_SINGLE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestSingleValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestSingleValueTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestMultipleValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestMultipleValueTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestMultipleValueTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = self.new_handle_like(5);
        let handle2 = self.new_handle_like(8);
        let handle3 = self.new_handle_like(2);
        let handle4 = self.new_handle_like(1);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle3, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle4, self.zone());
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 4),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"4u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            68
        );
        expect_false!(
            zone_compact_set.is_empty(),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.is_empty()",
            69
        );
        expect_true!(
            zone_compact_set.contains_handle(handle1),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle1)",
            71
        );
        expect_true!(
            zone_compact_set.contains_handle(handle2),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle2)",
            72
        );
        expect_true!(
            zone_compact_set.contains_handle(handle3),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle3)",
            73
        );
        expect_true_2!(
            zone_compact_set.contains_handle(handle4),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle4)",
            74
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_MULTIPLE_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_multiple_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_MULTIPLE_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultipleValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_zone_compact_set_test(), SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 55), SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestMultipleValueTest>(TestFactoryImpl::<ZoneCompactSetTestMultipleValueTest>::new_zone_compact_set_test_multiple_value_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestMultipleValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_MULTIPLE_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestMultipleValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestMultipleValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_MULTIPLE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestMultipleValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestMultipleValueTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestDuplicateValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestDuplicateValueTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestDuplicateValueTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = self.new_handle_like(5);
        let handle2 = self.new_handle_like(8);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"2u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            88
        );
        expect_false!(
            zone_compact_set.is_empty(),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.is_empty()",
            89
        );
        expect_true!(
            zone_compact_set.contains_handle(handle1),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle1)",
            91
        );
        expect_true_2!(
            zone_compact_set.contains_handle(handle2),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle2)",
            92
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_DUPLICATE_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_duplicate_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_DUPLICATE_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0), c"DuplicateValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_zone_compact_set_test(), SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 77), SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestDuplicateValueTest>(TestFactoryImpl::<ZoneCompactSetTestDuplicateValueTest>::new_zone_compact_set_test_duplicate_value_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestDuplicateValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_DUPLICATE_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestDuplicateValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestDuplicateValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_DUPLICATE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestDuplicateValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestDuplicateValueTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveSingleValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestRemoveSingleValueTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveSingleValueTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = self.new_handle_like(5);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"1u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            102
        );
        zone_compact_set.remove::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"0u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            106
        );
        expect_true!(
            zone_compact_set.is_empty(),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.is_empty()",
            107
        );
        expect_false_2!(
            zone_compact_set.contains_handle(handle1),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle1)",
            109
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_SINGLE_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_remove_single_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_REMOVE_SINGLE_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemoveSingleValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 95)).0), get_type_id_zone_compact_set_test(), SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 95), SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 95), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestRemoveSingleValueTest>(TestFactoryImpl::<ZoneCompactSetTestRemoveSingleValueTest>::new_zone_compact_set_test_remove_single_value_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveSingleValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_REMOVE_SINGLE_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveSingleValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestRemoveSingleValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_SINGLE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestRemoveSingleValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestRemoveSingleValueTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveFromMultipleValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestRemoveFromMultipleValueTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveFromMultipleValueTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = self.new_handle_like(5);
        let handle2 = self.new_handle_like(8);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"2u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            121
        );
        zone_compact_set.remove::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"1u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            125
        );
        expect_false!(
            zone_compact_set.is_empty(),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.is_empty()",
            126
        );
        expect_false!(
            zone_compact_set.contains_handle(handle1),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle1)",
            128
        );
        expect_true_2!(
            zone_compact_set.contains_handle(handle2),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle2)",
            129
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_FROM_MULTIPLE_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_remove_from_multiple_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_REMOVE_FROM_MULTIPLE_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemoveFromMultipleValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 112)).0), get_type_id_zone_compact_set_test(), SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 112), SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 112), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestRemoveFromMultipleValueTest>(TestFactoryImpl::<ZoneCompactSetTestRemoveFromMultipleValueTest>::new_zone_compact_set_test_remove_from_multiple_value_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveFromMultipleValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_REMOVE_FROM_MULTIPLE_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveFromMultipleValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestRemoveFromMultipleValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_FROM_MULTIPLE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestRemoveFromMultipleValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestRemoveFromMultipleValueTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = self.new_handle_like(5);
        let handle2 = self.new_handle_like(8);
        let handle3 = self.new_handle_like(1);
        let handle4 = self.new_handle_like(2);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle3, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle4, self.zone());
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 4),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"4u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            145
        );
        zone_compact_set.remove::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"3u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            149
        );
        expect_false!(
            zone_compact_set.is_empty(),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.is_empty()",
            150
        );
        expect_true!(
            zone_compact_set.contains_handle(handle1),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle1)",
            152
        );
        expect_false!(
            zone_compact_set.contains_handle(handle2),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle2)",
            153
        );
        expect_true!(
            zone_compact_set.contains_handle(handle3),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle3)",
            154
        );
        expect_true_2!(
            zone_compact_set.contains_handle(handle4),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle4)",
            155
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_FROM_EVEN_MORE_MULTIPLE_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_remove_from_even_more_multiple_value_test_test_info() {
    *ZONE_COMPACT_SET_TEST_REMOVE_FROM_EVEN_MORE_MULTIPLE_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemoveFromEvenMoreMultipleValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 132)).0), get_type_id_zone_compact_set_test(), SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 132), SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 132), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest>(TestFactoryImpl::<ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest>::new_zone_compact_set_test_remove_from_even_more_multiple_value_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_REMOVE_FROM_EVEN_MORE_MULTIPLE_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest),
    pub setup:
        unsafe fn(*mut ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_FROM_EVEN_MORE_MULTIPLE_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestRemoveFromEvenMoreMultipleValueTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveNonExistentTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestRemoveNonExistentTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveNonExistentTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = self.new_handle_like(5);
        let handle2 = self.new_handle_like(8);
        let handle3 = self.new_handle_like(1);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        zone_compact_set.remove::<ZoneCompactSetTraitsHandleLike, i32>(handle3, self.zone());
        expect_eq!(
            Ptr::to(&mut zone_compact_set.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"zone_compact_set.size()",
            c"2u",
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            170
        );
        expect_false!(
            zone_compact_set.is_empty(),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.is_empty()",
            171
        );
        expect_true!(
            zone_compact_set.contains_handle(handle1),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle1)",
            173
        );
        expect_true!(
            zone_compact_set.contains_handle(handle2),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle2)",
            174
        );
        expect_false_2!(
            zone_compact_set.contains_handle(handle3),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(handle3)",
            175
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_NON_EXISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_remove_non_existent_test_test_info() {
    *ZONE_COMPACT_SET_TEST_REMOVE_NON_EXISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemoveNonExistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_zone_compact_set_test(), SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 158), SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestRemoveNonExistentTest>(TestFactoryImpl::<ZoneCompactSetTestRemoveNonExistentTest>::new_zone_compact_set_test_remove_non_existent_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestRemoveNonExistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_REMOVE_NON_EXISTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestRemoveNonExistentTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestRemoveNonExistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_REMOVE_NON_EXISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestRemoveNonExistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestRemoveNonExistentTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsEmptySubsetTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestContainsEmptySubsetTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsEmptySubsetTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let zone_compact_subset = ZoneCompactSet::<HandleLike>::new();
        let handle1 = self.new_handle_like(5);
        let handle2 = self.new_handle_like(8);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        expect_true!(
            zone_compact_set.contains::<i32>(zone_compact_subset),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(zone_compact_subset)",
            188
        );
        expect_false_2!(
            zone_compact_subset.contains::<i32>(zone_compact_set),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_subset.contains(zone_compact_set)",
            189
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_EMPTY_SUBSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_contains_empty_subset_test_test_info() {
    *ZONE_COMPACT_SET_TEST_CONTAINS_EMPTY_SUBSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContainsEmptySubset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_type_id_zone_compact_set_test(), SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 178), SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestContainsEmptySubsetTest>(TestFactoryImpl::<ZoneCompactSetTestContainsEmptySubsetTest>::new_zone_compact_set_test_contains_empty_subset_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsEmptySubsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_CONTAINS_EMPTY_SUBSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsEmptySubsetTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestContainsEmptySubsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_EMPTY_SUBSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestContainsEmptySubsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestContainsEmptySubsetTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsSingleElementSubsetTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestContainsSingleElementSubsetTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsSingleElementSubsetTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let zone_compact_subset = ZoneCompactSet::<HandleLike>::new();
        let handle1 = self.new_handle_like(5);
        let handle2 = self.new_handle_like(8);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        zone_compact_subset.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        expect_true!(
            zone_compact_set.contains::<i32>(zone_compact_subset),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(zone_compact_subset)",
            204
        );
        expect_false_2!(
            zone_compact_subset.contains::<i32>(zone_compact_set),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_subset.contains(zone_compact_set)",
            205
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_SINGLE_ELEMENT_SUBSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_contains_single_element_subset_test_test_info() {
    *ZONE_COMPACT_SET_TEST_CONTAINS_SINGLE_ELEMENT_SUBSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContainsSingleElementSubset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_zone_compact_set_test(), SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 192), SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestContainsSingleElementSubsetTest>(TestFactoryImpl::<ZoneCompactSetTestContainsSingleElementSubsetTest>::new_zone_compact_set_test_contains_single_element_subset_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsSingleElementSubsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_CONTAINS_SINGLE_ELEMENT_SUBSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsSingleElementSubsetTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestContainsSingleElementSubsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_SINGLE_ELEMENT_SUBSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestContainsSingleElementSubsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestContainsSingleElementSubsetTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsMultiElementSubsetTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestContainsMultiElementSubsetTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsMultiElementSubsetTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let zone_compact_subset = ZoneCompactSet::<HandleLike>::new();
        let handle1 = self.new_handle_like(5);
        let handle2 = self.new_handle_like(8);
        let handle3 = self.new_handle_like(2);
        let handle4 = self.new_handle_like(1);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle3, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle4, self.zone());
        zone_compact_subset.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        zone_compact_subset.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle3, self.zone());
        expect_true!(
            zone_compact_set.contains::<i32>(zone_compact_subset),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(zone_compact_subset)",
            225
        );
        expect_false_2!(
            zone_compact_subset.contains::<i32>(zone_compact_set),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_subset.contains(zone_compact_set)",
            226
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_MULTI_ELEMENT_SUBSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_contains_multi_element_subset_test_test_info() {
    *ZONE_COMPACT_SET_TEST_CONTAINS_MULTI_ELEMENT_SUBSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContainsMultiElementSubset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 208)).0), get_type_id_zone_compact_set_test(), SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 208), SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 208), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestContainsMultiElementSubsetTest>(TestFactoryImpl::<ZoneCompactSetTestContainsMultiElementSubsetTest>::new_zone_compact_set_test_contains_multi_element_subset_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestContainsMultiElementSubsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_CONTAINS_MULTI_ELEMENT_SUBSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestContainsMultiElementSubsetTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestContainsMultiElementSubsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_CONTAINS_MULTI_ELEMENT_SUBSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestContainsMultiElementSubsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestContainsMultiElementSubsetTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestDoesNotContainsNonSubsetTest {
    pub base: ZoneCompactSetTest,
}

#[cfg(feature = "unittests")]
rt::derives!(ZoneCompactSetTestDoesNotContainsNonSubsetTest, base: ZoneCompactSetTest);

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestDoesNotContainsNonSubsetTest {
    pub unsafe fn test_body(&self) {
        let zone_compact_set = ZoneCompactSet::<HandleLike>::new();
        let zone_compact_other_set = ZoneCompactSet::<HandleLike>::new();
        let handle1 = self.new_handle_like(5);
        let handle2 = self.new_handle_like(8);
        let handle3 = self.new_handle_like(2);
        let handle4 = self.new_handle_like(1);
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle1, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        zone_compact_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle3, self.zone());
        zone_compact_other_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle2, self.zone());
        zone_compact_other_set.insert::<ZoneCompactSetTraitsHandleLike, i32>(handle4, self.zone());
        expect_false!(
            zone_compact_set.contains::<i32>(zone_compact_other_set),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_set.contains(zone_compact_other_set)",
            245
        );
        expect_false_2!(
            zone_compact_other_set.contains::<i32>(zone_compact_set),
            c"../../test/unittests/zone/zone-compact-set-unittest.cc",
            c"zone_compact_other_set.contains(zone_compact_set)",
            246
        );
    }
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_DOES_NOT_CONTAINS_NON_SUBSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_zone_compact_set_test_does_not_contains_non_subset_test_test_info() {
    *ZONE_COMPACT_SET_TEST_DOES_NOT_CONTAINS_NON_SUBSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ZoneCompactSetTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoesNotContainsNonSubset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 229)).0), get_type_id_zone_compact_set_test(), SuiteApiResolver::<ZoneCompactSetTest>::get_set_up_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 229), SuiteApiResolver::<ZoneCompactSetTest>::get_tear_down_case_or_suite(c"../../test/unittests/zone/zone-compact-set-unittest.cc".p(), 229), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrZoneCompactSetTestDoesNotContainsNonSubsetTest>(TestFactoryImpl::<ZoneCompactSetTestDoesNotContainsNonSubsetTest>::new_zone_compact_set_test_does_not_contains_non_subset_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl ZoneCompactSetTestDoesNotContainsNonSubsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneCompactSetTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ZONE_COMPACT_SET_TEST_DOES_NOT_CONTAINS_NON_SUBSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneCompactSetTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTestDoesNotContainsNonSubsetTestVtable {
    pub destroy: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest),
    pub delete: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest),
    pub set_up: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest),
    pub tear_down: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest),
    pub test_body: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest),
    pub setup: unsafe fn(*mut ZoneCompactSetTestDoesNotContainsNonSubsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ZONE_COMPACT_SET_TEST_DOES_NOT_CONTAINS_NON_SUBSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ZoneCompactSetTestDoesNotContainsNonSubsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneCompactSetTestDoesNotContainsNonSubsetTestVtable {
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

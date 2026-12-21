// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-maybe-unittest.cc

use std::ptr;
use crate::include::v8_maybe::{just, nothing};
use crate::lib::memory::{UniquePtrMaybeTestAllowMovableTypesTest, allocator, make_unique};
use crate::lib::string::string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Movable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeTestAllowMovableTypesTest {
    pub base: Test,
}

rt::derives!(MaybeTestAllowMovableTypesTest, base: Test);

impl MaybeTestAllowMovableTypesTest {
    pub unsafe fn test_body(&self) {
        let m1 = just::<Movable>(rt::zeroed!(Movable));
        expect_true!(m1.is_just(), c"../../test/unittests/api/v8-maybe-unittest.cc", c"m1.IsJust()", 28);
        let m2 = just::<Movable>(rt::zeroed!(Movable));
        expect_true!(m2.is_just(), c"../../test/unittests/api/v8-maybe-unittest.cc", c"m2.IsJust()", 31);
        let m3 = nothing::<Movable>();
        expect_true!(m3.is_nothing(), c"../../test/unittests/api/v8-maybe-unittest.cc", c"m3.IsNothing()", 34);
        let m4 = just::<Movable>(rt::zeroed!(Movable));
        m4.from_just_move();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MaybeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AllowMovableTypes".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-maybe-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    26,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-maybe-unittest.cc".p(),
                26,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-maybe-unittest.cc".p(),
                26,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMaybeTestAllowMovableTypesTest>(
                    TestFactoryImpl::<MaybeTestAllowMovableTypesTest>::new_maybe_test_allow_movable_types_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MaybeTestAllowMovableTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MAYBE_TEST_ALLOW_MOVABLE_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeTestAllowMovableTypesTestVtable {
    pub destroy: unsafe fn(*mut MaybeTestAllowMovableTypesTest),
    pub delete: unsafe fn(*mut MaybeTestAllowMovableTypesTest),
    pub set_up: unsafe fn(*mut MaybeTestAllowMovableTypesTest),
    pub tear_down: unsafe fn(*mut MaybeTestAllowMovableTypesTest),
    pub test_body: unsafe fn(*mut MaybeTestAllowMovableTypesTest),
    pub setup: unsafe fn(*mut MaybeTestAllowMovableTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAYBE_TEST_ALLOW_MOVABLE_TYPES_TEST_VTABLE: rt::Const<(rt::VTable<MaybeTestAllowMovableTypesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MaybeTestAllowMovableTypesTestVtable {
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

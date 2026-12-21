// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/array-list-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrArrayListTestArrayListTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::common::globals::AllocationType;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayListTestArrayListTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayListTestArrayListTest, base: TestWithContext);

impl ArrayListTestArrayListTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let mut array =
            <DirectHandle<ArrayList>>::from_handle(TestWithIsolate::i_isolate(self).factory().empty_array_list());
        expect_eq_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut array.ulength()).value_move(),
            c"0u",
            c"array->ulength().value()",
            c"../../test/unittests/objects/array-list-unittest.cc",
            20
        );
        array = ArrayList::add_object(
            TestWithIsolate::i_isolate(self),
            array,
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(100),
                TestWithIsolate::i_isolate(self),
            )),
            AllocationType::Young,
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut array.ulength()).value_move(),
            c"1u",
            c"array->ulength().value()",
            c"../../test/unittests/objects/array-list-unittest.cc",
            23
        );
        expect_eq!(
            Ptr::to(&mut 100),
            Ptr::to(&mut Smi::to_int(array.get(0))),
            i32,
            i32,
            c"100",
            c"Smi::ToInt(array->get(0))",
            c"../../test/unittests/objects/array-list-unittest.cc",
            24
        );
        array = ArrayList::add_object_object(
            TestWithIsolate::i_isolate(self),
            array,
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(200),
                TestWithIsolate::i_isolate(self),
            )),
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(300),
                TestWithIsolate::i_isolate(self),
            )),
            AllocationType::Young,
        );
        expect_eq_3!(
            Ptr::to(&mut 3),
            Ptr::to(&mut array.ulength()).value_move(),
            c"3u",
            c"array->ulength().value()",
            c"../../test/unittests/objects/array-list-unittest.cc",
            28
        );
        expect_eq!(
            Ptr::to(&mut 100),
            Ptr::to(&mut Smi::to_int(array.get(0))),
            i32,
            i32,
            c"100",
            c"Smi::ToInt(array->get(0))",
            c"../../test/unittests/objects/array-list-unittest.cc",
            29
        );
        expect_eq!(
            Ptr::to(&mut 200),
            Ptr::to(&mut Smi::to_int(array.get(1))),
            i32,
            i32,
            c"200",
            c"Smi::ToInt(array->get(1))",
            c"../../test/unittests/objects/array-list-unittest.cc",
            30
        );
        expect_eq!(
            Ptr::to(&mut 300),
            Ptr::to(&mut Smi::to_int(array.get(2))),
            i32,
            i32,
            c"300",
            c"Smi::ToInt(array->get(2))",
            c"../../test/unittests/objects/array-list-unittest.cc",
            31
        );
        array.set(2, Smi::from_int(400));
        expect_eq!(
            Ptr::to(&mut 400),
            Ptr::to(&mut Smi::to_int(array.get(2))),
            i32,
            i32,
            c"400",
            c"Smi::ToInt(array->get(2))",
            c"../../test/unittests/objects/array-list-unittest.cc",
            33
        );
        array.set_value(
            2,
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).undefined_value().base.base.base,
            ),
            DEFAULT_MODE,
        );
        array.set_length(2);
        expect_eq_3!(
            Ptr::to(&mut 2),
            Ptr::to(&mut array.ulength()).value_move(),
            c"2u",
            c"array->ulength().value()",
            c"../../test/unittests/objects/array-list-unittest.cc",
            36
        );
        expect_eq!(
            Ptr::to(&mut 100),
            Ptr::to(&mut Smi::to_int(array.get(0))),
            i32,
            i32,
            c"100",
            c"Smi::ToInt(array->get(0))",
            c"../../test/unittests/objects/array-list-unittest.cc",
            37
        );
        expect_eq_2!(
            Ptr::to(&mut 200),
            Ptr::to(&mut Smi::to_int(array.get(1))),
            i32,
            i32,
            c"200",
            c"Smi::ToInt(array->get(1))",
            c"../../test/unittests/objects/array-list-unittest.cc",
            38
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ArrayListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ArrayList".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/array-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    17,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/array-list-unittest.cc".p(),
                17,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/array-list-unittest.cc".p(),
                17,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrArrayListTestArrayListTest>(
                    TestFactoryImpl::<ArrayListTestArrayListTest>::new_array_list_test_array_list_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ArrayListTestArrayListTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ARRAY_LIST_TEST_ARRAY_LIST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayListTestArrayListTestVtable {
    pub destroy: unsafe fn(*mut ArrayListTestArrayListTest),
    pub delete: unsafe fn(*mut ArrayListTestArrayListTest),
    pub set_up: unsafe fn(*mut ArrayListTestArrayListTest),
    pub tear_down: unsafe fn(*mut ArrayListTestArrayListTest),
    pub test_body: unsafe fn(*mut ArrayListTestArrayListTest),
    pub setup: unsafe fn(*mut ArrayListTestArrayListTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_LIST_TEST_ARRAY_LIST_TEST_VTABLE: rt::Const<(rt::VTable<ArrayListTestArrayListTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ArrayListTestArrayListTestVtable {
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

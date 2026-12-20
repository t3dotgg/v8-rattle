// Copyright 2013 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/objects/representation-unittest.cc

use crate::lib::memory::{UniquePtrRepresentationTestRepresentationMoreGeneralThanTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::src::base::logging::check;
use crate::src::objects::property_details::Representation;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn test_pair_positive(more_general: Representation, less_general: Representation) {
    check!(
        more_general.is_more_general_than(&raw const less_general),
        c"more_general.is_more_general_than(less_general)"
    );
}

pub unsafe fn test_pair_negative(more_general: Representation, less_general: Representation) {
    check!(
        !more_general.is_more_general_than(&raw const less_general),
        c"!more_general.is_more_general_than(less_general)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationTestRepresentationMoreGeneralThanTest {
    pub base: Test,
}

impl RepresentationTestRepresentationMoreGeneralThanTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_pair_negative(Representation::none(), Representation::none());
        test_pair_positive(Representation::smi(), Representation::none());
        test_pair_positive(Representation::heap_object(), Representation::none());
        test_pair_positive(Representation::double(), Representation::none());
        test_pair_positive(Representation::tagged(), Representation::none());
        test_pair_negative(Representation::none(), Representation::smi());
        test_pair_negative(Representation::smi(), Representation::smi());
        test_pair_negative(Representation::heap_object(), Representation::smi());
        test_pair_positive(Representation::double(), Representation::smi());
        test_pair_positive(Representation::tagged(), Representation::smi());
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRepresentationTestRepresentationMoreGeneralThanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RepresentationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RepresentationMoreGeneralThan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/representation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/representation-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/representation-unittest.cc".as_ptr(),
                45,
            ),
            UniquePtrRepresentationTestRepresentationMoreGeneralThanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RepresentationTestRepresentationMoreGeneralThanTest>>(TestFactoryImplVtable::<RepresentationTestRepresentationMoreGeneralThanTest>::new_representation_test_representation_more_general_than_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RepresentationTestRepresentationMoreGeneralThanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const REPRESENTATION_TEST_REPRESENTATION_MORE_GENERAL_THAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationTestRepresentationMoreGeneralThanTestVtable {
    pub destroy: unsafe fn(*mut RepresentationTestRepresentationMoreGeneralThanTest),
    pub delete: unsafe fn(*mut RepresentationTestRepresentationMoreGeneralThanTest),
    pub set_up: unsafe fn(*mut RepresentationTestRepresentationMoreGeneralThanTest),
    pub tear_down: unsafe fn(*mut RepresentationTestRepresentationMoreGeneralThanTest),
    pub test_body: unsafe fn(*mut RepresentationTestRepresentationMoreGeneralThanTest),
    pub setup:
        unsafe fn(*mut RepresentationTestRepresentationMoreGeneralThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REPRESENTATION_TEST_REPRESENTATION_MORE_GENERAL_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RepresentationTestRepresentationMoreGeneralThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepresentationTestRepresentationMoreGeneralThanTestVtable {
        destroy: RepresentationTestRepresentationMoreGeneralThanTest::destroy,
        delete: |p0| unsafe {
            RepresentationTestRepresentationMoreGeneralThanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RepresentationTestRepresentationMoreGeneralThanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

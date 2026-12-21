// Copyright 2006-2008 the V8 project authors. All rights reserved.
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
// From test/unittests/numbers/diy-fp-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrDiyFpTestMultiplyTest, UniquePtrDiyFpTestSubtractTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::logging::{check_eq, check_eq_2};
use crate::src::base::numbers::diy_fp::DiyFp;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiyFpTestSubtractTest {
    pub base: Test,
}

rt::derives!(DiyFpTestSubtractTest, base: Test);

impl DiyFpTestSubtractTest {
    pub unsafe fn test_body(&self) {
        let diy_fp1 = DiyFp::with_usize(3, 0);
        let diy_fp2 = DiyFp::with_usize(1, 0);
        let diff = DiyFp::minus(diy_fp1, diy_fp2);
        check_eq_2!(2, diff.f(), c"2 == diff.f()");
        check_eq!(0, diff.e(), c"0 == diff.e()");
        diy_fp1.subtract(diy_fp2);
        check_eq_2!(2, diy_fp1.f(), c"2 == diy_fp1.f()");
        check_eq!(0, diy_fp1.e(), c"0 == diy_fp1.e()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DiyFpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Subtract".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/numbers/diy-fp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    42,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/diy-fp-unittest.cc".p(),
                42,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/diy-fp-unittest.cc".p(),
                42,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDiyFpTestSubtractTest>(TestFactoryImpl::<
                    DiyFpTestSubtractTest,
                >::new_diy_fp_test_subtract_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DiyFpTestSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DIY_FP_TEST_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiyFpTestSubtractTestVtable {
    pub destroy: unsafe fn(*mut DiyFpTestSubtractTest),
    pub delete: unsafe fn(*mut DiyFpTestSubtractTest),
    pub set_up: unsafe fn(*mut DiyFpTestSubtractTest),
    pub tear_down: unsafe fn(*mut DiyFpTestSubtractTest),
    pub test_body: unsafe fn(*mut DiyFpTestSubtractTest),
    pub setup: unsafe fn(*mut DiyFpTestSubtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIY_FP_TEST_SUBTRACT_TEST_VTABLE: rt::Const<(rt::VTable<DiyFpTestSubtractTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DiyFpTestSubtractTestVtable {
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
pub struct DiyFpTestMultiplyTest {
    pub base: Test,
}

rt::derives!(DiyFpTestMultiplyTest, base: Test);

impl DiyFpTestMultiplyTest {
    pub unsafe fn test_body(&self) {
        let mut diy_fp1 = DiyFp::with_usize(3, 0);
        let mut diy_fp2 = DiyFp::with_usize(2, 0);
        let mut product = DiyFp::times(diy_fp1, diy_fp2);
        check_eq_2!(0, product.f(), c"0 == product.f()");
        check_eq!(64, product.e(), c"64 == product.e()");
        diy_fp1.multiply(diy_fp2);
        check_eq_2!(0, diy_fp1.f(), c"0 == diy_fp1.f()");
        check_eq!(64, diy_fp1.e(), c"64 == diy_fp1.e()");
        diy_fp1 = DiyFp::with_usize(0x8000_0000_0000_0000, 11);
        diy_fp2 = DiyFp::with_usize(2, 13);
        product = DiyFp::times(diy_fp1, diy_fp2);
        check_eq_2!(1, product.f(), c"1 == product.f()");
        check_eq!(11 + 13 + 64, product.e(), c"11 + 13 + 64 == product.e()");
        // Test rounding.
        diy_fp1 = DiyFp::with_usize(0x8000_0000_0000_0001, 11);
        diy_fp2 = DiyFp::with_usize(1, 13);
        product = DiyFp::times(diy_fp1, diy_fp2);
        check_eq_2!(1, product.f(), c"1 == product.f()");
        check_eq!(11 + 13 + 64, product.e(), c"11 + 13 + 64 == product.e()");
        diy_fp1 = DiyFp::with_usize(0x7FFF_FFFF_FFFF_FFFF, 11);
        diy_fp2 = DiyFp::with_usize(1, 13);
        product = DiyFp::times(diy_fp1, diy_fp2);
        check_eq_2!(0, product.f(), c"0 == product.f()");
        check_eq!(11 + 13 + 64, product.e(), c"11 + 13 + 64 == product.e()");
        // Halfway cases are allowed to round either way. So don't check for it.

        // Big numbers.
        diy_fp1 = DiyFp::with_usize(0xFFFF_FFFF_FFFF_FFFF, 11);
        diy_fp2 = DiyFp::with_usize(0xFFFF_FFFF_FFFF_FFFF, 13);
        // 128bit result: 0xFFFFFFFFFFFFFFFE0000000000000001
        product = DiyFp::times(diy_fp1, diy_fp2);
        check_eq!(0xFFFF_FFFF_FFFF_FFFE, product.f(), c"0xFFFF'FFFF'FFFF'FFFE == product.f()");
        check_eq!(11 + 13 + 64, product.e(), c"11 + 13 + 64 == product.e()");
    }
}

pub static DIY_FP_TEST_MULTIPLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_diy_fp_test_multiply_test_test_info() {
    *DIY_FP_TEST_MULTIPLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DiyFpTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Multiply".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/numbers/diy-fp-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    54,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/diy-fp-unittest.cc".p(),
                54,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/diy-fp-unittest.cc".p(),
                54,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDiyFpTestMultiplyTest>(TestFactoryImpl::<
                    DiyFpTestMultiplyTest,
                >::new_diy_fp_test_multiply_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DiyFpTestMultiplyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DIY_FP_TEST_MULTIPLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiyFpTestMultiplyTestVtable {
    pub destroy: unsafe fn(*mut DiyFpTestMultiplyTest),
    pub delete: unsafe fn(*mut DiyFpTestMultiplyTest),
    pub set_up: unsafe fn(*mut DiyFpTestMultiplyTest),
    pub tear_down: unsafe fn(*mut DiyFpTestMultiplyTest),
    pub test_body: unsafe fn(*mut DiyFpTestMultiplyTest),
    pub setup: unsafe fn(*mut DiyFpTestMultiplyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIY_FP_TEST_MULTIPLY_TEST_VTABLE: rt::Const<(rt::VTable<DiyFpTestMultiplyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DiyFpTestMultiplyTestVtable {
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

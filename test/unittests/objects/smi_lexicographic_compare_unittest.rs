// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/smi-lexicographic-compare-unittest.cc

use std::ptr;
use crate::lib::algorithm::lexicographical_compare;
use crate::lib::memory::{UniquePtrSmiLexicographicCompareTestTestSmiLexicographicCompareTest, allocator, make_unique};
use crate::lib::set::SetSmi;
use crate::lib::string::string;
use crate::lib::tree::ne_tree_const_iterator;
use crate::src::base::logging::check;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn add_signed(smis: Ptr<SetSmi>, x: isize) {
    if !Smi::is_valid(x) {
        return;
    }
    smis.insert_move(Ptr::to(&mut Smi::from_int(x as i32)));
    smis.insert_move(Ptr::to(&mut Smi::from_int(x.wrapping_neg() as i32)));
}

/// Uses std::lexicographical_compare twice to convert the result to -1, 0 or 1.
pub unsafe fn expected_compare_result(a: TaggedSmi, b: TaggedSmi) -> i32 {
    rt::local!(str_a, string);
    to_string(str_a.raw(), a.value());
    let _str_a = rt::guard(str_a);
    rt::local!(str_b, string);
    to_string(str_b.raw(), b.value());
    let _str_b = rt::guard(str_b);
    let expected_a_lt_b =
        lexicographical_compare(str_a.begin_mut(), str_a.end_mut(), str_b.begin_mut(), str_b.end_mut());
    let expected_b_lt_a =
        lexicographical_compare(str_b.begin_mut(), str_b.end_mut(), str_a.begin_mut(), str_a.end_mut());
    if !expected_a_lt_b && !expected_b_lt_a {
        0
    } else if expected_a_lt_b {
        -1
    } else {
        check!(expected_b_lt_a, c"expected_b_lt_a");
        1
    }
}

pub unsafe fn test_lexicographic_compare(isolate: Ptr<Isolate>, a: TaggedSmi, b: TaggedSmi) -> bool {
    let actual = TaggedSmi::with_ptr(Smi::lexicographic_compare(isolate, a, b)).value();
    let expected = expected_compare_result(a, b);
    actual == expected
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiLexicographicCompareTestTestSmiLexicographicCompareTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SmiLexicographicCompareTestTestSmiLexicographicCompareTest, base: InternalTestWithIsolate);

impl SmiLexicographicCompareTestTestSmiLexicographicCompareTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(smis = SetSmi::construct());
        let mut xb: isize = 1;
        while xb <= Smi::MAX_VALUE as isize {
            let mut xf: isize = 0;
            while xf <= 9 {
                let mut xo: isize = -1;
                while xo <= 1 {
                    add_signed(smis, xb.wrapping_mul(xf).wrapping_add(xo));
                    xo += 1;
                }
                xf += 1;
            }
            xb = xb.wrapping_mul(10);
        }
        let mut yb: isize = 1;
        while yb <= Smi::MAX_VALUE as isize {
            let mut yo: isize = -2;
            while yo <= 2 {
                add_signed(smis, yb.wrapping_add(yo));
                yo += 1;
            }
            yb = yb.wrapping_mul(2);
        }
        let begin = smis.begin_mut();
        let end = smis.end_mut();
        while ne_tree_const_iterator(begin, end) {
            let a = *begin.deref();
            let begin_2 = smis.begin_mut();
            let end_2 = smis.end_mut();
            while ne_tree_const_iterator(begin_2, end_2) {
                let b = *begin_2.deref();
                check!(test_lexicographic_compare(isolate, a, b), c"TestLexicographicCompare(isolate, a, b)");
                begin_2.inc();
            }
            begin.inc();
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmiLexicographicCompareTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestSmiLexicographicCompare".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/smi-lexicographic-compare-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/smi-lexicographic-compare-unittest.cc".p(), 55), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/smi-lexicographic-compare-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmiLexicographicCompareTestTestSmiLexicographicCompareTest>(TestFactoryImpl::<SmiLexicographicCompareTestTestSmiLexicographicCompareTest>::new_smi_lexicographic_compare_test_test_smi_lexicographic_compare_test())).0).release().cast())
    };
}

impl SmiLexicographicCompareTestTestSmiLexicographicCompareTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SMI_LEXICOGRAPHIC_COMPARE_TEST_TEST_SMI_LEXICOGRAPHIC_COMPARE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiLexicographicCompareTestTestSmiLexicographicCompareTestVtable {
    pub destroy: unsafe fn(*mut SmiLexicographicCompareTestTestSmiLexicographicCompareTest),
    pub delete: unsafe fn(*mut SmiLexicographicCompareTestTestSmiLexicographicCompareTest),
    pub set_up: unsafe fn(*mut SmiLexicographicCompareTestTestSmiLexicographicCompareTest),
    pub tear_down: unsafe fn(*mut SmiLexicographicCompareTestTestSmiLexicographicCompareTest),
    pub test_body: unsafe fn(*mut SmiLexicographicCompareTestTestSmiLexicographicCompareTest),
    pub setup: unsafe fn(
        *mut SmiLexicographicCompareTestTestSmiLexicographicCompareTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMI_LEXICOGRAPHIC_COMPARE_TEST_TEST_SMI_LEXICOGRAPHIC_COMPARE_TEST_VTABLE: rt::Const<(
    rt::VTable<SmiLexicographicCompareTestTestSmiLexicographicCompareTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmiLexicographicCompareTestTestSmiLexicographicCompareTestVtable {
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

// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/smi-lexicographic-compare-unittest.cc

use crate::lib::algorithm::lexicographical_compare;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrSmiLexicographicCompareTestTestSmiLexicographicCompareTest, allocator, make_unique};
use crate::lib::set::SetSmi;
use crate::lib::string::string;
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::to_string;

pub unsafe fn add_signed(smis: *mut SetSmi, x: isize) {
    if !Smi::is_valid::<isize>(x) {
        return;
    }
    SetSmi::insert_smi(smis, &mut Smi::from_int(x as i32));
    SetSmi::insert_smi(smis, &mut Smi::from_int(x.wrapping_neg() as i32));
}

/// Uses std::lexicographical_compare twice to convert the result to -1, 0 or 1.
pub unsafe fn expected_compare_result(a: TaggedSmi, b: TaggedSmi) -> i32 {
    rt::object!(string, str_a = to_string(a.value()));
    rt::object!(string, str_b = to_string(b.value()));
    let expected_a_lt_b = lexicographical_compare::<__wrap_iter<*mut i8>>(
        string::begin_mut(str_a),
        string::end_mut(str_a),
        string::begin_mut(str_b),
        string::end_mut(str_b),
    );
    let expected_b_lt_a = lexicographical_compare::<__wrap_iter<*mut i8>>(
        string::begin_mut(str_b),
        string::end_mut(str_b),
        string::begin_mut(str_a),
        string::end_mut(str_a),
    );
    if !expected_a_lt_b && !expected_b_lt_a {
        0
    } else if expected_a_lt_b {
        -1
    } else {
        check!(expected_b_lt_a, c"expected_b_lt_a");
        1
    }
}

pub unsafe fn test_lexicographic_compare(isolate: *mut Isolate, a: TaggedSmi, b: TaggedSmi) -> bool {
    let actual = TaggedSmi::with_ptr(Smi::lexicographic_compare(isolate, a, b)).value();
    let expected = expected_compare_result(a, b);
    actual == expected
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiLexicographicCompareTestTestSmiLexicographicCompareTest {
    pub base: InternalTestWithIsolate,
}

impl SmiLexicographicCompareTestTestSmiLexicographicCompareTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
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
        let mut begin = SetSmi::begin_mut(smis);
        let end = SetSmi::end_mut(smis);
        while ne_tree_const_iterator::<TaggedSmi, __tree_node<TaggedSmi, TaggedSmi>>(begin, end) {
            let a = *__tree_const_iterator::<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>::deref::<TaggedSmi>(
                &raw const begin,
            );
            let mut begin_2 = SetSmi::begin_mut(smis);
            let end_2 = SetSmi::end_mut(smis);
            while ne_tree_const_iterator::<TaggedSmi, __tree_node<TaggedSmi, TaggedSmi>>(begin_2, end_2) {
                let b = *__tree_const_iterator::<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>::deref::<TaggedSmi>(
                    &raw const begin_2,
                );
                check!(test_lexicographic_compare(isolate, a, b), c"TestLexicographicCompare(isolate, a, b)");
                __tree_const_iterator::<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>::inc(&raw mut begin_2);
            }
            __tree_const_iterator::<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>::inc(&raw mut begin);
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SmiLexicographicCompareTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestSmiLexicographicCompare".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/smi-lexicographic-compare-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 55)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/smi-lexicographic-compare-unittest.cc".as_ptr(), 55), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/smi-lexicographic-compare-unittest.cc".as_ptr(), 55), UniquePtrSmiLexicographicCompareTestTestSmiLexicographicCompareTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SmiLexicographicCompareTestTestSmiLexicographicCompareTest>, UniquePtrSmiLexicographicCompareTestTestSmiLexicographicCompareTest>(TestFactoryImpl::<SmiLexicographicCompareTestTestSmiLexicographicCompareTest>::new_smi_lexicographic_compare_test_test_smi_lexicographic_compare_test())).0) as *mut TestFactoryBase)
    };
}

impl SmiLexicographicCompareTestTestSmiLexicographicCompareTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(SMI_LEXICOGRAPHIC_COMPARE_TEST_TEST_SMI_LEXICOGRAPHIC_COMPARE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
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
    type_info: std::ptr::null(),
    slots: SmiLexicographicCompareTestTestSmiLexicographicCompareTestVtable {
        destroy: SmiLexicographicCompareTestTestSmiLexicographicCompareTest::destroy,
        delete: |p0| unsafe {
            SmiLexicographicCompareTestTestSmiLexicographicCompareTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmiLexicographicCompareTestTestSmiLexicographicCompareTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

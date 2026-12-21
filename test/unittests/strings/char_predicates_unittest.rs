// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/strings/char-predicates-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrCharPredicatesTestIdentifierPartTest, UniquePtrCharPredicatesTestIdentifierStartTest,
    UniquePtrCharPredicatesTestSupplementaryPlaneIdentifiersTest,
    UniquePtrCharPredicatesTestWhiteSpaceOrLineTerminatorTest, UniquePtrCharPredicatesTestWhiteSpaceTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::strings::char_predicates::{
    is_identifier_part, is_identifier_start, is_white_space, is_white_space_or_line_terminator,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharPredicatesTestWhiteSpaceTest {
    pub base: Test,
}

rt::derives!(CharPredicatesTestWhiteSpaceTest, base: Test);

impl CharPredicatesTestWhiteSpaceTest {
    pub unsafe fn test_body(&self) {
        expect_true!(
            is_white_space(9),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x0009)",
            14
        );
        expect_true!(
            is_white_space(0x000B),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x000B)",
            15
        );
        expect_true!(
            is_white_space(0x000C),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x000C)",
            16
        );
        expect_true!(
            is_white_space(b' ' as u32),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(' ')",
            17
        );
        expect_true!(
            is_white_space(0x00A0),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x00A0)",
            18
        );
        expect_true!(
            is_white_space(0x1680),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x1680)",
            19
        );
        expect_true!(
            is_white_space(0x2000),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x2000)",
            20
        );
        expect_true!(
            is_white_space(0x2007),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x2007)",
            21
        );
        expect_true!(
            is_white_space(0x202F),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x202F)",
            22
        );
        expect_true!(
            is_white_space(0x205F),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x205F)",
            23
        );
        expect_true!(
            is_white_space(0x3000),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x3000)",
            24
        );
        expect_true!(
            is_white_space(0xFEFF),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0xFEFF)",
            25
        );
        expect_false_2!(
            is_white_space(0x180E),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpace(0x180E)",
            26
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CharPredicatesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"WhiteSpace".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/char-predicates-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    13,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/char-predicates-unittest.cc".p(),
                13,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/char-predicates-unittest.cc".p(),
                13,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCharPredicatesTestWhiteSpaceTest>(
                    TestFactoryImpl::<CharPredicatesTestWhiteSpaceTest>::new_char_predicates_test_white_space_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CharPredicatesTestWhiteSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHAR_PREDICATES_TEST_WHITE_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharPredicatesTestWhiteSpaceTestVtable {
    pub destroy: unsafe fn(*mut CharPredicatesTestWhiteSpaceTest),
    pub delete: unsafe fn(*mut CharPredicatesTestWhiteSpaceTest),
    pub set_up: unsafe fn(*mut CharPredicatesTestWhiteSpaceTest),
    pub tear_down: unsafe fn(*mut CharPredicatesTestWhiteSpaceTest),
    pub test_body: unsafe fn(*mut CharPredicatesTestWhiteSpaceTest),
    pub setup: unsafe fn(*mut CharPredicatesTestWhiteSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHAR_PREDICATES_TEST_WHITE_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<CharPredicatesTestWhiteSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CharPredicatesTestWhiteSpaceTestVtable {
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
pub struct CharPredicatesTestWhiteSpaceOrLineTerminatorTest {
    pub base: Test,
}

rt::derives!(CharPredicatesTestWhiteSpaceOrLineTerminatorTest, base: Test);

impl CharPredicatesTestWhiteSpaceOrLineTerminatorTest {
    pub unsafe fn test_body(&self) {
        expect_true!(
            is_white_space_or_line_terminator(9),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x0009)",
            30
        );
        expect_true!(
            is_white_space_or_line_terminator(0x000B),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x000B)",
            31
        );
        expect_true!(
            is_white_space_or_line_terminator(0x000C),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x000C)",
            32
        );
        expect_true!(
            is_white_space_or_line_terminator(b' ' as u32),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(' ')",
            33
        );
        expect_true!(
            is_white_space_or_line_terminator(0x00A0),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x00A0)",
            34
        );
        expect_true!(
            is_white_space_or_line_terminator(0x1680),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x1680)",
            35
        );
        expect_true!(
            is_white_space_or_line_terminator(0x2000),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x2000)",
            36
        );
        expect_true!(
            is_white_space_or_line_terminator(0x2007),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x2007)",
            37
        );
        expect_true!(
            is_white_space_or_line_terminator(0x202F),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x202F)",
            38
        );
        expect_true!(
            is_white_space_or_line_terminator(0x205F),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x205F)",
            39
        );
        expect_true!(
            is_white_space_or_line_terminator(0xFEFF),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0xFEFF)",
            40
        );
        // Line terminators
        expect_true!(
            is_white_space_or_line_terminator(0x000A),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x000A)",
            42
        );
        expect_true!(
            is_white_space_or_line_terminator(0x000D),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x000D)",
            43
        );
        expect_true!(
            is_white_space_or_line_terminator(0x2028),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x2028)",
            44
        );
        expect_true!(
            is_white_space_or_line_terminator(0x2029),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x2029)",
            45
        );
        expect_false_2!(
            is_white_space_or_line_terminator(0x180E),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsWhiteSpaceOrLineTerminator(0x180E)",
            46
        );
    }
}

pub static CHAR_PREDICATES_TEST_WHITE_SPACE_OR_LINE_TERMINATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_char_predicates_test_white_space_or_line_terminator_test_test_info() {
    *CHAR_PREDICATES_TEST_WHITE_SPACE_OR_LINE_TERMINATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CharPredicatesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WhiteSpaceOrLineTerminator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 29)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), 29), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), 29), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCharPredicatesTestWhiteSpaceOrLineTerminatorTest>(TestFactoryImpl::<CharPredicatesTestWhiteSpaceOrLineTerminatorTest>::new_char_predicates_test_white_space_or_line_terminator_test())).0).release().cast())
    };
}

impl CharPredicatesTestWhiteSpaceOrLineTerminatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHAR_PREDICATES_TEST_WHITE_SPACE_OR_LINE_TERMINATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharPredicatesTestWhiteSpaceOrLineTerminatorTestVtable {
    pub destroy: unsafe fn(*mut CharPredicatesTestWhiteSpaceOrLineTerminatorTest),
    pub delete: unsafe fn(*mut CharPredicatesTestWhiteSpaceOrLineTerminatorTest),
    pub set_up: unsafe fn(*mut CharPredicatesTestWhiteSpaceOrLineTerminatorTest),
    pub tear_down: unsafe fn(*mut CharPredicatesTestWhiteSpaceOrLineTerminatorTest),
    pub test_body: unsafe fn(*mut CharPredicatesTestWhiteSpaceOrLineTerminatorTest),
    pub setup: unsafe fn(*mut CharPredicatesTestWhiteSpaceOrLineTerminatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHAR_PREDICATES_TEST_WHITE_SPACE_OR_LINE_TERMINATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<CharPredicatesTestWhiteSpaceOrLineTerminatorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CharPredicatesTestWhiteSpaceOrLineTerminatorTestVtable {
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
pub struct CharPredicatesTestIdentifierStartTest {
    pub base: Test,
}

rt::derives!(CharPredicatesTestIdentifierStartTest, base: Test);

impl CharPredicatesTestIdentifierStartTest {
    pub unsafe fn test_body(&self) {
        expect_true!(
            is_identifier_start(b'$' as u32),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart('$')",
            50
        );
        expect_true!(
            is_identifier_start(b'_' as u32),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart('_')",
            51
        );
        expect_true!(
            is_identifier_start(92),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart('\\\\')",
            52
        );
        // http://www.unicode.org/reports/tr31/
        // curl http://www.unicode.org/Public/UCD/latest/ucd/PropList.txt |
        // grep 'Other_ID_Start'
        // Other_ID_Start
        expect_true!(
            is_identifier_start(0x1885),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x1885)",
            58
        );
        expect_true!(
            is_identifier_start(0x1886),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x1886)",
            59
        );
        expect_true!(
            is_identifier_start(0x2118),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x2118)",
            60
        );
        expect_true!(
            is_identifier_start(0x212E),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x212E)",
            61
        );
        expect_true!(
            is_identifier_start(0x309B),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x309B)",
            62
        );
        expect_true!(
            is_identifier_start(0x309C),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x309C)",
            63
        );
        // Issue 2892:
        // \u2E2F has the Pattern_Syntax property, excluding it from ID_Start.
        expect_false!(
            is_identifier_start(0x2E2F),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x2E2F)",
            67
        );
        // New in Unicode 8.0 (6,847 code points)
        // [:ID_Start:] & [[:Age=8.0:] - [:Age=7.0:]]
        expect_true!(
            is_identifier_start(0x08B3),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x08B3)",
            72
        );
        expect_true!(
            is_identifier_start(0x0AF9),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x0AF9)",
            73
        );
        expect_true!(
            is_identifier_start(0x13F8),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x13F8)",
            74
        );
        expect_true!(
            is_identifier_start(0x9FCD),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x9FCD)",
            75
        );
        expect_true!(
            is_identifier_start(0xAB60),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0xAB60)",
            76
        );
        expect_true!(
            is_identifier_start(0x10CC0),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x10CC0)",
            77
        );
        expect_true!(
            is_identifier_start(0x108E0),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x108E0)",
            78
        );
        expect_true!(
            is_identifier_start(0x2B820),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x2B820)",
            79
        );
        // New in Unicode 9.0 (7,177 code points)
        // [:ID_Start:] & [[:Age=9.0:] - [:Age=8.0:]]

        expect_true!(
            is_identifier_start(0x1C80),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x1C80)",
            84
        );
        expect_true!(
            is_identifier_start(0x104DB),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x104DB)",
            85
        );
        expect_true_2!(
            is_identifier_start(0x1E922),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x1E922)",
            86
        );
    }
}

pub static CHAR_PREDICATES_TEST_IDENTIFIER_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_char_predicates_test_identifier_start_test_test_info() {
    *CHAR_PREDICATES_TEST_IDENTIFIER_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CharPredicatesTest".p(), rt::zeroed!(allocator<i8>))).0), c"IdentifierStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 49)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), 49), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), 49), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCharPredicatesTestIdentifierStartTest>(TestFactoryImpl::<CharPredicatesTestIdentifierStartTest>::new_char_predicates_test_identifier_start_test())).0).release().cast())
    };
}

impl CharPredicatesTestIdentifierStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHAR_PREDICATES_TEST_IDENTIFIER_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharPredicatesTestIdentifierStartTestVtable {
    pub destroy: unsafe fn(*mut CharPredicatesTestIdentifierStartTest),
    pub delete: unsafe fn(*mut CharPredicatesTestIdentifierStartTest),
    pub set_up: unsafe fn(*mut CharPredicatesTestIdentifierStartTest),
    pub tear_down: unsafe fn(*mut CharPredicatesTestIdentifierStartTest),
    pub test_body: unsafe fn(*mut CharPredicatesTestIdentifierStartTest),
    pub setup: unsafe fn(*mut CharPredicatesTestIdentifierStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHAR_PREDICATES_TEST_IDENTIFIER_START_TEST_VTABLE: rt::Const<(
    rt::VTable<CharPredicatesTestIdentifierStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CharPredicatesTestIdentifierStartTestVtable {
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
pub struct CharPredicatesTestIdentifierPartTest {
    pub base: Test,
}

rt::derives!(CharPredicatesTestIdentifierPartTest, base: Test);

impl CharPredicatesTestIdentifierPartTest {
    pub unsafe fn test_body(&self) {
        expect_true!(
            is_identifier_part(b'$' as u32),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart('$')",
            91
        );
        expect_true!(
            is_identifier_part(b'_' as u32),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart('_')",
            92
        );
        expect_true!(
            is_identifier_part(92),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart('\\\\')",
            93
        );
        expect_true!(
            is_identifier_part(0x200C),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x200C)",
            94
        );
        expect_true!(
            is_identifier_part(0x200D),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x200D)",
            95
        );
        // New in Unicode 8.0 (6,847 code points)
        // [:ID_Start:] & [[:Age=8.0:] - [:Age=7.0:]]
        expect_true!(
            is_identifier_part(0x08B3),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x08B3)",
            100
        );
        expect_true!(
            is_identifier_part(0x0AF9),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x0AF9)",
            101
        );
        expect_true!(
            is_identifier_part(0x13F8),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x13F8)",
            102
        );
        expect_true!(
            is_identifier_part(0x9FCD),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x9FCD)",
            103
        );
        expect_true!(
            is_identifier_part(0xAB60),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0xAB60)",
            104
        );
        expect_true!(
            is_identifier_part(0x10CC0),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x10CC0)",
            105
        );
        expect_true!(
            is_identifier_part(0x108E0),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x108E0)",
            106
        );
        expect_true!(
            is_identifier_part(0x2B820),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x2B820)",
            107
        );
        // [[:ID_Continue:]-[:ID_Start:]] &  [[:Age=8.0:]-[:Age=7.0:]]
        // 162 code points
        expect_true!(
            is_identifier_part(0x08E3),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x08E3)",
            111
        );
        expect_true!(
            is_identifier_part(0xA69E),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0xA69E)",
            112
        );
        expect_true!(
            is_identifier_part(0x11730),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x11730)",
            113
        );
        // New in Unicode 9.0 (7,177 code points)
        // [:ID_Start:] & [[:Age=9.0:] - [:Age=8.0:]]
        expect_true!(
            is_identifier_part(0x1C80),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1C80)",
            117
        );
        expect_true!(
            is_identifier_part(0x104DB),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x104DB)",
            118
        );
        expect_true!(
            is_identifier_part(0x1E922),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1E922)",
            119
        );
        // [[:ID_Continue:]-[:ID_Start:]] &  [[:Age=9.0:]-[:Age=8.0:]]
        // 162 code points
        expect_true!(
            is_identifier_part(0x08D4),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x08D4)",
            123
        );
        expect_true!(
            is_identifier_part(0x1DFB),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1DFB)",
            124
        );
        expect_true!(
            is_identifier_part(0xA8C5),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0xA8C5)",
            125
        );
        expect_true!(
            is_identifier_part(0x11450),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x11450)",
            126
        );
        // http://www.unicode.org/reports/tr31/
        // curl http://www.unicode.org/Public/UCD/latest/ucd/PropList.txt |
        // grep 'Other_ID_(Continue|Start)'

        // Other_ID_Start
        expect_true!(
            is_identifier_part(0x1885),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1885)",
            134
        );
        expect_true!(
            is_identifier_part(0x1886),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1886)",
            135
        );
        expect_true!(
            is_identifier_part(0x2118),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x2118)",
            136
        );
        expect_true!(
            is_identifier_part(0x212E),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x212E)",
            137
        );
        expect_true!(
            is_identifier_part(0x309B),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x309B)",
            138
        );
        expect_true!(
            is_identifier_part(0x309C),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x309C)",
            139
        );
        // Other_ID_Continue
        expect_true!(
            is_identifier_part(0x00B7),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x00B7)",
            142
        );
        expect_true!(
            is_identifier_part(0x0387),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x0387)",
            143
        );
        expect_true!(
            is_identifier_part(0x1369),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1369)",
            144
        );
        expect_true!(
            is_identifier_part(0x1370),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1370)",
            145
        );
        expect_true!(
            is_identifier_part(0x1371),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1371)",
            146
        );
        expect_true!(
            is_identifier_part(0x19DA),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x19DA)",
            147
        );
        // Issue 2892:
        // \u2E2F has the Pattern_Syntax property, excluding it from ID_Start.
        expect_false_2!(
            is_identifier_part(0x2E2F),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x2E2F)",
            151
        );
    }
}

pub static CHAR_PREDICATES_TEST_IDENTIFIER_PART_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_char_predicates_test_identifier_part_test_test_info() {
    *CHAR_PREDICATES_TEST_IDENTIFIER_PART_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CharPredicatesTest".p(), rt::zeroed!(allocator<i8>))).0), c"IdentifierPart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 90)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), 90), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), 90), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCharPredicatesTestIdentifierPartTest>(TestFactoryImpl::<CharPredicatesTestIdentifierPartTest>::new_char_predicates_test_identifier_part_test())).0).release().cast())
    };
}

impl CharPredicatesTestIdentifierPartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHAR_PREDICATES_TEST_IDENTIFIER_PART_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharPredicatesTestIdentifierPartTestVtable {
    pub destroy: unsafe fn(*mut CharPredicatesTestIdentifierPartTest),
    pub delete: unsafe fn(*mut CharPredicatesTestIdentifierPartTest),
    pub set_up: unsafe fn(*mut CharPredicatesTestIdentifierPartTest),
    pub tear_down: unsafe fn(*mut CharPredicatesTestIdentifierPartTest),
    pub test_body: unsafe fn(*mut CharPredicatesTestIdentifierPartTest),
    pub setup: unsafe fn(*mut CharPredicatesTestIdentifierPartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHAR_PREDICATES_TEST_IDENTIFIER_PART_TEST_VTABLE: rt::Const<(
    rt::VTable<CharPredicatesTestIdentifierPartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CharPredicatesTestIdentifierPartTestVtable {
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
pub struct CharPredicatesTestSupplementaryPlaneIdentifiersTest {
    pub base: Test,
}

rt::derives!(CharPredicatesTestSupplementaryPlaneIdentifiersTest, base: Test);

impl CharPredicatesTestSupplementaryPlaneIdentifiersTest {
    pub unsafe fn test_body(&self) {
        // Both ID_Start and ID_Continue.
        expect_true!(
            is_identifier_start(0x10403),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x10403)",
            157
        );
        expect_true!(
            is_identifier_part(0x10403),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x10403)",
            158
        );
        expect_true!(
            is_identifier_start(0x1043C),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x1043C)",
            159
        );
        expect_true!(
            is_identifier_part(0x1043C),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1043C)",
            160
        );
        expect_true!(
            is_identifier_start(0x16F9C),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x16F9C)",
            161
        );
        expect_true!(
            is_identifier_part(0x16F9C),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x16F9C)",
            162
        );
        expect_true!(
            is_identifier_start(0x10048),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x10048)",
            163
        );
        expect_true!(
            is_identifier_part(0x10048),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x10048)",
            164
        );
        expect_true!(
            is_identifier_start(0x1014D),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x1014D)",
            165
        );
        expect_true!(
            is_identifier_part(0x1014D),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1014D)",
            166
        );
        // New in Unicode 8.0
        // [ [:ID_Start=Yes:] & [:Age=8.0:]] - [:Age=7.0:]
        expect_true!(
            is_identifier_start(0x108E0),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x108E0)",
            170
        );
        expect_true!(
            is_identifier_start(0x10C80),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x10C80)",
            171
        );
        // Only ID_Continue.
        expect_false!(
            is_identifier_start(0x101FD),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x101FD)",
            174
        );
        expect_true!(
            is_identifier_part(0x101FD),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x101FD)",
            175
        );
        expect_false!(
            is_identifier_start(0x11002),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x11002)",
            176
        );
        expect_true!(
            is_identifier_part(0x11002),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x11002)",
            177
        );
        expect_false!(
            is_identifier_start(0x104A9),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x104A9)",
            178
        );
        expect_true!(
            is_identifier_part(0x104A9),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x104A9)",
            179
        );
        // Neither.
        expect_false!(
            is_identifier_start(0x10111),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x10111)",
            182
        );
        expect_false!(
            is_identifier_part(0x10111),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x10111)",
            183
        );
        expect_false!(
            is_identifier_start(0x1F4A9),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierStart(0x1F4A9)",
            184
        );
        expect_false_2!(
            is_identifier_part(0x1F4A9),
            c"../../test/unittests/strings/char-predicates-unittest.cc",
            c"IsIdentifierPart(0x1F4A9)",
            185
        );
    }
}

pub static CHAR_PREDICATES_TEST_SUPPLEMENTARY_PLANE_IDENTIFIERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_char_predicates_test_supplementary_plane_identifiers_test_test_info() {
    *CHAR_PREDICATES_TEST_SUPPLEMENTARY_PLANE_IDENTIFIERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CharPredicatesTest".p(), rt::zeroed!(allocator<i8>))).0), c"SupplementaryPlaneIdentifiers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 155)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), 155), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/strings/char-predicates-unittest.cc".p(), 155), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCharPredicatesTestSupplementaryPlaneIdentifiersTest>(TestFactoryImpl::<CharPredicatesTestSupplementaryPlaneIdentifiersTest>::new_char_predicates_test_supplementary_plane_identifiers_test())).0).release().cast())
    };
}

impl CharPredicatesTestSupplementaryPlaneIdentifiersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHAR_PREDICATES_TEST_SUPPLEMENTARY_PLANE_IDENTIFIERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharPredicatesTestSupplementaryPlaneIdentifiersTestVtable {
    pub destroy: unsafe fn(*mut CharPredicatesTestSupplementaryPlaneIdentifiersTest),
    pub delete: unsafe fn(*mut CharPredicatesTestSupplementaryPlaneIdentifiersTest),
    pub set_up: unsafe fn(*mut CharPredicatesTestSupplementaryPlaneIdentifiersTest),
    pub tear_down: unsafe fn(*mut CharPredicatesTestSupplementaryPlaneIdentifiersTest),
    pub test_body: unsafe fn(*mut CharPredicatesTestSupplementaryPlaneIdentifiersTest),
    pub setup:
        unsafe fn(*mut CharPredicatesTestSupplementaryPlaneIdentifiersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHAR_PREDICATES_TEST_SUPPLEMENTARY_PLANE_IDENTIFIERS_TEST_VTABLE: rt::Const<(
    rt::VTable<CharPredicatesTestSupplementaryPlaneIdentifiersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CharPredicatesTestSupplementaryPlaneIdentifiersTestVtable {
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

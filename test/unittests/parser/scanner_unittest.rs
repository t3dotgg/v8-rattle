// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/scanner-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::lib::memory::{
    UniquePtrScanner, UniquePtrScannerTestAllThePushbacksTest, UniquePtrScannerTestBookmarksTest,
    UniquePtrScannerTestHasImmediateCommaOrRightBracketTest, UniquePtrScannerTestPeekAheadAheadAwaitExpressionTest,
    UniquePtrScannerTestPeekAheadAheadAwaitUsingDeclarationTest, UniquePtrUtf16CharacterStream, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorTokenValue;
use crate::src::base::logging::{check, check_eq_4};
use crate::src::execution::isolate;
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::scanner::{BookmarkScope, Scanner};
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::parsing::token::TokenValue;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_scanner_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

// Tests v8::internal::Scanner. Note that presently most unit tests for the
// Scanner are in parsing-unittest.cc, rather than here.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ScannerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const SCANNER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestHelper {
    pub stream: UniquePtrUtf16CharacterStream,
    pub scanner: UniquePtrScanner,
}

impl ScannerTestHelper {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { stream: UniquePtrUtf16CharacterStream::new(), scanner: UniquePtrScanner::new() }
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *mut Scanner { (*this).scanner.get() }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut Scanner { (*this).scanner.get() }
}

impl rt::Destroy for ScannerTestHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScannerTestHelper) { ScannerTestHelper::destroy(this) }
}

impl ScannerTestHelper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrScanner::destroy_2::<()>(&raw mut (*this).scanner);
        UniquePtrUtf16CharacterStream::destroy::<(), (), ()>(&raw mut (*this).stream);
    }
}

impl ScannerTest {
    #[inline]
    pub unsafe fn make_scanner(ret: *mut ScannerTestHelper, this: *mut Self, src: *const i8) {
        *ret = ScannerTestHelper::new();
        let _helper = rt::guard(ret);
        UniquePtrUtf16CharacterStream::assign_move::<(), ()>(
            &raw mut (*ret).stream,
            &mut rt::scoped(ScannerStream::for_testing(src)).0,
        );
        let p = rt::operator_new(size_of::<Scanner>()) as *mut Scanner;
        Scanner::construct(
            p,
            (*ret).stream.get(),
            UnoptimizedCompileFlags::for_test(Isolate::get_current() as *mut isolate::Isolate),
        );
        UniquePtrScanner::assign_move_unique_ptr_move(
            &raw mut (*ret).scanner,
            &mut rt::scoped(UniquePtrScanner::with_p(p)).0,
        );
        Scanner::initialize((*ret).scanner.arrow());
        core::mem::forget(_helper);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestVtable {
    pub destroy: unsafe fn(*mut ScannerTest),
    pub delete: unsafe fn(*mut ScannerTest),
    pub set_up: unsafe fn(*mut ScannerTest),
    pub tear_down: unsafe fn(*mut ScannerTest),
    pub test_body: unsafe fn(*mut ScannerTest),
    pub setup: unsafe fn(*mut ScannerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_TEST_VTABLE: rt::Const<(rt::VTable<ScannerTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerTestVtable {
        destroy: ScannerTest::destroy,
        delete: |p0| unsafe {
            ScannerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static SRC_SIMPLE: rt::Const<[i8; 40]> = rt::Const::new(rt::chars(b"function foo() { var x = 2 * a() + b; }"));

// CHECK_TOK checks token equality, but by checking for equality of the token
// names. That should have the same result, but has much nicer error messaages.
macro_rules! check_tok {
    ($a:expr, $b:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_5::<i8>(
            crate::src::parsing::token::Token::name($a),
            crate::src::parsing::token::Token::name($b),
        );
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_tok;

// CHECK_TOK checks token equality, but by checking for equality of the token
// names. That should have the same result, but has much nicer error messaages.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestHasImmediateCommaOrRightBracketTest {
    pub base: ScannerTest,
}

impl ScannerTestHasImmediateCommaOrRightBracketTest {
    pub unsafe fn test_body(this: *mut Self) {
        for test_case in rt::each_in(TEST_BODY_CASES.p()) {
            for lookahead in 0..3i32 {
                let mut scanner = rt::room!(ScannerTestHelper);
                ScannerTest::make_scanner(&raw mut scanner, this as *mut ScannerTest, (*test_case).source);
                let _scanner = rt::guard(&raw mut scanner);
                if lookahead > 0 {
                    Scanner::peek_ahead(ScannerTestHelper::arrow(&raw const scanner));
                }
                if lookahead > 1 {
                    Scanner::peek_ahead_ahead(ScannerTestHelper::arrow(&raw const scanner));
                }
                check_eq_4!(
                    (*test_case).is_immediate_delimiter && lookahead == 0,
                    Scanner::has_immediate_comma_or_right_bracket(ScannerTestHelper::arrow(&raw const scanner)),
                    c"test_case.is_immediate_delimiter && lookahead == 0 == scanner->HasImmediateCommaOrRightBracket()"
                );
                check_tok!(
                    (*test_case).literal,
                    Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
                    c"Token::Name(test_case.literal) == Token::Name(scanner->Next())"
                );
                check_tok!(
                    (*test_case).following,
                    Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
                    c"Token::Name(test_case.following) == Token::Name(scanner->Next())"
                );
                let mut error_scanner = rt::room!(ScannerTestHelper);
                ScannerTest::make_scanner(&raw mut error_scanner, this as *mut ScannerTest, (*test_case).source);
                let _error_scanner = rt::guard(&raw mut error_scanner);
                if lookahead > 0 {
                    Scanner::peek_ahead(ScannerTestHelper::arrow(&raw const error_scanner));
                }
                if lookahead > 1 {
                    Scanner::peek_ahead_ahead(ScannerTestHelper::arrow(&raw const error_scanner));
                }
                Scanner::set_parser_error(ScannerTestHelper::arrow(&raw const error_scanner));
                check!(
                    !Scanner::has_immediate_comma_or_right_bracket(ScannerTestHelper::arrow(&raw const error_scanner)),
                    c"!error_scanner->HasImmediateCommaOrRightBracket()"
                );
                check_tok!(
                    TokenValue::Illegal,
                    Scanner::next_2(ScannerTestHelper::arrow(&raw const error_scanner)),
                    c"Token::Name(Token::kIllegal) == Token::Name(error_scanner->Next())"
                );
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScannerTestHasImmediateCommaOrRightBracketTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScannerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HasImmediateCommaOrRightBracket".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            get_type_id_scanner_test(),
            SuiteApiResolver::<ScannerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<ScannerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                56,
            ),
            UniquePtrScannerTestHasImmediateCommaOrRightBracketTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScannerTestHasImmediateCommaOrRightBracketTest>>(TestFactoryImplVtable::<ScannerTestHasImmediateCommaOrRightBracketTest>::new_scanner_test_has_immediate_comma_or_right_bracket_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
    pub source: *const i8,
    pub literal: TokenValue,
    pub following: TokenValue,
    pub is_immediate_delimiter: bool,
}

pub static TEST_BODY_CASES: rt::Const<[ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct; 14]> =
    rt::Const::new([
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1,2".as_ptr(),
            literal: TokenValue::Smi,
            following: TokenValue::Comma,
            is_immediate_delimiter: true,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1]".as_ptr(),
            literal: TokenValue::Smi,
            following: TokenValue::RightBracket,
            is_immediate_delimiter: true,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1 ,2".as_ptr(),
            literal: TokenValue::Smi,
            following: TokenValue::Comma,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1\n]".as_ptr(),
            literal: TokenValue::Smi,
            following: TokenValue::RightBracket,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1/*comment*/,2".as_ptr(),
            literal: TokenValue::Smi,
            following: TokenValue::Comma,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1//comment\n]".as_ptr(),
            literal: TokenValue::Smi,
            following: TokenValue::RightBracket,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1n]".as_ptr(),
            literal: TokenValue::BigInt,
            following: TokenValue::RightBracket,
            is_immediate_delimiter: true,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"'s',2".as_ptr(),
            literal: TokenValue::String,
            following: TokenValue::Comma,
            is_immediate_delimiter: true,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"null]".as_ptr(),
            literal: TokenValue::NullLiteral,
            following: TokenValue::RightBracket,
            is_immediate_delimiter: true,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1".as_ptr(),
            literal: TokenValue::Smi,
            following: TokenValue::Eos,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1/*".as_ptr(),
            literal: TokenValue::Smi,
            following: TokenValue::Illegal,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1+2]".as_ptr(),
            literal: TokenValue::Smi,
            following: TokenValue::Add,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"1/*]*/+2".as_ptr(),
            literal: TokenValue::Smi,
            following: TokenValue::Add,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: c"'s'.length]".as_ptr(),
            literal: TokenValue::String,
            following: TokenValue::Period,
            is_immediate_delimiter: false,
        },
    ]);

impl ScannerTestHasImmediateCommaOrRightBracketTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScannerTest::construct(this as *mut ScannerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCANNER_TEST_HAS_IMMEDIATE_COMMA_OR_RIGHT_BRACKET_TEST_VTABLE.0.0.slots as *const rt::Table;
        // CHECK_TOK checks token equality, but by checking for equality of the token
        // names. That should have the same result, but has much nicer error messaages.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScannerTest::destroy(this as *mut ScannerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestHasImmediateCommaOrRightBracketTestVtable {
    pub destroy: unsafe fn(*mut ScannerTestHasImmediateCommaOrRightBracketTest),
    pub delete: unsafe fn(*mut ScannerTestHasImmediateCommaOrRightBracketTest),
    pub set_up: unsafe fn(*mut ScannerTestHasImmediateCommaOrRightBracketTest),
    pub tear_down: unsafe fn(*mut ScannerTestHasImmediateCommaOrRightBracketTest),
    pub test_body: unsafe fn(*mut ScannerTestHasImmediateCommaOrRightBracketTest),
    pub setup: unsafe fn(*mut ScannerTestHasImmediateCommaOrRightBracketTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_TEST_HAS_IMMEDIATE_COMMA_OR_RIGHT_BRACKET_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerTestHasImmediateCommaOrRightBracketTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerTestHasImmediateCommaOrRightBracketTestVtable {
        destroy: ScannerTestHasImmediateCommaOrRightBracketTest::destroy,
        delete: |p0| unsafe {
            ScannerTestHasImmediateCommaOrRightBracketTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerTestHasImmediateCommaOrRightBracketTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestBookmarksTest {
    pub base: ScannerTest,
}

impl ScannerTestBookmarksTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Scan through the given source and record the tokens for use as reference
        // below.
        rt::scoped!(VectorTokenValue, tokens = VectorTokenValue::new());
        {
            let mut scanner = rt::room!(ScannerTestHelper);
            ScannerTest::make_scanner(&raw mut scanner, this as *mut ScannerTest, SRC_SIMPLE.p() as *const i8);
            let _scanner = rt::guard(&raw mut scanner);
            loop {
                VectorTokenValue::push_back_move_move_4(
                    &raw mut tokens,
                    Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
                );
                if matches!(Scanner::current_token(ScannerTestHelper::arrow(&raw const scanner)), TokenValue::Eos) {
                    break;
                }
            }
        }
        // For each position:
        // - Scan through file,
        // - set a bookmark once the position is reached,
        // - scan a bit more,
        // - reset to the bookmark, and
        // - scan until the end.
        // At each step, compare to the reference token sequence generated above.
        let mut bookmark_pos: usize = 0;
        while bookmark_pos < VectorTokenValue::size(&raw const tokens) {
            {
                let mut scanner = rt::room!(ScannerTestHelper);
                ScannerTest::make_scanner(&raw mut scanner, this as *mut ScannerTest, SRC_SIMPLE.p() as *const i8);
                let _scanner = rt::guard(&raw mut scanner);
                let mut bookmark = BookmarkScope::new(ScannerTestHelper::get(&raw const scanner));
                let mut i: usize = 0;
                while i < bookmark_pos.wrapping_add(10).min(VectorTokenValue::size(&raw const tokens)) {
                    if i == bookmark_pos {
                        BookmarkScope::set(
                            &raw mut bookmark,
                            (*Scanner::peek_location(ScannerTestHelper::arrow(&raw const scanner))).beg_pos as usize,
                        );
                    }
                    check_tok!(
                        *VectorTokenValue::index(&raw mut tokens, i),
                        Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
                        c"Token::Name(tokens[i]) == Token::Name(scanner->Next())"
                    );
                    i += 1;
                }
                BookmarkScope::apply(&raw mut bookmark);
                let mut i = bookmark_pos;
                while i < VectorTokenValue::size(&raw const tokens) {
                    check_tok!(
                        *VectorTokenValue::index(&raw mut tokens, i),
                        Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
                        c"Token::Name(tokens[i]) == Token::Name(scanner->Next())"
                    );
                    i += 1;
                }
            }
            bookmark_pos += 1;
        }
    }
}

pub static SCANNER_TEST_BOOKMARKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_test_bookmarks_test_test_info() {
    *SCANNER_TEST_BOOKMARKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScannerTestBookmarksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScannerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Bookmarks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_type_id_scanner_test(),
            SuiteApiResolver::<ScannerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<ScannerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrScannerTestBookmarksTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<ScannerTestBookmarksTest>>(TestFactoryImplVtable::<
                        ScannerTestBookmarksTest,
                    >::new_scanner_test_bookmarks_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerTestBookmarksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScannerTest::construct(this as *mut ScannerTest);
        *(this as *mut *const rt::Table) = &raw const SCANNER_TEST_BOOKMARKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScannerTest::destroy(this as *mut ScannerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestBookmarksTestVtable {
    pub destroy: unsafe fn(*mut ScannerTestBookmarksTest),
    pub delete: unsafe fn(*mut ScannerTestBookmarksTest),
    pub set_up: unsafe fn(*mut ScannerTestBookmarksTest),
    pub tear_down: unsafe fn(*mut ScannerTestBookmarksTest),
    pub test_body: unsafe fn(*mut ScannerTestBookmarksTest),
    pub setup: unsafe fn(*mut ScannerTestBookmarksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_TEST_BOOKMARKS_TEST_VTABLE: rt::Const<(rt::VTable<ScannerTestBookmarksTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScannerTestBookmarksTestVtable {
            destroy: ScannerTestBookmarksTest::destroy,
            delete: |p0| unsafe {
                ScannerTestBookmarksTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ScannerTestBookmarksTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestAllThePushbacksTest {
    pub base: ScannerTest,
}

impl ScannerTestAllThePushbacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        for test_case in rt::each_in(TEST_CASES.p()) {
            let mut scanner = rt::room!(ScannerTestHelper);
            ScannerTest::make_scanner(&raw mut scanner, this as *mut ScannerTest, (*test_case).src);
            let _scanner = rt::guard(&raw mut scanner);
            let mut i: usize = 0;
            while !matches!(*(&raw const (*test_case).tokens as *const TokenValue).add(i), TokenValue::Eos) {
                check_tok!(
                    *(&raw const (*test_case).tokens as *const TokenValue).add(i),
                    Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
                    c"Token::Name(test_case.tokens[i]) == Token::Name(scanner->Next())"
                );
                i = i.wrapping_add(1);
            }
            check_tok!(
                TokenValue::Eos,
                Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
                c"Token::Name(Token::kEos) == Token::Name(scanner->Next())"
            );
        }
    }
}

pub static SCANNER_TEST_ALL_THE_PUSHBACKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_test_all_the_pushbacks_test_test_info() {
    *SCANNER_TEST_ALL_THE_PUSHBACKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScannerTestAllThePushbacksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScannerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllThePushbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            get_type_id_scanner_test(),
            SuiteApiResolver::<ScannerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<ScannerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                134,
            ),
            UniquePtrScannerTestAllThePushbacksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScannerTestAllThePushbacksTest>>(
                    TestFactoryImplVtable::<ScannerTestAllThePushbacksTest>::new_scanner_test_all_the_pushbacks_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestAllThePushbacksTestTestBodyStruct {
    pub src: *const i8,
    /// Large enough for any of the test cases.
    pub tokens: [TokenValue; 5],
}

pub static TEST_CASES: rt::Const<[ScannerTestAllThePushbacksTestTestBodyStruct; 4]> = rt::Const::new([
    ScannerTestAllThePushbacksTestTestBodyStruct {
        src: c"<-x".as_ptr(),
        tokens: [
            TokenValue::LessThan,
            TokenValue::Sub,
            TokenValue::Identifier,
            TokenValue::Eos,
            TokenValue::TemplateSpan,
        ],
    },
    ScannerTestAllThePushbacksTestTestBodyStruct {
        src: c"<!x".as_ptr(),
        tokens: [
            TokenValue::LessThan,
            TokenValue::Not,
            TokenValue::Identifier,
            TokenValue::Eos,
            TokenValue::TemplateSpan,
        ],
    },
    ScannerTestAllThePushbacksTestTestBodyStruct {
        src: c"<!-x".as_ptr(),
        tokens: [TokenValue::LessThan, TokenValue::Not, TokenValue::Sub, TokenValue::Identifier, TokenValue::Eos],
    },
    ScannerTestAllThePushbacksTestTestBodyStruct {
        src: c"<!-- xx -->\nx".as_ptr(),
        tokens: [
            TokenValue::Identifier,
            TokenValue::Eos,
            TokenValue::TemplateSpan,
            TokenValue::TemplateSpan,
            TokenValue::TemplateSpan,
        ],
    },
]);

impl ScannerTestAllThePushbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScannerTest::construct(this as *mut ScannerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCANNER_TEST_ALL_THE_PUSHBACKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScannerTest::destroy(this as *mut ScannerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestAllThePushbacksTestVtable {
    pub destroy: unsafe fn(*mut ScannerTestAllThePushbacksTest),
    pub delete: unsafe fn(*mut ScannerTestAllThePushbacksTest),
    pub set_up: unsafe fn(*mut ScannerTestAllThePushbacksTest),
    pub tear_down: unsafe fn(*mut ScannerTestAllThePushbacksTest),
    pub test_body: unsafe fn(*mut ScannerTestAllThePushbacksTest),
    pub setup: unsafe fn(*mut ScannerTestAllThePushbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_TEST_ALL_THE_PUSHBACKS_TEST_VTABLE: rt::Const<(rt::VTable<ScannerTestAllThePushbacksTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScannerTestAllThePushbacksTestVtable {
            destroy: ScannerTestAllThePushbacksTest::destroy,
            delete: |p0| unsafe {
                ScannerTestAllThePushbacksTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ScannerTestAllThePushbacksTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestPeekAheadAheadAwaitUsingDeclarationTest {
    pub base: ScannerTest,
}

impl ScannerTestPeekAheadAheadAwaitUsingDeclarationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorTokenValue, tokens = VectorTokenValue::new());
        {
            let mut scanner = rt::room!(ScannerTestHelper);
            ScannerTest::make_scanner(&raw mut scanner, this as *mut ScannerTest, TEST_BODY_SRC.p() as *const i8);
            let _scanner = rt::guard(&raw mut scanner);
            loop {
                VectorTokenValue::push_back_move_move_4(
                    &raw mut tokens,
                    Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
                );
                if matches!(Scanner::current_token(ScannerTestHelper::arrow(&raw const scanner)), TokenValue::Eos) {
                    break;
                }
            }
        }
        let mut scanner = rt::room!(ScannerTestHelper);
        ScannerTest::make_scanner(&raw mut scanner, this as *mut ScannerTest, TEST_BODY_SRC.p() as *const i8);
        let _scanner = rt::guard(&raw mut scanner);
        let mut bookmark = BookmarkScope::new(ScannerTestHelper::get(&raw const scanner));
        BookmarkScope::set(
            &raw mut bookmark,
            (*Scanner::peek_location(ScannerTestHelper::arrow(&raw const scanner))).beg_pos as usize,
        );
        BookmarkScope::apply(&raw mut bookmark);
        check_tok!(
            *VectorTokenValue::index(&raw mut tokens, 0),
            Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
            c"Token::Name(tokens[0]) == Token::Name(scanner->Next())"
        );
        check_tok!(
            *VectorTokenValue::index(&raw mut tokens, 1),
            Scanner::peek(ScannerTestHelper::arrow(&raw const scanner)),
            c"Token::Name(tokens[1]) == Token::Name(scanner->peek())"
        );
        check_tok!(
            *VectorTokenValue::index(&raw mut tokens, 2),
            Scanner::peek_ahead(ScannerTestHelper::arrow(&raw const scanner)),
            c"Token::Name(tokens[2]) == Token::Name(scanner->PeekAhead())"
        );
        check_tok!(
            *VectorTokenValue::index(&raw mut tokens, 3),
            Scanner::peek_ahead_ahead(ScannerTestHelper::arrow(&raw const scanner)),
            c"Token::Name(tokens[3]) == Token::Name(scanner->PeekAheadAhead())"
        );
    }
}

pub static SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_USING_DECLARATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_test_peek_ahead_ahead_await_using_declaration_test_test_info() {
    *SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_USING_DECLARATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScannerTestPeekAheadAheadAwaitUsingDeclarationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScannerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeekAheadAheadAwaitUsingDeclaration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            get_type_id_scanner_test(),
            SuiteApiResolver::<ScannerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<ScannerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                156,
            ),
            UniquePtrScannerTestPeekAheadAheadAwaitUsingDeclarationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScannerTestPeekAheadAheadAwaitUsingDeclarationTest>>(TestFactoryImplVtable::<ScannerTestPeekAheadAheadAwaitUsingDeclarationTest>::new_scanner_test_peek_ahead_ahead_await_using_declaration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_SRC: rt::Const<[i8; 19]> = rt::Const::new(rt::chars(b"await using a = 2;"));

impl ScannerTestPeekAheadAheadAwaitUsingDeclarationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScannerTest::construct(this as *mut ScannerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_USING_DECLARATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScannerTest::destroy(this as *mut ScannerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestPeekAheadAheadAwaitUsingDeclarationTestVtable {
    pub destroy: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitUsingDeclarationTest),
    pub delete: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitUsingDeclarationTest),
    pub set_up: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitUsingDeclarationTest),
    pub tear_down: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitUsingDeclarationTest),
    pub test_body: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitUsingDeclarationTest),
    pub setup: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitUsingDeclarationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_USING_DECLARATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerTestPeekAheadAheadAwaitUsingDeclarationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerTestPeekAheadAheadAwaitUsingDeclarationTestVtable {
        destroy: ScannerTestPeekAheadAheadAwaitUsingDeclarationTest::destroy,
        delete: |p0| unsafe {
            ScannerTestPeekAheadAheadAwaitUsingDeclarationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerTestPeekAheadAheadAwaitUsingDeclarationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestPeekAheadAheadAwaitExpressionTest {
    pub base: ScannerTest,
}

impl ScannerTestPeekAheadAheadAwaitExpressionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorTokenValue, tokens = VectorTokenValue::new());
        {
            let mut scanner = rt::room!(ScannerTestHelper);
            ScannerTest::make_scanner(
                &raw mut scanner,
                this as *mut ScannerTest,
                SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_TEST_BODY_SRC.p() as *const i8,
            );
            let _scanner = rt::guard(&raw mut scanner);
            loop {
                VectorTokenValue::push_back_move_move_4(
                    &raw mut tokens,
                    Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
                );
                if matches!(Scanner::current_token(ScannerTestHelper::arrow(&raw const scanner)), TokenValue::Eos) {
                    break;
                }
            }
        }
        let mut scanner = rt::room!(ScannerTestHelper);
        ScannerTest::make_scanner(
            &raw mut scanner,
            this as *mut ScannerTest,
            SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_TEST_BODY_SRC.p() as *const i8,
        );
        let _scanner = rt::guard(&raw mut scanner);
        let mut bookmark = BookmarkScope::new(ScannerTestHelper::get(&raw const scanner));
        BookmarkScope::set(
            &raw mut bookmark,
            (*Scanner::peek_location(ScannerTestHelper::arrow(&raw const scanner))).beg_pos as usize,
        );
        BookmarkScope::apply(&raw mut bookmark);
        check_tok!(
            *VectorTokenValue::index(&raw mut tokens, 0),
            Scanner::next_2(ScannerTestHelper::arrow(&raw const scanner)),
            c"Token::Name(tokens[0]) == Token::Name(scanner->Next())"
        );
        check_tok!(
            *VectorTokenValue::index(&raw mut tokens, 1),
            Scanner::peek(ScannerTestHelper::arrow(&raw const scanner)),
            c"Token::Name(tokens[1]) == Token::Name(scanner->peek())"
        );
        check_tok!(
            *VectorTokenValue::index(&raw mut tokens, 2),
            Scanner::peek_ahead(ScannerTestHelper::arrow(&raw const scanner)),
            c"Token::Name(tokens[2]) == Token::Name(scanner->PeekAhead())"
        );
        check_tok!(
            *VectorTokenValue::index(&raw mut tokens, 3),
            Scanner::peek_ahead_ahead(ScannerTestHelper::arrow(&raw const scanner)),
            c"Token::Name(tokens[3]) == Token::Name(scanner->PeekAheadAhead())"
        );
    }
}

pub static SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_scanner_test_peek_ahead_ahead_await_expression_test_test_info() {
    *SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScannerTestPeekAheadAheadAwaitExpressionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScannerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PeekAheadAheadAwaitExpression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            get_type_id_scanner_test(),
            SuiteApiResolver::<ScannerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ScannerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrScannerTestPeekAheadAheadAwaitExpressionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScannerTestPeekAheadAheadAwaitExpressionTest>>(TestFactoryImplVtable::<ScannerTestPeekAheadAheadAwaitExpressionTest>::new_scanner_test_peek_ahead_ahead_await_expression_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_TEST_BODY_SRC: rt::Const<[i8; 17]> =
    rt::Const::new(rt::chars(b"await using + 5;"));

impl ScannerTestPeekAheadAheadAwaitExpressionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScannerTest::construct(this as *mut ScannerTest);
        *(this as *mut *const rt::Table) =
            &raw const SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScannerTest::destroy(this as *mut ScannerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestPeekAheadAheadAwaitExpressionTestVtable {
    pub destroy: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitExpressionTest),
    pub delete: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitExpressionTest),
    pub set_up: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitExpressionTest),
    pub tear_down: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitExpressionTest),
    pub test_body: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitExpressionTest),
    pub setup: unsafe fn(*mut ScannerTestPeekAheadAheadAwaitExpressionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_VTABLE: rt::Const<(
    rt::VTable<ScannerTestPeekAheadAheadAwaitExpressionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerTestPeekAheadAheadAwaitExpressionTestVtable {
        destroy: ScannerTestPeekAheadAheadAwaitExpressionTest::destroy,
        delete: |p0| unsafe {
            ScannerTestPeekAheadAheadAwaitExpressionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScannerTestPeekAheadAheadAwaitExpressionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

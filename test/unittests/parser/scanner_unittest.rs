// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/scanner-unittest.cc

use std::ptr;
use crate::include::v8_isolate::Isolate;
use crate::lib::memory::{
    UniquePtrScannerTestAllThePushbacksTest, UniquePtrScannerTestBookmarksTest,
    UniquePtrScannerTestHasImmediateCommaOrRightBracketTest, UniquePtrScannerTestPeekAheadAheadAwaitExpressionTest,
    UniquePtrScannerTestPeekAheadAheadAwaitUsingDeclarationTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq};
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::scanner::{BookmarkScope, Scanner, Utf16CharacterStream};
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::parsing::token::TokenValue;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_scanner_test;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

// Tests v8::internal::Scanner. Note that presently most unit tests for the
// Scanner are in parsing-unittest.cc, rather than here.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ScannerTest, base: InternalTestWithIsolate);

impl ScannerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCANNER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestHelper {
    pub stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub scanner: unique_ptr<Scanner, default_delete<Scanner>>,
}

impl ScannerTestHelper {
    #[inline]
    pub unsafe fn new() -> Self { Self { stream: unique_ptr::new(), scanner: unique_ptr::new() } }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<Scanner> { self.scanner.get() }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<Scanner> { self.scanner.get() }
}

impl rt::Destroy for ScannerTestHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScannerTestHelper) { ScannerTestHelper::destroy(&*this) }
}

rt::leads!(ScannerTestHelper => Scanner, |this| this.arrow());

impl ScannerTestHelper {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.scanner.destroy::<(), (), (), ()>();
        self.stream.destroy::<(), (), (), ()>();
    }
}

impl ScannerTest {
    #[inline]
    pub unsafe fn make_scanner(&self, ret: Ptr<ScannerTestHelper>, src: Ptr<i8>) {
        *ret.m() = ScannerTestHelper::new();
        let _helper = rt::guard(ret);
        ret.stream.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(ScannerStream::for_testing(src)).0));
        ret.scanner.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(unique_ptr::<Scanner, default_delete<Scanner>>::with_ptr({
                let p = rt::operator_new(size_of::<Scanner>()).cast::<Scanner>();
                p.construct(ret.stream.get(), UnoptimizedCompileFlags::for_test(Isolate::get_current().cast()));
                p
            }))
            .0,
        ));
        ret.scanner.initialize();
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
    type_info: ptr::null(),
    slots: ScannerTestVtable {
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

pub static SRC_SIMPLE: rt::Const<[i8; 40]> = rt::Const::new(rt::chars(b"function foo() { var x = 2 * a() + b; }"));

// CHECK_TOK checks token equality, but by checking for equality of the token
// names. That should have the same result, but has much nicer error messaages.
macro_rules! check_tok {
    ($a:expr, $b:expr, $text:literal) => {
        let _cmp = crate::src::parsing::token::Token::name($a) == crate::src::parsing::token::Token::name($b);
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

rt::derives!(ScannerTestHasImmediateCommaOrRightBracketTest, base: ScannerTest);

impl ScannerTestHasImmediateCommaOrRightBracketTest {
    pub unsafe fn test_body(&self) {
        for test_case in rt::each_in(TEST_BODY_CASES.p()) {
            for lookahead in 0..3i32 {
                rt::object!(ScannerTestHelper, mut scanner = self.make_scanner(test_case.source));
                if lookahead > 0 {
                    scanner.peek_ahead();
                }
                if lookahead > 1 {
                    scanner.peek_ahead_ahead();
                }
                check_eq!(
                    (test_case.is_immediate_delimiter && lookahead == 0),
                    scanner.has_immediate_comma_or_right_bracket(),
                    c"test_case.is_immediate_delimiter && lookahead == 0 == scanner->HasImmediateCommaOrRightBracket()"
                );
                check_tok!(
                    test_case.literal,
                    scanner.next_mut_2(),
                    c"Token::Name(test_case.literal) == Token::Name(scanner->Next())"
                );
                check_tok!(
                    test_case.following,
                    scanner.next_mut_2(),
                    c"Token::Name(test_case.following) == Token::Name(scanner->Next())"
                );
                rt::object!(ScannerTestHelper, mut error_scanner = self.make_scanner(test_case.source));
                if lookahead > 0 {
                    error_scanner.peek_ahead();
                }
                if lookahead > 1 {
                    error_scanner.peek_ahead_ahead();
                }
                error_scanner.set_parser_error();
                check!(
                    !error_scanner.has_immediate_comma_or_right_bracket(),
                    c"!error_scanner->HasImmediateCommaOrRightBracket()"
                );
                check_tok!(
                    TokenValue::Illegal,
                    error_scanner.next_mut_2(),
                    c"Token::Name(Token::kIllegal) == Token::Name(error_scanner->Next())"
                );
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerTest".p(), rt::zeroed!(allocator<i8>))).0), c"HasImmediateCommaOrRightBracket".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 56)).0), get_type_id_scanner_test(), SuiteApiResolver::<ScannerTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-unittest.cc".p(), 56), SuiteApiResolver::<ScannerTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-unittest.cc".p(), 56), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerTestHasImmediateCommaOrRightBracketTest>(TestFactoryImpl::<ScannerTestHasImmediateCommaOrRightBracketTest>::new_scanner_test_has_immediate_comma_or_right_bracket_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
    pub source: Ptr<i8>,
    pub literal: TokenValue,
    pub following: TokenValue,
    pub is_immediate_delimiter: bool,
}

pub static TEST_BODY_CASES: rt::Const<[ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct; 14]> =
    rt::Const::new([
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1,2".as_ptr()),
            literal: TokenValue::Smi,
            following: TokenValue::Comma,
            is_immediate_delimiter: true,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1]".as_ptr()),
            literal: TokenValue::Smi,
            following: TokenValue::RightBracket,
            is_immediate_delimiter: true,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1 ,2".as_ptr()),
            literal: TokenValue::Smi,
            following: TokenValue::Comma,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1\n]".as_ptr()),
            literal: TokenValue::Smi,
            following: TokenValue::RightBracket,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1/*comment*/,2".as_ptr()),
            literal: TokenValue::Smi,
            following: TokenValue::Comma,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1//comment\n]".as_ptr()),
            literal: TokenValue::Smi,
            following: TokenValue::RightBracket,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1n]".as_ptr()),
            literal: TokenValue::BigInt,
            following: TokenValue::RightBracket,
            is_immediate_delimiter: true,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"'s',2".as_ptr()),
            literal: TokenValue::String,
            following: TokenValue::Comma,
            is_immediate_delimiter: true,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"null]".as_ptr()),
            literal: TokenValue::NullLiteral,
            following: TokenValue::RightBracket,
            is_immediate_delimiter: true,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1".as_ptr()),
            literal: TokenValue::Smi,
            following: TokenValue::Eos,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1/*".as_ptr()),
            literal: TokenValue::Smi,
            following: TokenValue::Illegal,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1+2]".as_ptr()),
            literal: TokenValue::Smi,
            following: TokenValue::Add,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"1/*]*/+2".as_ptr()),
            literal: TokenValue::Smi,
            following: TokenValue::Add,
            is_immediate_delimiter: false,
        },
        ScannerTestHasImmediateCommaOrRightBracketTestTestBodyStruct {
            source: Ptr::new(c"'s'.length]".as_ptr()),
            literal: TokenValue::String,
            following: TokenValue::Period,
            is_immediate_delimiter: false,
        },
    ]);

impl ScannerTestHasImmediateCommaOrRightBracketTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScannerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_TEST_HAS_IMMEDIATE_COMMA_OR_RIGHT_BRACKET_TEST_VTABLE));
        // CHECK_TOK checks token equality, but by checking for equality of the token
        // names. That should have the same result, but has much nicer error messaages.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScannerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ScannerTestHasImmediateCommaOrRightBracketTestVtable {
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
pub struct ScannerTestBookmarksTest {
    pub base: ScannerTest,
}

rt::derives!(ScannerTestBookmarksTest, base: ScannerTest);

impl ScannerTestBookmarksTest {
    pub unsafe fn test_body(&self) {
        // Scan through the given source and record the tokens for use as reference
        // below.
        rt::scoped!(vector<TokenValue, allocator<TokenValue>>, tokens = vector::<TokenValue, allocator<TokenValue>>::new());
        {
            rt::object!(ScannerTestHelper, mut scanner = self.make_scanner(SRC_SIMPLE.p().cast()));
            loop {
                tokens.push_back_move(scanner.next_mut_2());
                if matches!(scanner.current_token(), TokenValue::Eos) {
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
        while bookmark_pos < tokens.size() {
            {
                rt::object!(ScannerTestHelper, mut scanner = self.make_scanner(SRC_SIMPLE.p().cast()));
                let bookmark = BookmarkScope::new(scanner.get());
                let mut i: usize = 0;
                while i < bookmark_pos.wrapping_add(10).min(tokens.size()) {
                    if i == bookmark_pos {
                        bookmark.set(scanner.peek_location().beg_pos as usize);
                    }
                    check_tok!(
                        *tokens.index_mut(i),
                        scanner.next_mut_2(),
                        c"Token::Name(tokens[i]) == Token::Name(scanner->Next())"
                    );
                    i += 1;
                }
                bookmark.apply();
                let mut i = bookmark_pos;
                while i < tokens.size() {
                    check_tok!(
                        *tokens.index_mut(i),
                        scanner.next_mut_2(),
                        c"Token::Name(tokens[i]) == Token::Name(scanner->Next())"
                    );
                    i += 1;
                }
            }
            bookmark_pos += 1;
        }
    }
}

pub static SCANNER_TEST_BOOKMARKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scanner_test_bookmarks_test_test_info() {
    *SCANNER_TEST_BOOKMARKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScannerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Bookmarks".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/scanner-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    98,
                ))
                .0,
            ),
            get_type_id_scanner_test(),
            SuiteApiResolver::<ScannerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".p(),
                98,
            ),
            SuiteApiResolver::<ScannerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".p(),
                98,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScannerTestBookmarksTest>(TestFactoryImpl::<
                    ScannerTestBookmarksTest,
                >::new_scanner_test_bookmarks_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ScannerTestBookmarksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScannerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCANNER_TEST_BOOKMARKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScannerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ScannerTestBookmarksTestVtable {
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
pub struct ScannerTestAllThePushbacksTest {
    pub base: ScannerTest,
}

rt::derives!(ScannerTestAllThePushbacksTest, base: ScannerTest);

impl ScannerTestAllThePushbacksTest {
    pub unsafe fn test_body(&self) {
        for test_case in rt::each_in(TEST_CASES.p()) {
            rt::object!(ScannerTestHelper, mut scanner = self.make_scanner(test_case.src));
            let mut i: usize = 0;
            while !matches!(*test_case.tokens.p().cast::<TokenValue>().add(i), TokenValue::Eos) {
                check_tok!(
                    *test_case.tokens.p().cast::<TokenValue>().add(i),
                    scanner.next_mut_2(),
                    c"Token::Name(test_case.tokens[i]) == Token::Name(scanner->Next())"
                );
                i = i.wrapping_add(1);
            }
            check_tok!(
                TokenValue::Eos,
                scanner.next_mut_2(),
                c"Token::Name(Token::kEos) == Token::Name(scanner->Next())"
            );
        }
    }
}

pub static SCANNER_TEST_ALL_THE_PUSHBACKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scanner_test_all_the_pushbacks_test_test_info() {
    *SCANNER_TEST_ALL_THE_PUSHBACKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScannerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AllThePushbacks".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/scanner-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    134,
                ))
                .0,
            ),
            get_type_id_scanner_test(),
            SuiteApiResolver::<ScannerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".p(),
                134,
            ),
            SuiteApiResolver::<ScannerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/scanner-unittest.cc".p(),
                134,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScannerTestAllThePushbacksTest>(
                    TestFactoryImpl::<ScannerTestAllThePushbacksTest>::new_scanner_test_all_the_pushbacks_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTestAllThePushbacksTestTestBodyStruct {
    pub src: Ptr<i8>,
    /// Large enough for any of the test cases.
    pub tokens: [TokenValue; 5],
}

pub static TEST_CASES: rt::Const<[ScannerTestAllThePushbacksTestTestBodyStruct; 4]> = rt::Const::new([
    ScannerTestAllThePushbacksTestTestBodyStruct {
        src: Ptr::new(c"<-x".as_ptr()),
        tokens: [
            TokenValue::LessThan,
            TokenValue::Sub,
            TokenValue::Identifier,
            TokenValue::Eos,
            TokenValue::TemplateSpan,
        ],
    },
    ScannerTestAllThePushbacksTestTestBodyStruct {
        src: Ptr::new(c"<!x".as_ptr()),
        tokens: [
            TokenValue::LessThan,
            TokenValue::Not,
            TokenValue::Identifier,
            TokenValue::Eos,
            TokenValue::TemplateSpan,
        ],
    },
    ScannerTestAllThePushbacksTestTestBodyStruct {
        src: Ptr::new(c"<!-x".as_ptr()),
        tokens: [TokenValue::LessThan, TokenValue::Not, TokenValue::Sub, TokenValue::Identifier, TokenValue::Eos],
    },
    ScannerTestAllThePushbacksTestTestBodyStruct {
        src: Ptr::new(c"<!-- xx -->\nx".as_ptr()),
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
    pub unsafe fn construct(&self) {
        ScannerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCANNER_TEST_ALL_THE_PUSHBACKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScannerTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ScannerTestAllThePushbacksTestVtable {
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
pub struct ScannerTestPeekAheadAheadAwaitUsingDeclarationTest {
    pub base: ScannerTest,
}

rt::derives!(ScannerTestPeekAheadAheadAwaitUsingDeclarationTest, base: ScannerTest);

impl ScannerTestPeekAheadAheadAwaitUsingDeclarationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<TokenValue, allocator<TokenValue>>, tokens = vector::<TokenValue, allocator<TokenValue>>::new());
        {
            rt::object!(ScannerTestHelper, mut scanner = self.make_scanner(TEST_BODY_SRC.p().cast()));
            loop {
                tokens.push_back_move(scanner.next_mut_2());
                if matches!(scanner.current_token(), TokenValue::Eos) {
                    break;
                }
            }
        }
        rt::object!(ScannerTestHelper, mut scanner = self.make_scanner(TEST_BODY_SRC.p().cast()));
        let bookmark = BookmarkScope::new(scanner.get());
        bookmark.set(scanner.peek_location().beg_pos as usize);
        bookmark.apply();
        check_tok!(
            *tokens.index_mut(0),
            scanner.next_mut_2(),
            c"Token::Name(tokens[0]) == Token::Name(scanner->Next())"
        );
        check_tok!(*tokens.index_mut(1), scanner.peek(), c"Token::Name(tokens[1]) == Token::Name(scanner->peek())");
        check_tok!(
            *tokens.index_mut(2),
            scanner.peek_ahead(),
            c"Token::Name(tokens[2]) == Token::Name(scanner->PeekAhead())"
        );
        check_tok!(
            *tokens.index_mut(3),
            scanner.peek_ahead_ahead(),
            c"Token::Name(tokens[3]) == Token::Name(scanner->PeekAheadAhead())"
        );
    }
}

pub static SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_USING_DECLARATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_scanner_test_peek_ahead_ahead_await_using_declaration_test_test_info() {
    *SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_USING_DECLARATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PeekAheadAheadAwaitUsingDeclaration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 156)).0), get_type_id_scanner_test(), SuiteApiResolver::<ScannerTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-unittest.cc".p(), 156), SuiteApiResolver::<ScannerTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-unittest.cc".p(), 156), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerTestPeekAheadAheadAwaitUsingDeclarationTest>(TestFactoryImpl::<ScannerTestPeekAheadAheadAwaitUsingDeclarationTest>::new_scanner_test_peek_ahead_ahead_await_using_declaration_test())).0).release().cast())
    };
}

pub static TEST_BODY_SRC: rt::Const<[i8; 19]> = rt::Const::new(rt::chars(b"await using a = 2;"));

impl ScannerTestPeekAheadAheadAwaitUsingDeclarationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScannerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_USING_DECLARATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScannerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ScannerTestPeekAheadAheadAwaitUsingDeclarationTestVtable {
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
pub struct ScannerTestPeekAheadAheadAwaitExpressionTest {
    pub base: ScannerTest,
}

rt::derives!(ScannerTestPeekAheadAheadAwaitExpressionTest, base: ScannerTest);

impl ScannerTestPeekAheadAheadAwaitExpressionTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<TokenValue, allocator<TokenValue>>, tokens = vector::<TokenValue, allocator<TokenValue>>::new());
        {
            rt::object!(ScannerTestHelper, mut scanner = self.make_scanner(SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_TEST_BODY_SRC.p().cast()));
            loop {
                tokens.push_back_move(scanner.next_mut_2());
                if matches!(scanner.current_token(), TokenValue::Eos) {
                    break;
                }
            }
        }
        rt::object!(ScannerTestHelper, mut scanner = self.make_scanner(SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_TEST_BODY_SRC.p().cast()));
        let bookmark = BookmarkScope::new(scanner.get());
        bookmark.set(scanner.peek_location().beg_pos as usize);
        bookmark.apply();
        check_tok!(
            *tokens.index_mut(0),
            scanner.next_mut_2(),
            c"Token::Name(tokens[0]) == Token::Name(scanner->Next())"
        );
        check_tok!(*tokens.index_mut(1), scanner.peek(), c"Token::Name(tokens[1]) == Token::Name(scanner->peek())");
        check_tok!(
            *tokens.index_mut(2),
            scanner.peek_ahead(),
            c"Token::Name(tokens[2]) == Token::Name(scanner->PeekAhead())"
        );
        check_tok!(
            *tokens.index_mut(3),
            scanner.peek_ahead_ahead(),
            c"Token::Name(tokens[3]) == Token::Name(scanner->PeekAheadAhead())"
        );
    }
}

pub static SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_scanner_test_peek_ahead_ahead_await_expression_test_test_info() {
    *SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScannerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PeekAheadAheadAwaitExpression".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/scanner-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_type_id_scanner_test(), SuiteApiResolver::<ScannerTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/scanner-unittest.cc".p(), 178), SuiteApiResolver::<ScannerTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/scanner-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScannerTestPeekAheadAheadAwaitExpressionTest>(TestFactoryImpl::<ScannerTestPeekAheadAheadAwaitExpressionTest>::new_scanner_test_peek_ahead_ahead_await_expression_test())).0).release().cast())
    };
}

pub static SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_TEST_BODY_SRC: rt::Const<[i8; 17]> =
    rt::Const::new(rt::chars(b"await using + 5;"));

impl ScannerTestPeekAheadAheadAwaitExpressionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScannerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCANNER_TEST_PEEK_AHEAD_AHEAD_AWAIT_EXPRESSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScannerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ScannerTestPeekAheadAheadAwaitExpressionTestVtable {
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

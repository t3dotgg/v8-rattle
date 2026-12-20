// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/scanner-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_9b19_09b19, make_unique_T_712, unique_ptr_75e3, unique_ptr_977a, unique_ptr_Scanner,
    unique_ptr_Utf16CharacterStream, unique_ptr_a89c, unique_ptr_ab53,
};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_c67f9};
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::scanner::{Scanner, Scanner_BookmarkScope};
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::parsing::token::{Token, Token_Value};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ScannerTest;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// Tests v8::internal::Scanner. Note that presently most unit tests for the
// Scanner are in parsing-unittest.cc, rather than here.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_vtable {
    pub destroy: unsafe fn(*mut ScannerTest),
    pub delete: unsafe fn(*mut ScannerTest),
    pub SetUp: unsafe fn(*mut ScannerTest),
    pub TearDown: unsafe fn(*mut ScannerTest),
    pub TestBody: unsafe fn(*mut ScannerTest),
    pub Setup: unsafe fn(*mut ScannerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerTest_VTABLE: rt::Const<(rt::VTable<ScannerTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerTest_vtable {
        destroy: ScannerTest::dtor,
        delete: |p0| unsafe {
            ScannerTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const ScannerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_ScannerTestHelper {
    pub stream: unique_ptr_Utf16CharacterStream,
    pub scanner: unique_ptr_Scanner,
}

impl rt::Destroy for ScannerTest_ScannerTestHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScannerTest_ScannerTestHelper) { ScannerTest_ScannerTestHelper::dtor(this) }
}

impl ScannerTest_ScannerTestHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Scanner::__Cr_dtor_dc263(&raw mut (*this).scanner);
        unique_ptr_Utf16CharacterStream::__Cr_dtor_fa80b(&raw mut (*this).stream);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { stream: unique_ptr_Utf16CharacterStream::new_157(), scanner: unique_ptr_Scanner::new_157() }
    }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Scanner { (*this).scanner.get() }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut Scanner { (*this).scanner.get() }
}

impl ScannerTest {
    #[inline]
    pub unsafe fn make_scanner(ret: *mut ScannerTest_ScannerTestHelper, this: *mut Self, src: *const i8) {
        *ret = ScannerTest_ScannerTestHelper::new();
        let _helper = rt::guard(ret);
        unique_ptr_Utf16CharacterStream::op_assign_unique_ptr_Utf16CharacterStream_ref(
            &raw mut (*ret).stream,
            &mut rt::scoped(ScannerStream::ForTesting(src)).0,
        );
        let p_1 = rt::operator_new(size_of::<Scanner>()) as *mut Scanner;
        Scanner::ctor(
            p_1,
            (*ret).stream.get(),
            UnoptimizedCompileFlags::ForTest(Isolate::GetCurrent() as *mut crate::src::execution::isolate::Isolate),
        );
        unique_ptr_Scanner::op_assign_unique_ptr_Scanner_ref(
            &raw mut (*ret).scanner,
            &mut rt::scoped(unique_ptr_Scanner::new_165(p_1)).0,
        );
        Scanner::Initialize((*ret).scanner.op_arrow());
        core::mem::forget(_helper);
    }
}

pub static src_simple: rt::Const<[i8; 40]> = rt::Const::new(rt::chars(b"function foo() { var x = 2 * a() + b; }"));

// CHECK_TOK checks token equality, but by checking for equality of the token
// names. That should have the same result, but has much nicer error messaages.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_HasImmediateCommaOrRightBracket_Test {
    pub base: ScannerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_HasImmediateCommaOrRightBracket_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerTest_HasImmediateCommaOrRightBracket_Test),
    pub delete: unsafe fn(*mut ScannerTest_HasImmediateCommaOrRightBracket_Test),
    pub SetUp: unsafe fn(*mut ScannerTest_HasImmediateCommaOrRightBracket_Test),
    pub TearDown: unsafe fn(*mut ScannerTest_HasImmediateCommaOrRightBracket_Test),
    pub TestBody: unsafe fn(*mut ScannerTest_HasImmediateCommaOrRightBracket_Test),
    pub Setup:
        unsafe fn(*mut ScannerTest_HasImmediateCommaOrRightBracket_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerTest_HasImmediateCommaOrRightBracket_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerTest_HasImmediateCommaOrRightBracket_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerTest_HasImmediateCommaOrRightBracket_Test_vtable {
        destroy: ScannerTest_HasImmediateCommaOrRightBracket_Test::dtor,
        delete: |p0| unsafe {
            ScannerTest_HasImmediateCommaOrRightBracket_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerTest_HasImmediateCommaOrRightBracket_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerTest_HasImmediateCommaOrRightBracket_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScannerTest::ctor(this as *mut ScannerTest);
        *(this as *mut *const rt::Table) =
            &raw const ScannerTest_HasImmediateCommaOrRightBracket_Test_VTABLE.0.0.slots as *const rt::Table;
        // CHECK_TOK checks token equality, but by checking for equality of the token
        // names. That should have the same result, but has much nicer error messaages.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for test_case in rt::each_in(ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_cases.p()) {
            for lookahead in 0..3i32 {
                let mut scanner = rt::room!(ScannerTest_ScannerTestHelper);
                ScannerTest::make_scanner(&raw mut scanner, this as *mut ScannerTest, (*test_case).source);
                let _scanner = rt::guard(&raw mut scanner);
                if lookahead > 0 {
                    Scanner::PeekAhead(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner));
                }
                if lookahead > 1 {
                    Scanner::PeekAheadAhead(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner));
                }
                let _cmp = CmpEQImpl_bool_bool(
                    (*test_case).is_immediate_delimiter && lookahead == 0,
                    Scanner::HasImmediateCommaOrRightBracket(ScannerTest_ScannerTestHelper::op_arrow(
                        &raw const scanner,
                    )),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"test_case.is_immediate_delimiter && lookahead == 0 == scanner->HasImmediateCommaOrRightBracket()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
                    Token::Name((*test_case).literal),
                    Token::Name(Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
                );
                rt::check!(_cmp, V8_Fatal, c"Token::Name(test_case.literal) == Token::Name(scanner->Next())");
                let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
                    Token::Name((*test_case).following),
                    Token::Name(Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
                );
                rt::check!(_cmp, V8_Fatal, c"Token::Name(test_case.following) == Token::Name(scanner->Next())");
                let mut error_scanner = rt::room!(ScannerTest_ScannerTestHelper);
                ScannerTest::make_scanner(&raw mut error_scanner, this as *mut ScannerTest, (*test_case).source);
                let _error_scanner = rt::guard(&raw mut error_scanner);
                if lookahead > 0 {
                    Scanner::PeekAhead(ScannerTest_ScannerTestHelper::op_arrow(&raw const error_scanner));
                }
                if lookahead > 1 {
                    Scanner::PeekAheadAhead(ScannerTest_ScannerTestHelper::op_arrow(&raw const error_scanner));
                }
                Scanner::set_parser_error(ScannerTest_ScannerTestHelper::op_arrow(&raw const error_scanner));
                rt::check!(
                    !Scanner::HasImmediateCommaOrRightBracket(ScannerTest_ScannerTestHelper::op_arrow(
                        &raw const error_scanner
                    )),
                    V8_Fatal,
                    c"!error_scanner->HasImmediateCommaOrRightBracket()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
                    Token::Name(Token::kIllegal),
                    Token::Name(Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const error_scanner))),
                );
                rt::check!(_cmp, V8_Fatal, c"Token::Name(Token::kIllegal) == Token::Name(error_scanner->Next())");
            }
        }
    }
}

pub static ScannerTest_HasImmediateCommaOrRightBracket_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerTest_HasImmediateCommaOrRightBracket_Test_test_info_() {
    *ScannerTest_HasImmediateCommaOrRightBracket_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a89c);
        string::ctor_0(t_1.p(), c"ScannerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HasImmediateCommaOrRightBracket".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScannerTest(),
            SuiteApiResolver::<ScannerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<ScannerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                56,
            ),
            unique_ptr_a89c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerTest_HasImmediateCommaOrRightBracket_Test>>(
                    TestFactoryImpl::<ScannerTest_HasImmediateCommaOrRightBracket_Test>::internal_new_2688a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerTest_HasImmediateCommaOrRightBracket_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScannerTest::dtor(this as *mut ScannerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
    pub source: *const i8,
    pub literal: Token_Value,
    pub following: Token_Value,
    pub is_immediate_delimiter: bool,
}

pub static ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_cases: rt::Const<
    [ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct; 14],
> = rt::Const::new([
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1,2".as_ptr(),
        literal: Token::kSmi,
        following: Token::kComma,
        is_immediate_delimiter: true,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1]".as_ptr(),
        literal: Token::kSmi,
        following: Token::kRightBracket,
        is_immediate_delimiter: true,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1 ,2".as_ptr(),
        literal: Token::kSmi,
        following: Token::kComma,
        is_immediate_delimiter: false,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1\n]".as_ptr(),
        literal: Token::kSmi,
        following: Token::kRightBracket,
        is_immediate_delimiter: false,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1/*comment*/,2".as_ptr(),
        literal: Token::kSmi,
        following: Token::kComma,
        is_immediate_delimiter: false,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1//comment\n]".as_ptr(),
        literal: Token::kSmi,
        following: Token::kRightBracket,
        is_immediate_delimiter: false,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1n]".as_ptr(),
        literal: Token::kBigInt,
        following: Token::kRightBracket,
        is_immediate_delimiter: true,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"'s',2".as_ptr(),
        literal: Token::kString,
        following: Token::kComma,
        is_immediate_delimiter: true,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"null]".as_ptr(),
        literal: Token::kNullLiteral,
        following: Token::kRightBracket,
        is_immediate_delimiter: true,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1".as_ptr(),
        literal: Token::kSmi,
        following: Token::kEos,
        is_immediate_delimiter: false,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1/*".as_ptr(),
        literal: Token::kSmi,
        following: Token::kIllegal,
        is_immediate_delimiter: false,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1+2]".as_ptr(),
        literal: Token::kSmi,
        following: Token::kAdd,
        is_immediate_delimiter: false,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"1/*]*/+2".as_ptr(),
        literal: Token::kSmi,
        following: Token::kAdd,
        is_immediate_delimiter: false,
    },
    ScannerTest_HasImmediateCommaOrRightBracket_Test_TestBody_Struct {
        source: c"'s'.length]".as_ptr(),
        literal: Token::kString,
        following: Token::kPeriod,
        is_immediate_delimiter: false,
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_Bookmarks_Test {
    pub base: ScannerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_Bookmarks_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerTest_Bookmarks_Test),
    pub delete: unsafe fn(*mut ScannerTest_Bookmarks_Test),
    pub SetUp: unsafe fn(*mut ScannerTest_Bookmarks_Test),
    pub TearDown: unsafe fn(*mut ScannerTest_Bookmarks_Test),
    pub TestBody: unsafe fn(*mut ScannerTest_Bookmarks_Test),
    pub Setup: unsafe fn(*mut ScannerTest_Bookmarks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerTest_Bookmarks_Test_VTABLE: rt::Const<(rt::VTable<ScannerTest_Bookmarks_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScannerTest_Bookmarks_Test_vtable {
            destroy: ScannerTest_Bookmarks_Test::dtor,
            delete: |p0| unsafe {
                ScannerTest_Bookmarks_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ScannerTest_Bookmarks_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ScannerTest_Bookmarks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScannerTest::ctor(this as *mut ScannerTest);
        *(this as *mut *const rt::Table) = &raw const ScannerTest_Bookmarks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Scan through the given source and record the tokens for use as reference
        // below.
        let mut tokens = vector_JsType::new();
        let _tokens = rt::guard(&raw mut tokens);
        {
            let mut scanner = rt::room!(ScannerTest_ScannerTestHelper);
            ScannerTest::make_scanner(&raw mut scanner, this as *mut ScannerTest, src_simple.p() as *const i8);
            let _scanner = rt::guard(&raw mut scanner);
            loop {
                vector_JsType::__Cr_push_back_T_780bf(
                    &raw mut tokens,
                    Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner)),
                );
                if Scanner::current_token(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner)) == Token::kEos {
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
        while bookmark_pos < vector_JsType::size(&raw const tokens) {
            {
                let mut scanner = rt::room!(ScannerTest_ScannerTestHelper);
                ScannerTest::make_scanner(&raw mut scanner, this as *mut ScannerTest, src_simple.p() as *const i8);
                let _scanner_2 = rt::guard(&raw mut scanner);
                let mut bookmark = Scanner_BookmarkScope::new(ScannerTest_ScannerTestHelper::get(&raw const scanner));
                let mut i: usize = 0;
                while i < bookmark_pos.wrapping_add(10).min(vector_JsType::size(&raw const tokens)) {
                    if i == bookmark_pos {
                        Scanner_BookmarkScope::Set(
                            &raw mut bookmark,
                            (*Scanner::peek_location(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner)))
                                .beg_pos as usize,
                        );
                    }
                    let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
                        Token::Name(*vector_JsType::op_index(&raw mut tokens, i)),
                        Token::Name(Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Token::Name(tokens[i]) == Token::Name(scanner->Next())");
                    i = i.wrapping_add(1);
                }
                Scanner_BookmarkScope::Apply(&raw mut bookmark);
                let mut i = bookmark_pos;
                while i < vector_JsType::size(&raw const tokens) {
                    let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
                        Token::Name(*vector_JsType::op_index(&raw mut tokens, i)),
                        Token::Name(Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Token::Name(tokens[i]) == Token::Name(scanner->Next())");
                    i = i.wrapping_add(1);
                }
            }
            bookmark_pos = bookmark_pos.wrapping_add(1);
        }
    }
}

pub static ScannerTest_Bookmarks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerTest_Bookmarks_Test_test_info_() {
    *ScannerTest_Bookmarks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_977a);
        string::ctor_0(t_1.p(), c"ScannerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Bookmarks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScannerTest(),
            SuiteApiResolver::<ScannerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<ScannerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_977a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerTest_Bookmarks_Test>>(TestFactoryImpl::<
                    ScannerTest_Bookmarks_Test,
                >::internal_new_75e23(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerTest_Bookmarks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScannerTest::dtor(this as *mut ScannerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_AllThePushbacks_Test {
    pub base: ScannerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_AllThePushbacks_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerTest_AllThePushbacks_Test),
    pub delete: unsafe fn(*mut ScannerTest_AllThePushbacks_Test),
    pub SetUp: unsafe fn(*mut ScannerTest_AllThePushbacks_Test),
    pub TearDown: unsafe fn(*mut ScannerTest_AllThePushbacks_Test),
    pub TestBody: unsafe fn(*mut ScannerTest_AllThePushbacks_Test),
    pub Setup: unsafe fn(*mut ScannerTest_AllThePushbacks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerTest_AllThePushbacks_Test_VTABLE: rt::Const<(rt::VTable<ScannerTest_AllThePushbacks_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScannerTest_AllThePushbacks_Test_vtable {
            destroy: ScannerTest_AllThePushbacks_Test::dtor,
            delete: |p0| unsafe {
                ScannerTest_AllThePushbacks_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ScannerTest_AllThePushbacks_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ScannerTest_AllThePushbacks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScannerTest::ctor(this as *mut ScannerTest);
        *(this as *mut *const rt::Table) =
            &raw const ScannerTest_AllThePushbacks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for test_case in rt::each_in(ScannerTest_AllThePushbacks_Test_TestBody_test_cases.p()) {
            let mut scanner = rt::room!(ScannerTest_ScannerTestHelper);
            ScannerTest::make_scanner(&raw mut scanner, this as *mut ScannerTest, (*test_case).src);
            let _scanner = rt::guard(&raw mut scanner);
            let mut i: usize = 0;
            while *(&raw const (*test_case).tokens as *const Token_Value).add(i) != Token::kEos {
                let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
                    Token::Name(*(&raw const (*test_case).tokens as *const Token_Value).add(i)),
                    Token::Name(Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
                );
                rt::check!(_cmp, V8_Fatal, c"Token::Name(test_case.tokens[i]) == Token::Name(scanner->Next())");
                i = i.wrapping_add(1);
            }
            let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
                Token::Name(Token::kEos),
                Token::Name(Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
            );
            rt::check!(_cmp, V8_Fatal, c"Token::Name(Token::kEos) == Token::Name(scanner->Next())");
        }
    }
}

pub static ScannerTest_AllThePushbacks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerTest_AllThePushbacks_Test_test_info_() {
    *ScannerTest_AllThePushbacks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab53);
        string::ctor_0(t_1.p(), c"ScannerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllThePushbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScannerTest(),
            SuiteApiResolver::<ScannerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<ScannerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                134,
            ),
            unique_ptr_ab53::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerTest_AllThePushbacks_Test>>(TestFactoryImpl::<
                    ScannerTest_AllThePushbacks_Test,
                >::internal_new_d43bb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerTest_AllThePushbacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScannerTest::dtor(this as *mut ScannerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_AllThePushbacks_Test_TestBody_Struct {
    pub src: *const i8,
    /// Large enough for any of the test cases.
    pub tokens: [Token_Value; 5],
}

pub static ScannerTest_AllThePushbacks_Test_TestBody_test_cases: rt::Const<
    [ScannerTest_AllThePushbacks_Test_TestBody_Struct; 4],
> = rt::Const::new([
    ScannerTest_AllThePushbacks_Test_TestBody_Struct {
        src: c"<-x".as_ptr(),
        tokens: [Token::kLessThan, Token::kSub, Token::kIdentifier, Token::kEos, Token::kTemplateSpan],
    },
    ScannerTest_AllThePushbacks_Test_TestBody_Struct {
        src: c"<!x".as_ptr(),
        tokens: [Token::kLessThan, Token::kNot, Token::kIdentifier, Token::kEos, Token::kTemplateSpan],
    },
    ScannerTest_AllThePushbacks_Test_TestBody_Struct {
        src: c"<!-x".as_ptr(),
        tokens: [Token::kLessThan, Token::kNot, Token::kSub, Token::kIdentifier, Token::kEos],
    },
    ScannerTest_AllThePushbacks_Test_TestBody_Struct {
        src: c"<!-- xx -->\nx".as_ptr(),
        tokens: [Token::kIdentifier, Token::kEos, Token::kTemplateSpan, Token::kTemplateSpan, Token::kTemplateSpan],
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test {
    pub base: ScannerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test),
    pub delete: unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test),
    pub SetUp: unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test),
    pub TearDown: unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test),
    pub TestBody: unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test),
    pub Setup:
        unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_vtable {
        destroy: ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test::dtor,
        delete: |p0| unsafe {
            ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScannerTest::ctor(this as *mut ScannerTest);
        *(this as *mut *const rt::Table) =
            &raw const ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut tokens = vector_JsType::new();
        let _tokens = rt::guard(&raw mut tokens);
        {
            let mut scanner = rt::room!(ScannerTest_ScannerTestHelper);
            ScannerTest::make_scanner(
                &raw mut scanner,
                this as *mut ScannerTest,
                ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_TestBody_src.p() as *const i8,
            );
            let _scanner = rt::guard(&raw mut scanner);
            loop {
                vector_JsType::__Cr_push_back_T_780bf(
                    &raw mut tokens,
                    Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner)),
                );
                if Scanner::current_token(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner)) == Token::kEos {
                    break;
                }
            }
        }
        let mut scanner = rt::room!(ScannerTest_ScannerTestHelper);
        ScannerTest::make_scanner(
            &raw mut scanner,
            this as *mut ScannerTest,
            ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_TestBody_src.p() as *const i8,
        );
        let _scanner_2 = rt::guard(&raw mut scanner);
        let mut bookmark = Scanner_BookmarkScope::new(ScannerTest_ScannerTestHelper::get(&raw const scanner));
        Scanner_BookmarkScope::Set(
            &raw mut bookmark,
            (*Scanner::peek_location(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))).beg_pos as usize,
        );
        Scanner_BookmarkScope::Apply(&raw mut bookmark);
        let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
            Token::Name(*vector_JsType::op_index(&raw mut tokens, 0)),
            Token::Name(Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
        );
        rt::check!(_cmp, V8_Fatal, c"Token::Name(tokens[0]) == Token::Name(scanner->Next())");
        let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
            Token::Name(*vector_JsType::op_index(&raw mut tokens, 1)),
            Token::Name(Scanner::peek(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
        );
        rt::check!(_cmp, V8_Fatal, c"Token::Name(tokens[1]) == Token::Name(scanner->peek())");
        let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
            Token::Name(*vector_JsType::op_index(&raw mut tokens, 2)),
            Token::Name(Scanner::PeekAhead(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
        );
        rt::check!(_cmp, V8_Fatal, c"Token::Name(tokens[2]) == Token::Name(scanner->PeekAhead())");
        let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
            Token::Name(*vector_JsType::op_index(&raw mut tokens, 3)),
            Token::Name(Scanner::PeekAheadAhead(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
        );
        rt::check!(_cmp, V8_Fatal, c"Token::Name(tokens[3]) == Token::Name(scanner->PeekAheadAhead())");
    }
}

pub static ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_test_info_() {
    *ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9b19_09b19);
        string::ctor_0(t_1.p(), c"ScannerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeekAheadAheadAwaitUsingDeclaration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScannerTest(),
            SuiteApiResolver::<ScannerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<ScannerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                156,
            ),
            __Cr_unique_ptr_9b19_09b19::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test>>(
                    TestFactoryImpl::<ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test>::internal_new_79c88(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScannerTest::dtor(this as *mut ScannerTest); }
}

pub static ScannerTest_PeekAheadAheadAwaitUsingDeclaration_Test_TestBody_src: rt::Const<[i8; 19]> =
    rt::Const::new(rt::chars(b"await using a = 2;"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_PeekAheadAheadAwaitExpression_Test {
    pub base: ScannerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerTest_PeekAheadAheadAwaitExpression_Test_vtable {
    pub destroy: unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitExpression_Test),
    pub delete: unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitExpression_Test),
    pub SetUp: unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitExpression_Test),
    pub TearDown: unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitExpression_Test),
    pub TestBody: unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitExpression_Test),
    pub Setup:
        unsafe fn(*mut ScannerTest_PeekAheadAheadAwaitExpression_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScannerTest_PeekAheadAheadAwaitExpression_Test_VTABLE: rt::Const<(
    rt::VTable<ScannerTest_PeekAheadAheadAwaitExpression_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScannerTest_PeekAheadAheadAwaitExpression_Test_vtable {
        destroy: ScannerTest_PeekAheadAheadAwaitExpression_Test::dtor,
        delete: |p0| unsafe {
            ScannerTest_PeekAheadAheadAwaitExpression_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScannerTest_PeekAheadAheadAwaitExpression_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScannerTest_PeekAheadAheadAwaitExpression_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScannerTest::ctor(this as *mut ScannerTest);
        *(this as *mut *const rt::Table) =
            &raw const ScannerTest_PeekAheadAheadAwaitExpression_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut tokens = vector_JsType::new();
        let _tokens = rt::guard(&raw mut tokens);
        {
            let mut scanner = rt::room!(ScannerTest_ScannerTestHelper);
            ScannerTest::make_scanner(
                &raw mut scanner,
                this as *mut ScannerTest,
                ScannerTest_PeekAheadAheadAwaitExpression_Test_TestBody_src.p() as *const i8,
            );
            let _scanner = rt::guard(&raw mut scanner);
            loop {
                vector_JsType::__Cr_push_back_T_780bf(
                    &raw mut tokens,
                    Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner)),
                );
                if Scanner::current_token(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner)) == Token::kEos {
                    break;
                }
            }
        }
        let mut scanner = rt::room!(ScannerTest_ScannerTestHelper);
        ScannerTest::make_scanner(
            &raw mut scanner,
            this as *mut ScannerTest,
            ScannerTest_PeekAheadAheadAwaitExpression_Test_TestBody_src.p() as *const i8,
        );
        let _scanner_2 = rt::guard(&raw mut scanner);
        let mut bookmark = Scanner_BookmarkScope::new(ScannerTest_ScannerTestHelper::get(&raw const scanner));
        Scanner_BookmarkScope::Set(
            &raw mut bookmark,
            (*Scanner::peek_location(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))).beg_pos as usize,
        );
        Scanner_BookmarkScope::Apply(&raw mut bookmark);
        let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
            Token::Name(*vector_JsType::op_index(&raw mut tokens, 0)),
            Token::Name(Scanner::Next(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
        );
        rt::check!(_cmp, V8_Fatal, c"Token::Name(tokens[0]) == Token::Name(scanner->Next())");
        let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
            Token::Name(*vector_JsType::op_index(&raw mut tokens, 1)),
            Token::Name(Scanner::peek(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
        );
        rt::check!(_cmp, V8_Fatal, c"Token::Name(tokens[1]) == Token::Name(scanner->peek())");
        let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
            Token::Name(*vector_JsType::op_index(&raw mut tokens, 2)),
            Token::Name(Scanner::PeekAhead(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
        );
        rt::check!(_cmp, V8_Fatal, c"Token::Name(tokens[2]) == Token::Name(scanner->PeekAhead())");
        let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
            Token::Name(*vector_JsType::op_index(&raw mut tokens, 3)),
            Token::Name(Scanner::PeekAheadAhead(ScannerTest_ScannerTestHelper::op_arrow(&raw const scanner))),
        );
        rt::check!(_cmp, V8_Fatal, c"Token::Name(tokens[3]) == Token::Name(scanner->PeekAheadAhead())");
    }
}

pub static ScannerTest_PeekAheadAheadAwaitExpression_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScannerTest_PeekAheadAheadAwaitExpression_Test_test_info_() {
    *ScannerTest_PeekAheadAheadAwaitExpression_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75e3);
        string::ctor_0(t_1.p(), c"ScannerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PeekAheadAheadAwaitExpression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScannerTest(),
            SuiteApiResolver::<ScannerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ScannerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/scanner-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_75e3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScannerTest_PeekAheadAheadAwaitExpression_Test>>(
                    TestFactoryImpl::<ScannerTest_PeekAheadAheadAwaitExpression_Test>::internal_new_de65c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScannerTest_PeekAheadAheadAwaitExpression_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScannerTest::dtor(this as *mut ScannerTest); }
}

pub static ScannerTest_PeekAheadAheadAwaitExpression_Test_TestBody_src: rt::Const<[i8; 17]> =
    rt::Const::new(rt::chars(b"await using + 5;"));

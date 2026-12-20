// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/earley-parser-unittest.cc

use crate::lib::ctype::{isdigit, isspace};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrEarleyParserSimpleArithmeticTest, allocator, make_unique};
use crate::lib::optional::{OptionalMoveBaseParseResult, optional_2};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorSymbolPtrAllocator;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::torque::earley_parser::{Grammar, ParseResult, ParseResultIterator, Rule, Symbol, default_action};
use crate::src::torque::source_positions::{CurrentSourceFile, SourceFileMap, SourceId};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::libc__::src::src::string::{stoi, to_string};

pub unsafe fn make_binop_minus(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    let mut a = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut a, child_results);
    let _a = rt::guard(&raw mut a);
    let mut b = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut b, child_results);
    let _b = rt::guard(&raw mut b);
    *ret = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, ParseResult);
        to_string(
            t.p(),
            minus(
                stoi(&raw const a, std::ptr::null_mut::<usize>(), 10),
                stoi(&raw const b, std::ptr::null_mut::<usize>(), 10),
            ),
        );
        *t_2.p() = ParseResult::new_3::<basic_string<i8>>(t.live());
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(t_2.live())
    };
}

pub unsafe fn make_binop_mul(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    let mut a = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut a, child_results);
    let _a = rt::guard(&raw mut a);
    let mut b = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut b, child_results);
    let _b = rt::guard(&raw mut b);
    *ret = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, ParseResult);
        to_string(
            t.p(),
            mul(
                stoi(&raw const a, std::ptr::null_mut::<usize>(), 10),
                stoi(&raw const b, std::ptr::null_mut::<usize>(), 10),
            ),
        );
        *t_2.p() = ParseResult::new_3::<basic_string<i8>>(t.live());
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(t_2.live())
    };
}

pub unsafe fn make_binop_plus(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    let mut a = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut a, child_results);
    let _a = rt::guard(&raw mut a);
    let mut b = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut b, child_results);
    let _b = rt::guard(&raw mut b);
    *ret = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, ParseResult);
        to_string(
            t.p(),
            plus(
                stoi(&raw const a, std::ptr::null_mut::<usize>(), 10),
                stoi(&raw const b, std::ptr::null_mut::<usize>(), 10),
            ),
        );
        *t_2.p() = ParseResult::new_3::<basic_string<i8>>(t.live());
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(t_2.live())
    };
}

pub unsafe fn plus(a: i32, b: i32) -> i32 { a.wrapping_add(b) }

pub unsafe fn minus(a: i32, b: i32) -> i32 { a.wrapping_sub(b) }

pub unsafe fn mul(a: i32, b: i32) -> i32 { a.wrapping_mul(b) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleArithmeticGrammar {
    pub base: Grammar,
    pub integer: Symbol,
    pub atomic_expression: Symbol,
    pub mul_expression: Symbol,
    pub sum_expression: Symbol,
}

impl SimpleArithmeticGrammar {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Symbol::destroy(&raw mut (*this).sum_expression);
        Symbol::destroy(&raw mut (*this).mul_expression);
        Symbol::destroy(&raw mut (*this).atomic_expression);
        Symbol::destroy(&raw mut (*this).integer);
        Grammar::destroy(this as *mut Grammar);
    }

    #[inline]
    pub unsafe fn match_whitespace(pos: *mut *const i8) -> bool {
        while Grammar::match_char(Some(isspace), pos) {}
        true
    }

    #[inline]
    pub unsafe fn match_integer(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        Grammar::match_string(c"-".as_ptr(), &raw mut current);
        if Grammar::match_char(Some(isdigit), &raw mut current) {
            while Grammar::match_char(Some(isdigit), &raw mut current) {}
            *pos = current;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Grammar::construct(this as *mut Grammar, &raw mut (*this).sum_expression);
        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            VectorSymbolPtrAllocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<*mut Symbol> {
                    __begin: {
                        t = [Grammar::pattern(this as *mut Grammar, Some(Self::match_integer))];
                        &raw const t
                    } as *const *mut Symbol,
                    __size: 1,
                },
            );
            *t_3.p() = [Rule::new(t_2.live(), Some(Grammar::yield_matched_input))];
            Symbol::construct(
                &raw mut (*this).integer,
                initializer_list::<Rule> { __begin: t_3.live() as *const [Rule; 1] as *const Rule, __size: 1 },
            );
        }
        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            VectorSymbolPtrAllocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<*mut Symbol> {
                    __begin: {
                        t = [&raw mut (*this).integer];
                        &raw const t
                    } as *const *mut Symbol,
                    __size: 1,
                },
            );
            *t_7.p() = [
                Rule::new(t_2.live(), Some(default_action)),
                Rule::new(
                    {
                        VectorSymbolPtrAllocator::construct_from_initializer_list(
                            t_5.p(),
                            initializer_list::<*mut Symbol> {
                                __begin: {
                                    <basic_string<i8>>::construct_with_s(
                                        t_3.p(),
                                        c"(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_6 = [
                                        Grammar::token(this as *mut Grammar, t_3.live()),
                                        &raw mut (*this).sum_expression,
                                        Grammar::token(this as *mut Grammar, {
                                            <basic_string<i8>>::construct_with_s(
                                                t_4.p(),
                                                c")".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_4.live()
                                        }),
                                    ];
                                    &raw const t_6
                                } as *const *mut Symbol,
                                __size: 3,
                            },
                        );
                        t_5.live()
                    },
                    Some(default_action),
                ),
            ];
            Symbol::construct(
                &raw mut (*this).atomic_expression,
                initializer_list::<Rule> { __begin: t_7.live() as *const [Rule; 2] as *const Rule, __size: 2 },
            );
        }
        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 2]);
            VectorSymbolPtrAllocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<*mut Symbol> {
                    __begin: {
                        t = [&raw mut (*this).atomic_expression];
                        &raw const t
                    } as *const *mut Symbol,
                    __size: 1,
                },
            );
            *t_6.p() = [
                Rule::new(t_2.live(), Some(default_action)),
                Rule::new(
                    {
                        VectorSymbolPtrAllocator::construct_from_initializer_list(
                            t_5.p(),
                            initializer_list::<*mut Symbol> {
                                __begin: {
                                    <basic_string<i8>>::construct_with_s(
                                        t_3.p(),
                                        c"*".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4 = [
                                        &raw mut (*this).mul_expression,
                                        Grammar::token(this as *mut Grammar, t_3.live()),
                                        &raw mut (*this).atomic_expression,
                                    ];
                                    &raw const t_4
                                } as *const *mut Symbol,
                                __size: 3,
                            },
                        );
                        t_5.live()
                    },
                    Some(make_binop_mul),
                ),
            ];
            Symbol::construct(
                &raw mut (*this).mul_expression,
                initializer_list::<Rule> { __begin: t_6.live() as *const [Rule; 2] as *const Rule, __size: 2 },
            );
        }
        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, basic_string<i8>);
            let mut t_7 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_8, VectorSymbolPtrAllocator);
            rt::temp!(t_9, [Rule; 3]);
            VectorSymbolPtrAllocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<*mut Symbol> {
                    __begin: {
                        t = [&raw mut (*this).mul_expression];
                        &raw const t
                    } as *const *mut Symbol,
                    __size: 1,
                },
            );
            *t_9.p() = [
                Rule::new(t_2.live(), Some(default_action)),
                Rule::new(
                    {
                        VectorSymbolPtrAllocator::construct_from_initializer_list(
                            t_5.p(),
                            initializer_list::<*mut Symbol> {
                                __begin: {
                                    <basic_string<i8>>::construct_with_s(
                                        t_3.p(),
                                        c"+".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4 = [
                                        &raw mut (*this).sum_expression,
                                        Grammar::token(this as *mut Grammar, t_3.live()),
                                        &raw mut (*this).mul_expression,
                                    ];
                                    &raw const t_4
                                } as *const *mut Symbol,
                                __size: 3,
                            },
                        );
                        t_5.live()
                    },
                    Some(make_binop_plus),
                ),
                Rule::new(
                    {
                        VectorSymbolPtrAllocator::construct_from_initializer_list(
                            t_8.p(),
                            initializer_list::<*mut Symbol> {
                                __begin: {
                                    <basic_string<i8>>::construct_with_s(
                                        t_6.p(),
                                        c"-".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_7 = [
                                        &raw mut (*this).sum_expression,
                                        Grammar::token(this as *mut Grammar, t_6.live()),
                                        &raw mut (*this).mul_expression,
                                    ];
                                    &raw const t_7
                                } as *const *mut Symbol,
                                __size: 3,
                            },
                        );
                        t_8.live()
                    },
                    Some(make_binop_minus),
                ),
            ];
            Symbol::construct(
                &raw mut (*this).sum_expression,
                initializer_list::<Rule> { __begin: t_9.live() as *const [Rule; 3] as *const Rule, __size: 3 },
            );
        }
        Grammar::set_whitespace(this as *mut Grammar, Some(Self::match_whitespace));
    }
}

impl rt::Destroy for SimpleArithmeticGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleArithmeticGrammar) { SimpleArithmeticGrammar::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarleyParserSimpleArithmeticTest {
    pub base: Test,
}

impl EarleyParserSimpleArithmeticTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(grammar = SimpleArithmeticGrammar::construct());
        rt::object!(
            source_file_map = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_i8(
                rt::EMPTY.as_ptr() as *const [i8; 1]
            )
        );
        rt::local!(current_source_file, ContextualVariableScope<CurrentSourceFile, SourceId>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dummy_filename".as_ptr(), rt::zeroed!(allocator<i8>));
            ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_6(
                current_source_file,
                SourceFileMap::add_source(t.live()),
            );
        }
        let _current_source_file = rt::guard(current_source_file);
        rt::local!(result1, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, optional_2<ParseResult, OptionalMoveBaseParseResult>);
            Grammar::parse(t_2.p(), grammar as *mut Grammar, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"-5 - 5 + (3 + 5) * 2".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
            <basic_string<i8>>::construct_copy(
                result1,
                ParseResult::cast::<basic_string<i8>>(
                    optional_2::<ParseResult, OptionalMoveBaseParseResult>::arrow_mut_2(t_2.live()),
                ),
            );
        }
        let _result1 = rt::guard(result1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 2], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"6\"".as_ptr(),
                c"result1".as_ptr(),
                rt::literal(b"6\0"),
                result1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        rt::local!(result2, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, optional_2<ParseResult, OptionalMoveBaseParseResult>);
            Grammar::parse(t_2.p(), grammar as *mut Grammar, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"((-1 + (1) * 2 + 3 - 4 * 5 + -6 * 7))".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
            <basic_string<i8>>::construct_copy(
                result2,
                ParseResult::cast::<basic_string<i8>>(
                    optional_2::<ParseResult, OptionalMoveBaseParseResult>::arrow_mut_2(t_2.live()),
                ),
            );
        }
        let _result2 = rt::guard(result2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 4], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"-58\"".as_ptr(),
                c"result2".as_ptr(),
                rt::literal(b"-58\0"),
                result2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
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
        rt::temp!(t_4, UniquePtrEarleyParserSimpleArithmeticTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EarleyParser".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleArithmetic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrEarleyParserSimpleArithmeticTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EarleyParserSimpleArithmeticTest>>(
                    TestFactoryImplVtable::<EarleyParserSimpleArithmeticTest>::new_earley_parser_simple_arithmetic_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EarleyParserSimpleArithmeticTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const EARLEY_PARSER_SIMPLE_ARITHMETIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarleyParserSimpleArithmeticTestVtable {
    pub destroy: unsafe fn(*mut EarleyParserSimpleArithmeticTest),
    pub delete: unsafe fn(*mut EarleyParserSimpleArithmeticTest),
    pub set_up: unsafe fn(*mut EarleyParserSimpleArithmeticTest),
    pub tear_down: unsafe fn(*mut EarleyParserSimpleArithmeticTest),
    pub test_body: unsafe fn(*mut EarleyParserSimpleArithmeticTest),
    pub setup: unsafe fn(*mut EarleyParserSimpleArithmeticTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EARLEY_PARSER_SIMPLE_ARITHMETIC_TEST_VTABLE: rt::Const<(
    rt::VTable<EarleyParserSimpleArithmeticTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EarleyParserSimpleArithmeticTestVtable {
        destroy: EarleyParserSimpleArithmeticTest::destroy,
        delete: |p0| unsafe {
            EarleyParserSimpleArithmeticTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EarleyParserSimpleArithmeticTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

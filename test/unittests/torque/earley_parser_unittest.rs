// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/earley-parser-unittest.cc

use crate::lib::ctype::{isdigit, isspace};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrEarleyParserSimpleArithmeticTest, allocator, make_unique};
use crate::lib::optional::OptionalParseResult;
use crate::lib::string::string;
use crate::lib::vector::vector;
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::libc__::src::src::string::{stoi, to_string};

pub unsafe fn make_binop_minus(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    let mut a = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut a, child_results);
    let _a = rt::guard(&raw mut a);
    let mut b = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut b, child_results);
    let _b = rt::guard(&raw mut b);
    *ret = {
        rt::temp!(t, string);
        rt::temp!(t_2, ParseResult);
        to_string(
            t.p(),
            minus(
                stoi(&raw const a, std::ptr::null_mut::<usize>(), 10),
                stoi(&raw const b, std::ptr::null_mut::<usize>(), 10),
            ),
        );
        *t_2.p() = ParseResult::new::<string>(t.live());
        OptionalParseResult::from_v(t_2.live())
    };
}

pub unsafe fn make_binop_mul(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    let mut a = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut a, child_results);
    let _a = rt::guard(&raw mut a);
    let mut b = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut b, child_results);
    let _b = rt::guard(&raw mut b);
    *ret = {
        rt::temp!(t, string);
        rt::temp!(t_2, ParseResult);
        to_string(
            t.p(),
            mul(
                stoi(&raw const a, std::ptr::null_mut::<usize>(), 10),
                stoi(&raw const b, std::ptr::null_mut::<usize>(), 10),
            ),
        );
        *t_2.p() = ParseResult::new::<string>(t.live());
        OptionalParseResult::from_v(t_2.live())
    };
}

pub unsafe fn make_binop_plus(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    let mut a = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut a, child_results);
    let _a = rt::guard(&raw mut a);
    let mut b = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut b, child_results);
    let _b = rt::guard(&raw mut b);
    *ret = {
        rt::temp!(t, string);
        rt::temp!(t_2, ParseResult);
        to_string(
            t.p(),
            plus(
                stoi(&raw const a, std::ptr::null_mut::<usize>(), 10),
                stoi(&raw const b, std::ptr::null_mut::<usize>(), 10),
            ),
        );
        *t_2.p() = ParseResult::new::<string>(t.live());
        OptionalParseResult::from_v(t_2.live())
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
        Symbol::construct(
            &raw mut (*this).integer,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list(
                        initializer_list::of(&[Grammar::pattern(this as *mut Grammar, Some(Self::match_integer))]),
                    ))
                    .0,
                    Some(Grammar::yield_matched_input),
                )])
                .0,
            ),
        );
        Symbol::construct(
            &raw mut (*this).atomic_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list(
                            initializer_list::of(&[&raw mut (*this).integer]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list(
                            initializer_list::of(&[
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).sum_expression,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                ])
                .0,
            ),
        );
        Symbol::construct(
            &raw mut (*this).mul_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list(
                            initializer_list::of(&[&raw mut (*this).atomic_expression]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list(
                            initializer_list::of(&[
                                &raw mut (*this).mul_expression,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"*".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).atomic_expression,
                            ]),
                        ))
                        .0,
                        Some(make_binop_mul),
                    ),
                ])
                .0,
            ),
        );
        Symbol::construct(
            &raw mut (*this).sum_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list(
                            initializer_list::of(&[&raw mut (*this).mul_expression]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list(
                            initializer_list::of(&[
                                &raw mut (*this).sum_expression,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"+".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).mul_expression,
                            ]),
                        ))
                        .0,
                        Some(make_binop_plus),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list(
                            initializer_list::of(&[
                                &raw mut (*this).sum_expression,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"-".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).mul_expression,
                            ]),
                        ))
                        .0,
                        Some(make_binop_minus),
                    ),
                ])
                .0,
            ),
        );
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
            source_file_map = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(
                rt::EMPTY.as_ptr() as *const [i8; 1]
            )
        );
        rt::object!(
            current_source_file =
                ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_5(SourceFileMap::add_source(
                    &mut rt::scoped(string::with_s(c"dummy_filename".as_ptr(), rt::zeroed!(allocator<i8>))).0
                ))
        );
        rt::scoped!(
            string,
            result1 = {
                rt::temp!(t, string);
                rt::temp!(t_2, OptionalParseResult);
                Grammar::parse(t_2.p(), grammar as *mut Grammar, {
                    *t.p() = string::with_s(c"-5 - 5 + (3 + 5) * 2".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                string::new_copy(ParseResult::cast::<string>(OptionalParseResult::arrow_mut_2(t_2.live())))
            }
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 2], string>(
                &raw mut gtest_ar,
                c"\"6\"".as_ptr(),
                c"result1".as_ptr(),
                rt::literal(b"6\0"),
                &raw const result1,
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
        rt::scoped!(
            string,
            result2 = {
                rt::temp!(t, string);
                rt::temp!(t_2, OptionalParseResult);
                Grammar::parse(t_2.p(), grammar as *mut Grammar, {
                    *t.p() =
                        string::with_s(c"((-1 + (1) * 2 + 3 - 4 * 5 + -6 * 7))".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                string::new_copy(ParseResult::cast::<string>(OptionalParseResult::arrow_mut_2(t_2.live())))
            }
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 4], string>(
                &raw mut gtest_ar,
                c"\"-58\"".as_ptr(),
                c"result2".as_ptr(),
                rt::literal(b"-58\0"),
                &raw const result2,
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"EarleyParser".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SimpleArithmetic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                72,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrEarleyParserSimpleArithmeticTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<EarleyParserSimpleArithmeticTest>,
                    UniquePtrEarleyParserSimpleArithmeticTest,
                >(
                    TestFactoryImpl::<EarleyParserSimpleArithmeticTest>::new_earley_parser_simple_arithmetic_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl EarleyParserSimpleArithmeticTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(EARLEY_PARSER_SIMPLE_ARITHMETIC_TEST_VTABLE);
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

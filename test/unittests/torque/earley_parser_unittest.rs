// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/earley-parser-unittest.cc

use std::ptr;
use crate::lib::ctype::{isdigit, isspace};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrEarleyParserSimpleArithmeticTest, allocator, make_unique};
use crate::lib::optional::OptionalParseResult;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::torque::earley_parser::{Grammar, ParseResult, ParseResultIterator, Rule, Symbol, default_action_plain};
use crate::src::torque::source_positions::{CurrentSourceFile, SourceFileMap, SourceId};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::libc__::src::src::string::{stoi, to_string};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn make_binop_plain_minus(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_binop_minus(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_binop_minus(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    rt::object!(string, mut a = child_results.next_as_2::<string>());
    rt::object!(string, mut b = child_results.next_as_2::<string>());
    *ret.m() = {
        rt::temp!(t, string);
        to_string(t.p().raw(), minus(stoi(a.p().raw(), ptr::null_mut(), 10), stoi(b.p().raw(), ptr::null_mut(), 10)));
        rt::scoped!(ParseResult, t_2 = ParseResult::new_2::<string>(t.live()));
        OptionalParseResult::from_value(t_2.p())
    };
}

pub unsafe fn make_binop_plain_mul(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_binop_mul(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_binop_mul(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    rt::object!(string, mut a = child_results.next_as_2::<string>());
    rt::object!(string, mut b = child_results.next_as_2::<string>());
    *ret.m() = {
        rt::temp!(t, string);
        to_string(t.p().raw(), mul(stoi(a.p().raw(), ptr::null_mut(), 10), stoi(b.p().raw(), ptr::null_mut(), 10)));
        rt::scoped!(ParseResult, t_2 = ParseResult::new_2::<string>(t.live()));
        OptionalParseResult::from_value(t_2.p())
    };
}

pub unsafe fn make_binop_plain_plus(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_binop_plus(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_binop_plus(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    rt::object!(string, mut a = child_results.next_as_2::<string>());
    rt::object!(string, mut b = child_results.next_as_2::<string>());
    *ret.m() = {
        rt::temp!(t, string);
        to_string(t.p().raw(), plus(stoi(a.p().raw(), ptr::null_mut(), 10), stoi(b.p().raw(), ptr::null_mut(), 10)));
        rt::scoped!(ParseResult, t_2 = ParseResult::new_2::<string>(t.live()));
        OptionalParseResult::from_value(t_2.p())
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

rt::derives!(SimpleArithmeticGrammar, base: Grammar);

impl SimpleArithmeticGrammar {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.sum_expression.destroy();
        self.mul_expression.destroy();
        self.atomic_expression.destroy();
        self.integer.destroy();
        Grammar::destroy(self);
    }

    #[inline]
    pub unsafe fn match_whitespace(pos: Ptr<Ptr<i8>>) -> bool {
        while Grammar::match_char(Some(isspace), pos) {}
        true
    }

    pub unsafe fn match_whitespace_plain(p0: *mut Ptr<i8>) -> bool { Self::match_whitespace(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn match_integer(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        Grammar::match_string(c"-".p(), current.p());
        if Grammar::match_char(Some(isdigit), current.p()) {
            while Grammar::match_char(Some(isdigit), current.p()) {}
            *pos.m() = current;
            return true;
        }
        false
    }

    pub unsafe fn match_integer_plain(p0: *mut Ptr<i8>) -> bool { Self::match_integer(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn construct(&self) {
        Grammar::construct(self, self.sum_expression.p());
        self.integer.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        self.pattern(Some(Self::match_integer_plain))
                    ])))
                    .0,
                ),
                Some(Grammar::yield_matched_input_plain),
            )])
            .0,
        ));
        self.atomic_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[self.integer.p()]))).0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"(".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.sum_expression.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c")".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ])))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
            ])
            .0,
        ));
        self.mul_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[self
                            .atomic_expression
                            .p()])))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            self.mul_expression.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"*".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.atomic_expression.p(),
                        ])))
                        .0,
                    ),
                    Some(make_binop_plain_mul),
                ),
            ])
            .0,
        ));
        self.sum_expression.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[self
                            .mul_expression
                            .p()])))
                        .0,
                    ),
                    Some(default_action_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            self.sum_expression.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"+".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.mul_expression.p(),
                        ])))
                        .0,
                    ),
                    Some(make_binop_plain_plus),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            self.sum_expression.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"-".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.mul_expression.p(),
                        ])))
                        .0,
                    ),
                    Some(make_binop_plain_minus),
                ),
            ])
            .0,
        ));
        self.set_whitespace(Some(Self::match_whitespace_plain));
    }
}

impl rt::Destroy for SimpleArithmeticGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleArithmeticGrammar) { SimpleArithmeticGrammar::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarleyParserSimpleArithmeticTest {
    pub base: Test,
}

rt::derives!(EarleyParserSimpleArithmeticTest, base: Test);

impl EarleyParserSimpleArithmeticTest {
    pub unsafe fn test_body(&self) {
        rt::object!(grammar = SimpleArithmeticGrammar::construct());
        rt::object!(
            source_file_map = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(Ptr::new(
                rt::EMPTY.as_ptr() as *mut [i8; 1]
            ))
        );
        rt::object!(
            current_source_file =
                ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_3(SourceFileMap::add_source(
                    Ptr::to(&mut rt::scoped(string::with_value(c"dummy_filename".p(), rt::zeroed!(allocator<i8>))).0)
                ))
        );
        rt::scoped!(
            string,
            result1 = {
                rt::scoped!(string, t = string::with_value(c"-5 - 5 + (3 + 5) * 2".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(OptionalParseResult, t_2 = grammar.parse(t.p()));
                string::new_copy((*t_2.arrow_mut_2()).cast::<string>())
            }
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 2], string, ()>(c"\"6\"".p(), c"result1".p(), Ptr::new(rt::literal(b"6\0")), result1.p()));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/torque/earley-parser-unittest.cc".p(),
                            79,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        rt::scoped!(
            string,
            result2 = {
                rt::scoped!(
                    string,
                    t = string::with_value(c"((-1 + (1) * 2 + 3 - 4 * 5 + -6 * 7))".p(), rt::zeroed!(allocator<i8>))
                );
                rt::object!(OptionalParseResult, t_2 = grammar.parse(t.p()));
                string::new_copy((*t_2.arrow_mut_2()).cast::<string>())
            }
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 4], string, ()>(c"\"-58\"".p(), c"result2".p(), Ptr::new(rt::literal(b"-58\0")), result2.p()));
        if !gtest_ar.to_bool() {
            {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/earley-parser-unittest.cc".p(),
                        82,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
            return;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"EarleyParser".p(), rt::zeroed!(allocator<i8>))).0),
            c"SimpleArithmetic".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/earley-parser-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    72,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/earley-parser-unittest.cc".p(),
                72,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/earley-parser-unittest.cc".p(),
                72,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrEarleyParserSimpleArithmeticTest>(
                    TestFactoryImpl::<EarleyParserSimpleArithmeticTest>::new_earley_parser_simple_arithmetic_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl EarleyParserSimpleArithmeticTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(EARLEY_PARSER_SIMPLE_ARITHMETIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: EarleyParserSimpleArithmeticTestVtable {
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

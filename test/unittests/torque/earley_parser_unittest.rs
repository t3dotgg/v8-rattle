// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/earley-parser-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_8bbc};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ParseResult_0};
use crate::lib::__vector::vector::vector_Symbol_ptr;
use crate::lib::ctype::{isdigit, isspace};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::contextual::ContextualVariable_Scope;
use crate::src::torque::earley_parser::{DefaultAction, Grammar, ParseResult, ParseResultIterator, Rule, Symbol};
use crate::src::torque::source_positions::{CurrentSourceFile, SourceFileMap, SourceId};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};
use crate::third_party::libc__::src::src::string::{stoi, to_string_i32};

pub unsafe fn MakeBinop_minus(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    let mut a = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut a, child_results);
    let _a = rt::guard(&raw mut a);
    let mut b = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut b, child_results);
    let _b = rt::guard(&raw mut b);
    *ret = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, ParseResult);
        to_string_i32(
            t_1.p(),
            minus(
                stoi(&raw const a, std::ptr::null_mut::<usize>(), 10),
                stoi(&raw const b, std::ptr::null_mut::<usize>(), 10),
            ),
        );
        *t_2.p() = ParseResult::new_string(t_1.live());
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(t_2.live())
    };
}

pub unsafe fn MakeBinop_mul(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    let mut a = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut a, child_results);
    let _a = rt::guard(&raw mut a);
    let mut b = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut b, child_results);
    let _b = rt::guard(&raw mut b);
    *ret = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, ParseResult);
        to_string_i32(
            t_1.p(),
            mul(
                stoi(&raw const a, std::ptr::null_mut::<usize>(), 10),
                stoi(&raw const b, std::ptr::null_mut::<usize>(), 10),
            ),
        );
        *t_2.p() = ParseResult::new_string(t_1.live());
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(t_2.live())
    };
}

pub unsafe fn MakeBinop_plus(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    // Ideally, we would want to use int as a result type here instead of
    // std::string. This is possible, but requires adding int to the list of
    // supported ParseResult types in torque-parser.cc. To avoid changing that
    // code, we use std::string here, which is already used in the Torque parser.
    let mut a = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut a, child_results);
    let _a = rt::guard(&raw mut a);
    let mut b = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut b, child_results);
    let _b = rt::guard(&raw mut b);
    *ret = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, ParseResult);
        to_string_i32(
            t_1.p(),
            plus(
                stoi(&raw const a, std::ptr::null_mut::<usize>(), 10),
                stoi(&raw const b, std::ptr::null_mut::<usize>(), 10),
            ),
        );
        *t_2.p() = ParseResult::new_string(t_1.live());
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(t_2.live())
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

impl rt::Destroy for SimpleArithmeticGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleArithmeticGrammar) { SimpleArithmeticGrammar::dtor(this) }
}

impl SimpleArithmeticGrammar {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Symbol::dtor(&raw mut (*this).sum_expression);
        Symbol::dtor(&raw mut (*this).mul_expression);
        Symbol::dtor(&raw mut (*this).atomic_expression);
        Symbol::dtor(&raw mut (*this).integer);
        Grammar::dtor(this as *mut Grammar);
    }

    #[inline]
    pub unsafe fn MatchWhitespace(pos: *mut *const i8) -> bool {
        while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isspace), pos) {}
        true
    }

    #[inline]
    pub unsafe fn MatchInteger(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        Grammar::MatchString(c"-".as_ptr(), &raw mut current);
        if Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current) {
            while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current) {}
            *pos = current;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Grammar::ctor(this as *mut Grammar, &raw mut (*this).sum_expression);
        {
            let mut t_2 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            rt::temp!(t_3, [Rule; 1]);
            vector_Symbol_ptr::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Symbol> {
                    __begin_: {
                        t_2 = [Grammar::Pattern(this as *mut Grammar, Some(Self::MatchInteger))];
                        &raw const t_2
                    } as *const *mut Symbol,
                    __size_: 1,
                },
            );
            *t_3.p() = [Rule::new(t_1.live(), Some(Grammar::YieldMatchedInput))];
            Symbol::ctor(
                &raw mut (*this).integer,
                initializer_list::<Rule> { __begin_: t_3.live() as *const [Rule; 1] as *const Rule, __size_: 1 },
            );
        }
        {
            let mut t_8 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, vector_Symbol_ptr);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            let mut t_9 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, vector_Symbol_ptr);
            rt::temp!(t_10, [Rule; 2]);
            vector_Symbol_ptr::__Cr_ctor_T_494ed(
                t_4.p(),
                initializer_list::<*mut Symbol> {
                    __begin_: {
                        t_8 = [&raw mut (*this).integer];
                        &raw const t_8
                    } as *const *mut Symbol,
                    __size_: 1,
                },
            );
            *t_10.p() = [
                Rule::new(t_4.live(), Some(DefaultAction)),
                Rule::new(
                    {
                        vector_Symbol_ptr::__Cr_ctor_T_494ed(
                            t_5.p(),
                            initializer_list::<*mut Symbol> {
                                __begin_: {
                                    <basic_string<i8>>::ctor_0(t_6.p(), c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_9 = [
                                        Grammar::Token(this as *mut Grammar, t_6.live()),
                                        &raw mut (*this).sum_expression,
                                        Grammar::Token(this as *mut Grammar, {
                                            <basic_string<i8>>::ctor_0(
                                                t_7.p(),
                                                c")".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_7.live()
                                        }),
                                    ];
                                    &raw const t_9
                                } as *const *mut Symbol,
                                __size_: 3,
                            },
                        );
                        t_5.live()
                    },
                    Some(DefaultAction),
                ),
            ];
            Symbol::ctor(
                &raw mut (*this).atomic_expression,
                initializer_list::<Rule> { __begin_: t_10.live() as *const [Rule; 2] as *const Rule, __size_: 2 },
            );
        }
        {
            let mut t_14 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_11, vector_Symbol_ptr);
            rt::temp!(t_13, basic_string<i8>);
            let mut t_15 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_12, vector_Symbol_ptr);
            rt::temp!(t_16, [Rule; 2]);
            vector_Symbol_ptr::__Cr_ctor_T_494ed(
                t_11.p(),
                initializer_list::<*mut Symbol> {
                    __begin_: {
                        t_14 = [&raw mut (*this).atomic_expression];
                        &raw const t_14
                    } as *const *mut Symbol,
                    __size_: 1,
                },
            );
            *t_16.p() = [
                Rule::new(t_11.live(), Some(DefaultAction)),
                Rule::new(
                    {
                        vector_Symbol_ptr::__Cr_ctor_T_494ed(
                            t_12.p(),
                            initializer_list::<*mut Symbol> {
                                __begin_: {
                                    <basic_string<i8>>::ctor_0(t_13.p(), c"*".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_15 = [
                                        &raw mut (*this).mul_expression,
                                        Grammar::Token(this as *mut Grammar, t_13.live()),
                                        &raw mut (*this).atomic_expression,
                                    ];
                                    &raw const t_15
                                } as *const *mut Symbol,
                                __size_: 3,
                            },
                        );
                        t_12.live()
                    },
                    Some(MakeBinop_mul),
                ),
            ];
            Symbol::ctor(
                &raw mut (*this).mul_expression,
                initializer_list::<Rule> { __begin_: t_16.live() as *const [Rule; 2] as *const Rule, __size_: 2 },
            );
        }
        {
            let mut t_22 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_17, vector_Symbol_ptr);
            rt::temp!(t_19, basic_string<i8>);
            let mut t_23 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_18, vector_Symbol_ptr);
            rt::temp!(t_21, basic_string<i8>);
            let mut t_24 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_20, vector_Symbol_ptr);
            rt::temp!(t_25, [Rule; 3]);
            vector_Symbol_ptr::__Cr_ctor_T_494ed(
                t_17.p(),
                initializer_list::<*mut Symbol> {
                    __begin_: {
                        t_22 = [&raw mut (*this).mul_expression];
                        &raw const t_22
                    } as *const *mut Symbol,
                    __size_: 1,
                },
            );
            *t_25.p() = [
                Rule::new(t_17.live(), Some(DefaultAction)),
                Rule::new(
                    {
                        vector_Symbol_ptr::__Cr_ctor_T_494ed(
                            t_18.p(),
                            initializer_list::<*mut Symbol> {
                                __begin_: {
                                    <basic_string<i8>>::ctor_0(t_19.p(), c"+".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_23 = [
                                        &raw mut (*this).sum_expression,
                                        Grammar::Token(this as *mut Grammar, t_19.live()),
                                        &raw mut (*this).mul_expression,
                                    ];
                                    &raw const t_23
                                } as *const *mut Symbol,
                                __size_: 3,
                            },
                        );
                        t_18.live()
                    },
                    Some(MakeBinop_plus),
                ),
                Rule::new(
                    {
                        vector_Symbol_ptr::__Cr_ctor_T_494ed(
                            t_20.p(),
                            initializer_list::<*mut Symbol> {
                                __begin_: {
                                    <basic_string<i8>>::ctor_0(t_21.p(), c"-".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_24 = [
                                        &raw mut (*this).sum_expression,
                                        Grammar::Token(this as *mut Grammar, t_21.live()),
                                        &raw mut (*this).mul_expression,
                                    ];
                                    &raw const t_24
                                } as *const *mut Symbol,
                                __size_: 3,
                            },
                        );
                        t_20.live()
                    },
                    Some(MakeBinop_minus),
                ),
            ];
            Symbol::ctor(
                &raw mut (*this).sum_expression,
                initializer_list::<Rule> { __begin_: t_25.live() as *const [Rule; 3] as *const Rule, __size_: 3 },
            );
        }
        Grammar::SetWhitespace(this as *mut Grammar, Some(Self::MatchWhitespace));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarleyParser_SimpleArithmetic_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarleyParser_SimpleArithmetic_Test_vtable {
    pub destroy: unsafe fn(*mut EarleyParser_SimpleArithmetic_Test),
    pub delete: unsafe fn(*mut EarleyParser_SimpleArithmetic_Test),
    pub SetUp: unsafe fn(*mut EarleyParser_SimpleArithmetic_Test),
    pub TearDown: unsafe fn(*mut EarleyParser_SimpleArithmetic_Test),
    pub TestBody: unsafe fn(*mut EarleyParser_SimpleArithmetic_Test),
    pub Setup: unsafe fn(*mut EarleyParser_SimpleArithmetic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EarleyParser_SimpleArithmetic_Test_VTABLE: rt::Const<(
    rt::VTable<EarleyParser_SimpleArithmetic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EarleyParser_SimpleArithmetic_Test_vtable {
        destroy: EarleyParser_SimpleArithmetic_Test::dtor,
        delete: |p0| unsafe {
            EarleyParser_SimpleArithmetic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EarleyParser_SimpleArithmetic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EarleyParser_SimpleArithmetic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const EarleyParser_SimpleArithmetic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(grammar, SimpleArithmeticGrammar);
        SimpleArithmeticGrammar::ctor(grammar);
        let _grammar = rt::guard(grammar);
        rt::local!(source_file_map, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
            source_file_map,
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
        let _source_file_map = rt::guard(source_file_map);
        rt::local!(current_source_file, ContextualVariable_Scope<CurrentSourceFile, SourceId>);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dummy_filename".as_ptr(), rt::zeroed!(allocator<i8>));
            ContextualVariable_Scope::<CurrentSourceFile, SourceId>::ctor_SourceId_ref(
                current_source_file,
                SourceFileMap::AddSource(t_1.live()),
            );
        }
        let _current_source_file = rt::guard(current_source_file);
        rt::local!(result1, basic_string<i8>);
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
            Grammar::Parse(t_2.p(), grammar as *mut Grammar, {
                <basic_string<i8>>::ctor_0(t_3.p(), c"-5 - 5 + (3 + 5) * 2".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            });
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                result1,
                ParseResult::Cast_string(
                    __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_op_arrow_85e75(
                        t_2.live(),
                    ),
                ),
            );
        }
        let _result1 = rt::guard(result1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<2>(
                &raw mut gtest_ar,
                c"\"6\"".as_ptr(),
                c"result1".as_ptr(),
                c"6".as_ptr() as *const [i8; 2],
                result1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        rt::local!(result2, basic_string<i8>);
        {
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
            Grammar::Parse(t_7.p(), grammar as *mut Grammar, {
                <basic_string<i8>>::ctor_0(
                    t_8.p(),
                    c"((-1 + (1) * 2 + 3 - 4 * 5 + -6 * 7))".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_8.live()
            });
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                result2,
                ParseResult::Cast_string(
                    __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_op_arrow_85e75(
                        t_7.live(),
                    ),
                ),
            );
        }
        let _result2 = rt::guard(result2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<4>(
                &raw mut gtest_ar,
                c"\"-58\"".as_ptr(),
                c"result2".as_ptr(),
                c"-58".as_ptr() as *const [i8; 4],
                result2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
    }
}

pub static EarleyParser_SimpleArithmetic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EarleyParser_SimpleArithmetic_Test_test_info_() {
    *EarleyParser_SimpleArithmetic_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8bbc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EarleyParser".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleArithmetic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/earley-parser-unittest.cc".as_ptr(),
                72,
            ),
            unique_ptr_8bbc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EarleyParser_SimpleArithmetic_Test>>(TestFactoryImpl::<
                    EarleyParser_SimpleArithmetic_Test,
                >::internal_new_ac980(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EarleyParser_SimpleArithmetic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

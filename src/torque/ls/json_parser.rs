// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/json-parser.cc, src/torque/ls/json-parser.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_ParseResult_0, __optional_move_base_TorqueMessage_0,
};
use crate::lib::__utility::pair::pair_const_string_JsonValue;
use crate::lib::__vector::vector::{
    JsonArray, __Cr_vector_pair_string_JsonValue_37168, vector_Symbol_ptr, vector_TorqueMessage,
};
use crate::lib::ctype::{isdigit, isspace, isxdigit};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::JsonObject;
use crate::lib::string::basic_string;
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::earley_parser::{
    DefaultAction, Grammar, ParseResult, ParseResultHolderBase_TypeId, ParseResultIterator, Rule, Symbol,
    parse_result_holder_base_type_id,
};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{CurrentSourceFile, SourceFileMap, SourceId};
use crate::src::torque::utils::{StringLiteralUnquote, TorqueAbortCompilation, TorqueMessage, TorqueMessages};
use crate::third_party::libc__::src::src::string::stod;

pub static ParseResultHolder_JsonValue_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kJsonValue);

pub static ParseResultHolder_pair_string_JsonValue_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kJsonMember);

pub static ParseResultHolder_JsonArray_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfJsonValue);

pub static ParseResultHolder_vector_pair_string_JsonValue_id: rt::Const<ParseResultHolderBase_TypeId> =
    rt::Const::new(parse_result_holder_base_type_id::kStdVectorOfJsonMember);

pub unsafe fn MakeBoolLiteral_0(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t_1, JsonValue);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_JsonValue({
                JsonValue::From_bool(t_1.p(), false);
                t_1.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn MakeBoolLiteral_1(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t_1, JsonValue);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_JsonValue({
                JsonValue::From_bool(t_1.p(), true);
                t_1.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn MakeNullLiteral(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(result, JsonValue);
    JsonValue::ctor(result);
    let _result = rt::guard(result);
    (*result).tag = JsonValue::IS_NULL;
    *ret = {
        rt::temp!(t_1, JsonValue);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_JsonValue({
                JsonValue::ctor_JsonValue_ref(t_1.p(), result);
                t_1.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn MakeNumberLiteral(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut number = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut number, child_results);
    let _number = rt::guard(&raw mut number);
    let d: f64 = stod(&raw const number, std::ptr::null_mut::<usize>());
    *ret = {
        rt::temp!(t_1, JsonValue);
        rt::temp!(t_2, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_2.p() = ParseResult::new_JsonValue({
                JsonValue::From(t_1.p(), d);
                t_1.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn MakeStringLiteral(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut literal = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut literal, child_results);
    let _literal = rt::guard(&raw mut literal);
    *ret = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, JsonValue);
        rt::temp!(t_3, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_3.p() = ParseResult::new_JsonValue({
                JsonValue::From_string_ref(t_1.p(), {
                    StringLiteralUnquote(t_2.p(), &raw const literal);
                    t_2.live()
                });
                t_1.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn MakeArray(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut array = rt::room!(JsonArray);
    ParseResultIterator::NextAs_JsonArray(&raw mut array, child_results);
    let _array = rt::guard(&raw mut array);
    *ret = {
        rt::temp!(t_2, JsonArray);
        rt::temp!(t_1, JsonValue);
        rt::temp!(t_3, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_3.p() = ParseResult::new_JsonValue({
                JsonValue::From_JsonArray(t_1.p(), {
                    *t_2.p() = JsonArray::__Cr_new_T_8c437(&raw mut array);
                    t_2.live()
                });
                t_1.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn MakeMember(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(result, pair_const_string_JsonValue);
    pair_const_string_JsonValue::ctor_431e(result);
    let _result = rt::guard(result);
    let mut key = rt::room!(basic_string<i8>);
    ParseResultIterator::NextAs_string(&raw mut key, child_results);
    let _key = rt::guard(&raw mut key);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*result).first, {
            StringLiteralUnquote(t_1.p(), &raw const key);
            t_1.live()
        });
    }
    {
        rt::temp!(t_2, JsonValue);
        JsonValue::op_assign(&raw mut (*result).second, {
            ParseResultIterator::NextAs_JsonValue(t_2.p(), child_results);
            t_2.live()
        });
    }
    *ret = {
        rt::temp!(t_3, pair_const_string_JsonValue);
        rt::temp!(t_4, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_4.p() = ParseResult::new_pair_string_JsonValue({
                pair_const_string_JsonValue::__Cr_ctor_pair_string_JsonValue_ref_eccc6(t_3.p(), result);
                t_3.live()
            });
            t_4.live()
        })
    };
}

pub unsafe fn MakeObject(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    let mut members = rt::room!(__Cr_vector_pair_string_JsonValue_37168);
    ParseResultIterator::NextAs_vector_pair_string_JsonValue(&raw mut members, child_results);
    let _members = rt::guard(&raw mut members);
    rt::local!(object, JsonObject);
    JsonObject::ctor(object);
    let _object = rt::guard(object);
    for member in rt::each(
        __Cr_vector_pair_string_JsonValue_37168::begin(&raw mut members).__i_,
        __Cr_vector_pair_string_JsonValue_37168::end(&raw mut members).__i_,
    ) {
        JsonObject::insert_pair_string_JsonValue_0(object, member);
    }
    *ret = {
        rt::temp!(t_2, JsonObject);
        rt::temp!(t_1, JsonValue);
        rt::temp!(t_3, ParseResult);
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
            *t_3.p() = ParseResult::new_JsonValue({
                JsonValue::From_JsonObject(t_1.p(), {
                    JsonObject::ctor_T(t_2.p(), object);
                    t_2.live()
                });
                t_1.live()
            });
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonGrammar {
    pub base: Grammar,
    pub trueLiteral: Symbol,
    pub falseLiteral: Symbol,
    pub nullLiteral: Symbol,
    pub decimalLiteral: Symbol,
    pub stringLiteral: Symbol,
    pub elementList: *mut Symbol,
    pub array: Symbol,
    pub member: Symbol,
    pub memberList: *mut Symbol,
    pub object: Symbol,
    pub value: Symbol,
    pub file: Symbol,
}

impl rt::Destroy for JsonGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonGrammar) { JsonGrammar::dtor(this) }
}

impl JsonGrammar {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Symbol::dtor(&raw mut (*this).file);
        Symbol::dtor(&raw mut (*this).value);
        Symbol::dtor(&raw mut (*this).object);
        Symbol::dtor(&raw mut (*this).member);
        Symbol::dtor(&raw mut (*this).array);
        Symbol::dtor(&raw mut (*this).stringLiteral);
        Symbol::dtor(&raw mut (*this).decimalLiteral);
        Symbol::dtor(&raw mut (*this).nullLiteral);
        Symbol::dtor(&raw mut (*this).falseLiteral);
        Symbol::dtor(&raw mut (*this).trueLiteral);
        Grammar::dtor(this as *mut Grammar);
    }

    #[inline]
    pub unsafe fn MatchWhitespace(pos: *mut *const i8) -> bool {
        while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isspace), pos) {}
        true
    }

    #[inline]
    pub unsafe fn MatchStringLiteral(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        if Grammar::MatchString(c"\"".as_ptr(), &raw mut current) {
            while (Grammar::MatchString(c"\\".as_ptr(), &raw mut current) && Grammar::MatchAnyChar(&raw mut current))
                || Grammar::torque_MatchChar_fn_i8_ptr_ptr_457e4(
                    JsonGrammar_MatchStringLiteral_Lambda_96::to_fn(&JsonGrammar_MatchStringLiteral_Lambda_96 {
                        _empty: 0,
                    }),
                    &raw mut current,
                )
            {}
            if Grammar::MatchString(c"\"".as_ptr(), &raw mut current) {
                *pos = current;
                return true;
            }
        }
        current = *pos;
        if Grammar::MatchString(c"'".as_ptr(), &raw mut current) {
            while (Grammar::MatchString(c"\\".as_ptr(), &raw mut current) && Grammar::MatchAnyChar(&raw mut current))
                || Grammar::torque_MatchChar_fn_i8_ptr_ptr_457e4(
                    JsonGrammar_MatchStringLiteral_Lambda_107::to_fn(&JsonGrammar_MatchStringLiteral_Lambda_107 {
                        _empty: 0,
                    }),
                    &raw mut current,
                )
            {}
            if Grammar::MatchString(c"'".as_ptr(), &raw mut current) {
                *pos = current;
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonGrammar_MatchStringLiteral_Lambda_96 {
    pub _empty: u8,
}

impl JsonGrammar_MatchStringLiteral_Lambda_96 {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 != b'"' && c as u8 != b'\n' }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonGrammar_MatchStringLiteral_Lambda_107 {
    pub _empty: u8,
}

impl JsonGrammar_MatchStringLiteral_Lambda_107 {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c != 39 && c as u8 != b'\n' }
}

impl JsonGrammar {
    #[inline]
    pub unsafe fn MatchHexLiteral(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        Grammar::MatchString(c"-".as_ptr(), &raw mut current);
        if Grammar::MatchString(c"0x".as_ptr(), &raw mut current)
            && Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isxdigit), &raw mut current)
        {
            while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isxdigit), &raw mut current) {}
            *pos = current;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchDecimalLiteral(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        let mut found_digit = false;
        Grammar::MatchString(c"-".as_ptr(), &raw mut current);
        while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current) {
            found_digit = true;
        }
        Grammar::MatchString(c".".as_ptr(), &raw mut current);
        while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current) {
            found_digit = true;
        }
        if !found_digit {
            return false;
        }
        *pos = current;
        if (Grammar::MatchString(c"e".as_ptr(), &raw mut current)
            || Grammar::MatchString(c"E".as_ptr(), &raw mut current))
            && (Grammar::MatchString(c"+".as_ptr(), &raw mut current)
                || Grammar::MatchString(c"-".as_ptr(), &raw mut current)
                || true)
            && Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current)
        {
            while Grammar::torque_MatchChar_fn_i8_ptr_ptr_7961c(Some(isdigit), &raw mut current) {}
            *pos = current;
            return true;
        }
        true
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Grammar::ctor(this as *mut Grammar, &raw mut (*this).file);

        {
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            rt::temp!(t_4, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).trueLiteral,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_4.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_3 = [Grammar::Token(this as *mut Grammar, {
                                                <basic_string<i8>>::ctor_0(
                                                    t_2.p(),
                                                    c"true".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_2.live()
                                            })];
                                            &raw const t_3
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_4.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_6, basic_string<i8>);
            let mut t_7 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_5, vector_Symbol_ptr);
            rt::temp!(t_8, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).falseLiteral,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_8.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_5.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_7 = [Grammar::Token(this as *mut Grammar, {
                                                <basic_string<i8>>::ctor_0(
                                                    t_6.p(),
                                                    c"false".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_6.live()
                                            })];
                                            &raw const t_7
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_5.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_8.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_10, basic_string<i8>);
            let mut t_11 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_9, vector_Symbol_ptr);
            rt::temp!(t_12, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).nullLiteral,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_12.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_9.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_11 = [Grammar::Token(this as *mut Grammar, {
                                                <basic_string<i8>>::ctor_0(
                                                    t_10.p(),
                                                    c"null".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_10.live()
                                            })];
                                            &raw const t_11
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_9.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_12.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_15 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_13, vector_Symbol_ptr);
            let mut t_16 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_14, vector_Symbol_ptr);
            rt::temp!(t_17, [Rule; 2]);
            Symbol::ctor(
                &raw mut (*this).decimalLiteral,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_17.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_13.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_15 = [Grammar::Pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::MatchDecimalLiteral),
                                                )];
                                                &raw const t_15
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_13.live()
                                },
                                Some(Grammar::YieldMatchedInput),
                            ),
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_14.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_16 = [Grammar::Pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::MatchHexLiteral),
                                                )];
                                                &raw const t_16
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_14.live()
                                },
                                Some(Grammar::YieldMatchedInput),
                            ),
                        ];
                        t_17.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }

        {
            let mut t_19 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_18, vector_Symbol_ptr);
            rt::temp!(t_20, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).stringLiteral,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_20.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_18.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_19 = [Grammar::Pattern(
                                                this as *mut Grammar,
                                                Some(Self::MatchStringLiteral),
                                            )];
                                            &raw const t_19
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_18.live()
                            },
                            Some(Grammar::YieldMatchedInput),
                        )];
                        t_20.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        (*this).elementList = {
            rt::temp!(t_21, basic_string<i8>);
            Grammar::List_JsonValue(
                this as *mut Grammar,
                &raw mut (*this).value,
                __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(Grammar::Token(this as *mut Grammar, {
                    <basic_string<i8>>::ctor_0(t_21.p(), c",".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_21.live()
                })),
            )
        };
        {
            rt::temp!(t_23, basic_string<i8>);
            rt::temp!(t_24, basic_string<i8>);
            let mut t_25 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_22, vector_Symbol_ptr);
            rt::temp!(t_26, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).array,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_26.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_22.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_25 = [
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_23.p(),
                                                        c"[".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_23.live()
                                                }),
                                                (*this).elementList,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_24.p(),
                                                        c"]".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_24.live()
                                                }),
                                            ];
                                            &raw const t_25
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_22.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_26.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            rt::temp!(t_28, basic_string<i8>);
            let mut t_29 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_27, vector_Symbol_ptr);
            rt::temp!(t_30, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).member,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_30.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_27.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_29 = [
                                                &raw mut (*this).stringLiteral,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_28.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_28.live()
                                                }),
                                                &raw mut (*this).value,
                                            ];
                                            &raw const t_29
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_27.live()
                            },
                            Some(MakeMember),
                        )];
                        t_30.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        (*this).memberList = {
            rt::temp!(t_31, basic_string<i8>);
            Grammar::List_pair_string_JsonValue(
                this as *mut Grammar,
                &raw mut (*this).member,
                __Cr_optional_15d95::<*mut Symbol>::__Cr_new_T_389_124fd(Grammar::Token(this as *mut Grammar, {
                    <basic_string<i8>>::ctor_0(t_31.p(), c",".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_31.live()
                })),
            )
        };
        {
            rt::temp!(t_33, basic_string<i8>);
            rt::temp!(t_34, basic_string<i8>);
            let mut t_35 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_32, vector_Symbol_ptr);
            rt::temp!(t_36, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).object,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_36.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_32.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_35 = [
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_33.p(),
                                                        c"{".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_33.live()
                                                }),
                                                (*this).memberList,
                                                Grammar::Token(this as *mut Grammar, {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_34.p(),
                                                        c"}".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_34.live()
                                                }),
                                            ];
                                            &raw const t_35
                                        } as *const *mut Symbol,
                                        __size_: 3,
                                    },
                                );
                                t_32.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_36.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        {
            let mut t_46 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_39, vector_Symbol_ptr);
            let mut t_47 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_40, vector_Symbol_ptr);
            let mut t_48 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_41, vector_Symbol_ptr);
            let mut t_49 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_42, vector_Symbol_ptr);
            let mut t_50 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_43, vector_Symbol_ptr);
            let mut t_51 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_44, vector_Symbol_ptr);
            let mut t_52 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_45, vector_Symbol_ptr);
            rt::temp!(t_37, [Rule; 7]);
            Symbol::ctor(
                &raw mut (*this).value,
                initializer_list::<Rule> {
                    __begin_: {
                        {
                            let a_38 = t_37.p() as *mut Rule;
                            *a_38 = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_39.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_46 = [&raw mut (*this).trueLiteral];
                                                &raw const t_46
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_39.live()
                                },
                                Some(MakeBoolLiteral_1),
                            );

                            *a_38.add(1) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_40.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_47 = [&raw mut (*this).falseLiteral];
                                                &raw const t_47
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_40.live()
                                },
                                Some(MakeBoolLiteral_0),
                            );

                            *a_38.add(2) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_41.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_48 = [&raw mut (*this).nullLiteral];
                                                &raw const t_48
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_41.live()
                                },
                                Some(MakeNullLiteral),
                            );

                            *a_38.add(3) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_42.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_49 = [&raw mut (*this).decimalLiteral];
                                                &raw const t_49
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_42.live()
                                },
                                Some(MakeNumberLiteral),
                            );

                            *a_38.add(4) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_43.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_50 = [&raw mut (*this).stringLiteral];
                                                &raw const t_50
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_43.live()
                                },
                                Some(MakeStringLiteral),
                            );

                            *a_38.add(5) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_44.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_51 = [&raw mut (*this).object];
                                                &raw const t_51
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_44.live()
                                },
                                Some(MakeObject),
                            );

                            *a_38.add(6) = Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_45.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_52 = [&raw mut (*this).array];
                                                &raw const t_52
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_45.live()
                                },
                                Some(MakeArray),
                            );
                        }
                        t_37.live()
                    } as *const Rule,
                    __size_: 7,
                },
            );
        }

        {
            let mut t_54 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_53, vector_Symbol_ptr);
            rt::temp!(t_55, [Rule; 1]);
            Symbol::ctor(
                &raw mut (*this).file,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_55.p() = [Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_53.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_54 = [&raw mut (*this).value];
                                            &raw const t_54
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_53.live()
                            },
                            Some(DefaultAction),
                        )];
                        t_55.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size_: 1,
                },
            );
        }

        Grammar::SetWhitespace(this as *mut Grammar, Some(Self::MatchWhitespace));
    }
}

pub unsafe fn ParseJson(ret: *mut JsonParserResult, input: *const basic_string<i8>) {
    // Torque needs a CurrentSourceFile scope during parsing.
    // As JSON lives in memory only, an unknown file scope is created.
    rt::local!(source_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
    ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
        source_map_scope,
        rt::EMPTY.as_ptr() as *const [i8; 1],
    );
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(messages_scope, ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage>);
    ContextualVariable_Scope::<TorqueMessages, vector_TorqueMessage>::base_ctor_39_7a2ca(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(unkown_file, ContextualVariable_Scope<CurrentSourceFile, SourceId>);
    {
        rt::temp!(t_1, basic_string<i8>);
        ContextualVariable_Scope::<CurrentSourceFile, SourceId>::ctor_SourceId_ref(
            unkown_file,
            SourceFileMap::AddSource({
                <basic_string<i8>>::ctor_0(t_1.p(), c"<json>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }),
        );
    }
    let _unkown_file = rt::guard(unkown_file);
    JsonParserResult::ctor(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            {
                rt::temp!(t_3, JsonGrammar);
                rt::temp!(t_2, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
                JsonValue::op_assign(
                    &raw mut (*ret).value,
                    ParseResult::Cast_JsonValue(
                        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_op_deref_a3bed({
                            rt::ok!(
                                Grammar::Parse(
                                    t_2.p(),
                                    {
                                        JsonGrammar::ctor(t_3.p());
                                        t_3.live()
                                    } as *mut Grammar,
                                    input
                                ),
                                break 'caught
                            );
                            t_2.live()
                        }),
                    ),
                );
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught::<TorqueAbortCompilation>(c"N2v88internal6torque22TorqueAbortCompilationE") {
            rt::check!(
                !vector_TorqueMessage::empty(
                    ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Get_fa0e3()
                ),
                V8_Fatal,
                c"!TorqueMessages::Get().empty()"
            );
            __Cr_optional_695cf::<TorqueMessage, __optional_move_base_TorqueMessage_0>::op_assign_TorqueMessage_ref_0(
                &raw mut (*ret).error,
                vector_TorqueMessage::front(
                    ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Get_fa0e3(),
                ),
            );
            break 'tried;
        }
        return rt::nothing();
    }
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserResult {
    pub value: JsonValue,
    pub error: __Cr_optional_695cf<TorqueMessage, __optional_move_base_TorqueMessage_0>,
}

impl rt::Destroy for JsonParserResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParserResult) { JsonParserResult::dtor(this) }
}

impl JsonParserResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JsonValue::ctor(&raw mut (*this).value);
        (*this).error = __Cr_optional_695cf::<TorqueMessage, __optional_move_base_TorqueMessage_0>::__Cr_new_5e35f();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<TorqueMessage, __optional_move_base_TorqueMessage_0>::__Cr_dtor_8dec0(
            &raw mut (*this).error,
        );
        JsonValue::dtor(&raw mut (*this).value);
    }
}

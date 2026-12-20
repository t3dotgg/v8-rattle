// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/json-parser.cc, src/torque/ls/json-parser.h

use crate::lib::ctype::{isdigit, isspace, isxdigit};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::MapJsonValue;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalMoveBaseParseResult, OptionalMoveBaseTorqueMessage, optional, optional_2};
use crate::lib::string::basic_string;
use crate::lib::utility::PairStringBasicStringConstJsonValue;
use crate::lib::vector::{
    VectorJsonValue_2, VectorStringPairAllocatorJsonValue_2, VectorSymbolPtrAllocator, VectorTorqueMessage,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::logging::check;
use crate::src::torque::earley_parser::{
    Grammar, ParseResult, ParseResultHolderBaseTypeId, ParseResultHolderVtable, ParseResultIterator, Rule, Symbol,
    default_action,
};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{CurrentSourceFile, SourceFileMap, SourceId};
use crate::src::torque::utils::{TorqueAbortCompilation, TorqueMessage, TorqueMessages, string_literal_unquote};
use crate::third_party::libc__::src::src::string::stod;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserResult {
    pub value: JsonValue,
    pub error: optional_2<TorqueMessage, OptionalMoveBaseTorqueMessage>,
}

impl JsonParserResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonValue::construct(&raw mut (*this).value);
        (*this).error = optional_2::<TorqueMessage, OptionalMoveBaseTorqueMessage>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<TorqueMessage, OptionalMoveBaseTorqueMessage>::destroy(&raw mut (*this).error);
        JsonValue::destroy(&raw mut (*this).value);
    }
}

impl rt::Destroy for JsonParserResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParserResult) { JsonParserResult::destroy(this) }
}

pub trait Id: Sized {
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId>;
}

pub static PARSE_RESULT_HOLDER_ID: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::JsonValue);

impl Id for ParseResultHolderVtable<JsonValue> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID }
}

pub static PARSE_RESULT_HOLDER_ID_2: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::JsonMember);

impl Id for ParseResultHolderVtable<PairStringBasicStringConstJsonValue> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_2 }
}

pub static PARSE_RESULT_HOLDER_ID_3: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfJsonValue);

impl Id for ParseResultHolderVtable<VectorJsonValue_2> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_3 }
}

pub static PARSE_RESULT_HOLDER_ID_4: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfJsonMember);

impl Id for ParseResultHolderVtable<VectorStringPairAllocatorJsonValue_2> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_4 }
}

pub unsafe fn make_bool_literal_no_value(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t, JsonValue);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<JsonValue>({
                JsonValue::from_bool(t.p(), false);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_bool_literal_value(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t, JsonValue);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<JsonValue>({
                JsonValue::from_bool(t.p(), true);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_null_literal(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(result, JsonValue);
    JsonValue::construct(result);
    let _result = rt::guard(result);
    (*result).tag = JsonValue::IS_NULL;
    *ret = {
        rt::temp!(t, JsonValue);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<JsonValue>({
                JsonValue::construct_move(t.p(), result);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_number_literal(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut number = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut number, child_results);
    let _number = rt::guard(&raw mut number);
    let d: f64 = stod(&raw const number, std::ptr::null_mut::<usize>());
    *ret = {
        rt::temp!(t, JsonValue);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<JsonValue>({
                JsonValue::from(t.p(), d);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_string_literal(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut literal = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut literal, child_results);
    let _literal = rt::guard(&raw mut literal);
    *ret = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, JsonValue);
        rt::temp!(t_3, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_3.p() = ParseResult::new_3::<JsonValue>({
                JsonValue::from_string(t_2.p(), {
                    string_literal_unquote(t.p(), &raw const literal);
                    t.live()
                });
                t_2.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn make_array(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut array = rt::room!(VectorJsonValue_2);
    ParseResultIterator::next_as_4::<VectorJsonValue_2>(&raw mut array, child_results);
    let _array = rt::guard(&raw mut array);
    *ret = {
        rt::temp!(t, VectorJsonValue_2);
        rt::temp!(t_2, JsonValue);
        rt::temp!(t_3, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_3.p() = ParseResult::new_3::<JsonValue>({
                JsonValue::from_json_array(t_2.p(), {
                    *t.p() = VectorJsonValue_2::new_move(&raw mut array);
                    t.live()
                });
                t_2.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn make_member(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(result, PairStringBasicStringConstJsonValue);
    PairStringBasicStringConstJsonValue::construct(result);
    let _result = rt::guard(result);
    let mut key = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut key, child_results);
    let _key = rt::guard(&raw mut key);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::assign_move(&raw mut (*result).first, {
            string_literal_unquote(t.p(), &raw const key);
            t.live()
        });
    }
    {
        rt::temp!(t, JsonValue);
        JsonValue::assign_move(&raw mut (*result).second, {
            ParseResultIterator::next_as_3::<JsonValue>(t.p(), child_results);
            t.live()
        });
    }
    *ret = {
        rt::temp!(t, PairStringBasicStringConstJsonValue);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<PairStringBasicStringConstJsonValue>({
                PairStringBasicStringConstJsonValue::construct_move_pair_move_2(t.p(), result);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_object(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut members = rt::room!(VectorStringPairAllocatorJsonValue_2);
    ParseResultIterator::next_as_4::<VectorStringPairAllocatorJsonValue_2>(&raw mut members, child_results);
    let _members = rt::guard(&raw mut members);
    rt::local!(object, MapJsonValue);
    MapJsonValue::construct(object);
    let _object = rt::guard(object);
    for member in rt::each(
        VectorStringPairAllocatorJsonValue_2::begin(&raw mut members).__i,
        VectorStringPairAllocatorJsonValue_2::end(&raw mut members).__i,
    ) {
        MapJsonValue::insert_string(object, member);
    }
    *ret = {
        rt::temp!(t, MapJsonValue);
        rt::temp!(t_2, JsonValue);
        rt::temp!(t_3, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_3.p() = ParseResult::new_3::<JsonValue>({
                JsonValue::from_json_object(t_2.p(), {
                    MapJsonValue::construct_move(t.p(), object);
                    t.live()
                });
                t_2.live()
            });
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonGrammar {
    pub base: Grammar,
    pub true_literal: Symbol,
    pub false_literal: Symbol,
    pub null_literal: Symbol,
    pub decimal_literal: Symbol,
    pub string_literal: Symbol,
    pub element_list: *mut Symbol,
    pub array: Symbol,
    pub member: Symbol,
    pub member_list: *mut Symbol,
    pub object: Symbol,
    pub value: Symbol,
    pub file: Symbol,
}

impl JsonGrammar {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Symbol::destroy(&raw mut (*this).file);
        Symbol::destroy(&raw mut (*this).value);
        Symbol::destroy(&raw mut (*this).object);
        Symbol::destroy(&raw mut (*this).member);
        Symbol::destroy(&raw mut (*this).array);
        Symbol::destroy(&raw mut (*this).string_literal);
        Symbol::destroy(&raw mut (*this).decimal_literal);
        Symbol::destroy(&raw mut (*this).null_literal);
        Symbol::destroy(&raw mut (*this).false_literal);
        Symbol::destroy(&raw mut (*this).true_literal);
        Grammar::destroy(this as *mut Grammar);
    }

    #[inline]
    pub unsafe fn match_whitespace(pos: *mut *const i8) -> bool {
        while Grammar::match_char(Some(isspace), pos) {}
        true
    }

    #[inline]
    pub unsafe fn match_string_literal(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        if Grammar::match_string(c"\"".as_ptr(), &raw mut current) {
            while (Grammar::match_string(c"\\".as_ptr(), &raw mut current) && Grammar::match_any_char(&raw mut current))
                || Grammar::match_char_2(
                    JsonGrammarMatchStringLiteralClosure::to_fn(&JsonGrammarMatchStringLiteralClosure { _empty: 0 }),
                    &raw mut current,
                )
            {}
            if Grammar::match_string(c"\"".as_ptr(), &raw mut current) {
                *pos = current;
                return true;
            }
        }
        current = *pos;
        if Grammar::match_string(c"'".as_ptr(), &raw mut current) {
            while (Grammar::match_string(c"\\".as_ptr(), &raw mut current) && Grammar::match_any_char(&raw mut current))
                || Grammar::match_char_2(
                    JsonGrammarMatchStringLiteralClosure_2::to_fn(&JsonGrammarMatchStringLiteralClosure_2 {
                        _empty: 0,
                    }),
                    &raw mut current,
                )
            {}
            if Grammar::match_string(c"'".as_ptr(), &raw mut current) {
                *pos = current;
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonGrammarMatchStringLiteralClosure {
    pub _empty: u8,
}

impl JsonGrammarMatchStringLiteralClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 != b'"' && c as u8 != b'\n' }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonGrammarMatchStringLiteralClosure_2 {
    pub _empty: u8,
}

impl JsonGrammarMatchStringLiteralClosure_2 {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c != 39 && c as u8 != b'\n' }
}

impl JsonGrammar {
    #[inline]
    pub unsafe fn match_hex_literal(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        Grammar::match_string(c"-".as_ptr(), &raw mut current);
        if Grammar::match_string(c"0x".as_ptr(), &raw mut current)
            && Grammar::match_char(Some(isxdigit), &raw mut current)
        {
            while Grammar::match_char(Some(isxdigit), &raw mut current) {}
            *pos = current;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_decimal_literal(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        let mut found_digit = false;
        Grammar::match_string(c"-".as_ptr(), &raw mut current);
        while Grammar::match_char(Some(isdigit), &raw mut current) {
            found_digit = true;
        }
        Grammar::match_string(c".".as_ptr(), &raw mut current);
        while Grammar::match_char(Some(isdigit), &raw mut current) {
            found_digit = true;
        }
        if !found_digit {
            return false;
        }
        *pos = current;
        if (Grammar::match_string(c"e".as_ptr(), &raw mut current)
            || Grammar::match_string(c"E".as_ptr(), &raw mut current))
            && (Grammar::match_string(c"+".as_ptr(), &raw mut current)
                || Grammar::match_string(c"-".as_ptr(), &raw mut current)
                || true)
            && Grammar::match_char(Some(isdigit), &raw mut current)
        {
            while Grammar::match_char(Some(isdigit), &raw mut current) {}
            *pos = current;
            return true;
        }
        true
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Grammar::construct(this as *mut Grammar, &raw mut (*this).file);

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).true_literal,
                initializer_list::<Rule> {
                    __begin: {
                        *t_4.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_2 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(
                                                    t.p(),
                                                    c"true".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            })];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            },
                            Some(default_action),
                        )];
                        t_4.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).false_literal,
                initializer_list::<Rule> {
                    __begin: {
                        *t_4.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_2 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(
                                                    t.p(),
                                                    c"false".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            })];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            },
                            Some(default_action),
                        )];
                        t_4.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).null_literal,
                initializer_list::<Rule> {
                    __begin: {
                        *t_4.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_2 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(
                                                    t.p(),
                                                    c"null".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            })];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            },
                            Some(default_action),
                        )];
                        t_4.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_3 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).decimal_literal,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [Grammar::pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::match_decimal_literal),
                                                )];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(Grammar::yield_matched_input),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_3 = [Grammar::pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::match_hex_literal),
                                                )];
                                                &raw const t_3
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Grammar::yield_matched_input),
                            ),
                        ];
                        t_5.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).string_literal,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [Grammar::pattern(
                                                this as *mut Grammar,
                                                Some(Self::match_string_literal),
                                            )];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Grammar::yield_matched_input),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        (*this).element_list = {
            rt::temp!(t, basic_string<i8>);
            Grammar::list::<JsonValue>(
                this as *mut Grammar,
                &raw mut (*this).value,
                optional::<*mut Symbol>::from_v(Grammar::token(this as *mut Grammar, {
                    <basic_string<i8>>::construct_with_s(t.p(), c",".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })),
            )
        };
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).array,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_4.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_3 = [
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"[".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                (*this).element_list,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_2.p(),
                                                        c"]".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_2.live()
                                                }),
                                            ];
                                            &raw const t_3
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_4.live()
                            },
                            Some(default_action),
                        )];
                        t_5.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).member,
                initializer_list::<Rule> {
                    __begin: {
                        *t_4.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_2 = [
                                                &raw mut (*this).string_literal,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                &raw mut (*this).value,
                                            ];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_3.live()
                            },
                            Some(make_member),
                        )];
                        t_4.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        (*this).member_list = {
            rt::temp!(t, basic_string<i8>);
            Grammar::list::<PairStringBasicStringConstJsonValue>(
                this as *mut Grammar,
                &raw mut (*this).member,
                optional::<*mut Symbol>::from_v(Grammar::token(this as *mut Grammar, {
                    <basic_string<i8>>::construct_with_s(t.p(), c",".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })),
            )
        };
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).object,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_4.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_3 = [
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"{".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                (*this).member_list,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_2.p(),
                                                        c"}".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_2.live()
                                                }),
                                            ];
                                            &raw const t_3
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_4.live()
                            },
                            Some(default_action),
                        )];
                        t_5.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_3 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            let mut t_7 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_8, VectorSymbolPtrAllocator);
            let mut t_9 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_10, VectorSymbolPtrAllocator);
            let mut t_11 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_12, VectorSymbolPtrAllocator);
            let mut t_13 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_14, VectorSymbolPtrAllocator);
            rt::temp!(t_15, [Rule; 7]);
            Symbol::construct(
                &raw mut (*this).value,
                initializer_list::<Rule> {
                    __begin: {
                        {
                            let a = t_15.p() as *mut Rule;
                            *a = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).true_literal];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(make_bool_literal_value),
                            );

                            *a.add(1) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_3 = [&raw mut (*this).false_literal];
                                                &raw const t_3
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(make_bool_literal_no_value),
                            );

                            *a.add(2) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_6.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_5 = [&raw mut (*this).null_literal];
                                                &raw const t_5
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                                Some(make_null_literal),
                            );

                            *a.add(3) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_8.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_7 = [&raw mut (*this).decimal_literal];
                                                &raw const t_7
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_8.live()
                                },
                                Some(make_number_literal),
                            );

                            *a.add(4) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_10.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_9 = [&raw mut (*this).string_literal];
                                                &raw const t_9
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_10.live()
                                },
                                Some(make_string_literal),
                            );

                            *a.add(5) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_12.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_11 = [&raw mut (*this).object];
                                                &raw const t_11
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_12.live()
                                },
                                Some(make_object),
                            );

                            *a.add(6) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_14.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_13 = [&raw mut (*this).array];
                                                &raw const t_13
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_14.live()
                                },
                                Some(make_array),
                            );
                        }
                        t_15.live()
                    } as *const Rule,
                    __size: 7,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).file,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [&raw mut (*this).value];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(default_action),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        Grammar::set_whitespace(this as *mut Grammar, Some(Self::match_whitespace));
    }
}

impl rt::Destroy for JsonGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonGrammar) { JsonGrammar::destroy(this) }
}

pub unsafe fn parse_json(ret: *mut JsonParserResult, input: *const basic_string<i8>) {
    // Torque needs a CurrentSourceFile scope during parsing.
    // As JSON lives in memory only, an unknown file scope is created.
    rt::local!(source_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_i8(
        source_map_scope,
        rt::EMPTY.as_ptr() as *const [i8; 1],
    );
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(messages_scope, ContextualVariableScope<TorqueMessages, VectorTorqueMessage>);
    ContextualVariableScope::<TorqueMessages, VectorTorqueMessage>::construct_4(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(unkown_file, ContextualVariableScope<CurrentSourceFile, SourceId>);
    {
        rt::temp!(t, basic_string<i8>);
        ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_6(
            unkown_file,
            SourceFileMap::add_source({
                <basic_string<i8>>::construct_with_s(t.p(), c"<json>".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }),
        );
    }
    let _unkown_file = rt::guard(unkown_file);
    JsonParserResult::construct(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            {
                rt::temp!(t, JsonGrammar);
                rt::temp!(t_2, optional_2<ParseResult, OptionalMoveBaseParseResult>);
                JsonValue::assign_move(
                    &raw mut (*ret).value,
                    ParseResult::cast_2::<JsonValue>(
                        optional_2::<ParseResult, OptionalMoveBaseParseResult>::deref_mut_6({
                            rt::ok!(
                                Grammar::parse(
                                    t_2.p(),
                                    {
                                        JsonGrammar::construct(t.p());
                                        t.live()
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
            check!(
                !VectorTorqueMessage::empty(ContextualVariable::<TorqueMessages, VectorTorqueMessage>::get()),
                c"!TorqueMessages::Get().empty()"
            );
            optional_2::<TorqueMessage, OptionalMoveBaseTorqueMessage>::assign_v_ref_3(
                &raw mut (*ret).error,
                VectorTorqueMessage::front(ContextualVariable::<TorqueMessages, VectorTorqueMessage>::get()),
            );
            break 'tried;
        }
        return rt::nothing();
    }
    core::mem::forget(_result);
}

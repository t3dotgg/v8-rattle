// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/json-parser.cc, src/torque/ls/json-parser.h

use crate::lib::ctype::{isdigit, isspace, isxdigit};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::JsonObject;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalParseResult, OptionalTorqueMessage, optional};
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::{JsonArray, VectorStringPairJsonValue_2, vector};
use crate::src::base::contextual::{
    ContextualVariableScope, ContextualVariableScopeTorqueMessages, ContextualVariableTorqueMessages,
};
use crate::src::base::logging::check;
use crate::src::torque::earley_parser::{
    Grammar, Id, ParseResult, ParseResultHolder, ParseResultIterator, Rule, Symbol, TypeId, default_action,
};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{CurrentSourceFile, SourceFileMap, SourceId};
use crate::src::torque::utils::{TorqueAbortCompilation, TorqueMessage, string_literal_unquote};
use crate::third_party::libc__::src::src::string::stod;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserResult {
    pub value: JsonValue,
    pub error: OptionalTorqueMessage,
}

impl JsonParserResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).value = JsonValue::new();
        (*this).error = OptionalTorqueMessage::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalTorqueMessage::destroy(&raw mut (*this).error);
        JsonValue::destroy(&raw mut (*this).value);
    }
}

impl rt::Destroy for JsonParserResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParserResult) { JsonParserResult::destroy(this) }
}

pub static PARSE_RESULT_HOLDER_ID: rt::Const<TypeId> = rt::Const::new(TypeId::JsonValue);

rt::forward!(ParseResultHolder<JsonValue> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID);

pub static PARSE_RESULT_HOLDER_ID_2: rt::Const<TypeId> = rt::Const::new(TypeId::JsonMember);

rt::forward!(ParseResultHolder<pair<string, JsonValue>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_2);

pub static PARSE_RESULT_HOLDER_ID_3: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfJsonValue);

rt::forward!(ParseResultHolder<JsonArray> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_3);

pub static PARSE_RESULT_HOLDER_ID_4: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfJsonMember);

rt::forward!(ParseResultHolder<VectorStringPairJsonValue_2> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_4);

pub unsafe fn make_bool_literal_no_value(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    *ret = {
        rt::temp!(t, JsonValue);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_v({
            *t_2.p() = ParseResult::new::<JsonValue>({
                JsonValue::from_bool(t.p(), false);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_bool_literal_value(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    *ret = {
        rt::temp!(t, JsonValue);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_v({
            *t_2.p() = ParseResult::new::<JsonValue>({
                JsonValue::from_bool(t.p(), true);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_null_literal(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    rt::scoped!(JsonValue, result = JsonValue::new());
    result.tag = JsonValue::IS_NULL;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<JsonValue>(&mut rt::scoped(JsonValue::new_move(&raw mut result)).0)).0,
        )
    };
}

pub unsafe fn make_number_literal(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut number = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut number, child_results);
    let _number = rt::guard(&raw mut number);
    let d: f64 = stod(&raw const number, std::ptr::null_mut::<usize>());
    *ret = {
        rt::temp!(t, JsonValue);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_v({
            *t_2.p() = ParseResult::new::<JsonValue>({
                JsonValue::from(t.p(), d);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_string_literal(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut literal = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut literal, child_results);
    let _literal = rt::guard(&raw mut literal);
    *ret = {
        rt::temp!(t, string);
        rt::temp!(t_2, JsonValue);
        rt::temp!(t_3, ParseResult);
        OptionalParseResult::from_v({
            *t_3.p() = ParseResult::new::<JsonValue>({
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

pub unsafe fn make_array(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut array = rt::room!(JsonArray);
    ParseResultIterator::next_as_2::<JsonArray>(&raw mut array, child_results);
    let _array = rt::guard(&raw mut array);
    *ret = {
        rt::temp!(t, JsonArray);
        rt::temp!(t_2, JsonValue);
        rt::temp!(t_3, ParseResult);
        OptionalParseResult::from_v({
            *t_3.p() = ParseResult::new::<JsonValue>({
                JsonValue::from_json_array(t_2.p(), {
                    *t.p() = JsonArray::new_move(&raw mut array);
                    t.live()
                });
                t_2.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn make_member(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    rt::scoped!(pair<string, JsonValue>, result = pair::<string, JsonValue>::new());
    let mut key = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut key, child_results);
    let _key = rt::guard(&raw mut key);
    {
        rt::temp!(t, string);
        string::assign_move(&raw mut result.first, {
            string_literal_unquote(t.p(), &raw const key);
            t.live()
        });
    }
    {
        rt::temp!(t, JsonValue);
        JsonValue::assign_move(&raw mut result.second, {
            ParseResultIterator::next_as_2::<JsonValue>(t.p(), child_results);
            t.live()
        });
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::from_string(
                &mut rt::scoped(pair::<string, JsonValue>::new_move_pair_move_2(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_object(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut members = rt::room!(VectorStringPairJsonValue_2);
    ParseResultIterator::next_as_2::<VectorStringPairJsonValue_2>(&raw mut members, child_results);
    let _members = rt::guard(&raw mut members);
    rt::local!(object, JsonObject);
    JsonObject::construct(object);
    let _object = rt::guard(object);
    for member in rt::each(
        VectorStringPairJsonValue_2::begin_mut(&raw mut members).__i,
        VectorStringPairJsonValue_2::end_mut(&raw mut members).__i,
    ) {
        JsonObject::insert_pair(object, member);
    }
    *ret = {
        rt::temp!(t, JsonObject);
        rt::temp!(t_2, JsonValue);
        rt::temp!(t_3, ParseResult);
        OptionalParseResult::from_v({
            *t_3.p() = ParseResult::new::<JsonValue>({
                JsonValue::from_json_object(t_2.p(), {
                    JsonObject::construct_move(t.p(), object);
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

        Symbol::construct(
            &raw mut (*this).true_literal,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[Grammar::token(
                            this as *mut Grammar,
                            &rt::scoped(string::with_s(c"true".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                        )]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).false_literal,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[Grammar::token(
                            this as *mut Grammar,
                            &rt::scoped(string::with_s(c"false".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                        )]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).null_literal,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[Grammar::token(
                            this as *mut Grammar,
                            &rt::scoped(string::with_s(c"null".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                        )]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).decimal_literal,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                                this as *mut Grammar,
                                Some(Self::match_decimal_literal),
                            )]),
                        ))
                        .0,
                        Some(Grammar::yield_matched_input),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                                this as *mut Grammar,
                                Some(Self::match_hex_literal),
                            )]),
                        ))
                        .0,
                        Some(Grammar::yield_matched_input),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).string_literal,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                            this as *mut Grammar,
                            Some(Self::match_string_literal),
                        )]),
                    ))
                    .0,
                    Some(Grammar::yield_matched_input),
                )])
                .0,
            ),
        );

        (*this).element_list = {
            Grammar::list::<JsonValue>(
                this as *mut Grammar,
                &raw mut (*this).value,
                optional::<*mut Symbol>::from_v(Grammar::token(
                    this as *mut Grammar,
                    &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                )),
            )
        };
        Symbol::construct(
            &raw mut (*this).array,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"[".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            (*this).element_list,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"]".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).member,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            &raw mut (*this).string_literal,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).value,
                        ]),
                    ))
                    .0,
                    Some(make_member),
                )])
                .0,
            ),
        );

        (*this).member_list = {
            Grammar::list::<pair<string, JsonValue>>(
                this as *mut Grammar,
                &raw mut (*this).member,
                optional::<*mut Symbol>::from_v(Grammar::token(
                    this as *mut Grammar,
                    &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                )),
            )
        };
        Symbol::construct(
            &raw mut (*this).object,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            (*this).member_list,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_3 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_5 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_6, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_7 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_8, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_9 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_10, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_11 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_12, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_13 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_14, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_15, [Rule; 7]);
            Symbol::construct(
                &raw mut (*this).value,
                initializer_list::<Rule>::of({
                    {
                        let a = t_15.p() as *mut Rule;
                        *a = Rule::new(
                            {
                                *t_2.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t = [&raw mut (*this).true_literal];
                                        &raw const t
                                    }),
                                );
                                t_2.live()
                            },
                            Some(make_bool_literal_value),
                        );

                        *a.add(1) = Rule::new(
                            {
                                *t_4.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_3 = [&raw mut (*this).false_literal];
                                        &raw const t_3
                                    }),
                                );
                                t_4.live()
                            },
                            Some(make_bool_literal_no_value),
                        );

                        *a.add(2) = Rule::new(
                            {
                                *t_6.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_5 = [&raw mut (*this).null_literal];
                                        &raw const t_5
                                    }),
                                );
                                t_6.live()
                            },
                            Some(make_null_literal),
                        );

                        *a.add(3) = Rule::new(
                            {
                                *t_8.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_7 = [&raw mut (*this).decimal_literal];
                                        &raw const t_7
                                    }),
                                );
                                t_8.live()
                            },
                            Some(make_number_literal),
                        );

                        *a.add(4) = Rule::new(
                            {
                                *t_10.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_9 = [&raw mut (*this).string_literal];
                                        &raw const t_9
                                    }),
                                );
                                t_10.live()
                            },
                            Some(make_string_literal),
                        );

                        *a.add(5) = Rule::new(
                            {
                                *t_12.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_11 = [&raw mut (*this).object];
                                        &raw const t_11
                                    }),
                                );
                                t_12.live()
                            },
                            Some(make_object),
                        );

                        *a.add(6) = Rule::new(
                            {
                                *t_14.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_13 = [&raw mut (*this).array];
                                        &raw const t_13
                                    }),
                                );
                                t_14.live()
                            },
                            Some(make_array),
                        );
                    }
                    t_15.live()
                }),
            );
        }

        Symbol::construct(
            &raw mut (*this).file,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[&raw mut (*this).value]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        Grammar::set_whitespace(this as *mut Grammar, Some(Self::match_whitespace));
    }
}

impl rt::Destroy for JsonGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonGrammar) { JsonGrammar::destroy(this) }
}

pub unsafe fn parse_json(ret: *mut JsonParserResult, input: *const string) {
    // Torque needs a CurrentSourceFile scope during parsing.
    // As JSON lives in memory only, an unknown file scope is created.
    rt::local!(source_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(
        source_map_scope,
        rt::EMPTY.as_ptr() as *const [i8; 1],
    );
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(messages_scope, ContextualVariableScopeTorqueMessages);
    ContextualVariableScopeTorqueMessages::construct_3(messages_scope);
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(unkown_file, ContextualVariableScope<CurrentSourceFile, SourceId>);
    ContextualVariableScope::<CurrentSourceFile, SourceId>::construct_5(
        unkown_file,
        SourceFileMap::add_source(&mut rt::scoped(string::with_s(c"<json>".as_ptr(), rt::zeroed!(allocator<i8>))).0),
    );
    let _unkown_file = rt::guard(unkown_file);
    JsonParserResult::construct(ret);
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            {
                rt::temp!(t, JsonGrammar);
                rt::temp!(t_2, OptionalParseResult);
                JsonValue::assign_move(
                    &raw mut (*ret).value,
                    ParseResult::cast_move::<JsonValue>(OptionalParseResult::deref_move({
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
                    })),
                );
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught::<TorqueAbortCompilation>(c"N2v88internal6torque22TorqueAbortCompilationE") {
            check!(
                !vector::<TorqueMessage, allocator<TorqueMessage>>::empty(ContextualVariableTorqueMessages::get()),
                c"!TorqueMessages::Get().empty()"
            );
            OptionalTorqueMessage::assign_v_torque_message(
                &raw mut (*ret).error,
                vector::<TorqueMessage, allocator<TorqueMessage>>::front_mut(ContextualVariableTorqueMessages::get()),
            );
            break 'tried;
        }
        return rt::nothing();
    }
    core::mem::forget(_result);
}

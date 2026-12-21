// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/json-parser.cc, src/torque/ls/json-parser.h

use std::ptr;
use crate::lib::ctype::{isdigit, isspace, isxdigit};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::JsonObject;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalParseResult, OptionalTorqueMessage, optional_2};
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::{JsonArray, VectorStringPairJsonValue_2, vector};
use crate::src::base::contextual::{
    ContextualVariableScope, ContextualVariableScopeTorqueMessages, ContextualVariableTorqueMessages,
};
use crate::src::base::logging::check;
use crate::src::torque::earley_parser::{
    Grammar, Id, ParseResult, ParseResultHolder, ParseResultIterator, Rule, Symbol, TypeId, default_action_plain,
};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{CurrentSourceFile, SourceFileMap, SourceId};
use crate::src::torque::utils::{TorqueAbortCompilation, string_literal_unquote};
use crate::third_party::libc__::src::src::string::stod;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserResult {
    pub value: JsonValue,
    pub error: OptionalTorqueMessage,
}

impl JsonParserResult {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().value = JsonValue::new();
        self.m().error = OptionalTorqueMessage::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.error.destroy();
        self.value.destroy();
    }
}

impl rt::Destroy for JsonParserResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParserResult) { JsonParserResult::destroy(&*this) }
}

pub static PARSE_RESULT_HOLDER_ID: rt::Const<TypeId> = rt::Const::new(TypeId::JsonValue);

rt::forward!(ParseResultHolder<JsonValue> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID);

pub static PARSE_RESULT_HOLDER_ID_2: rt::Const<TypeId> = rt::Const::new(TypeId::JsonMember);

rt::forward!(ParseResultHolder<pair<string, JsonValue>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_2);

pub static PARSE_RESULT_HOLDER_ID_3: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfJsonValue);

rt::forward!(ParseResultHolder<JsonArray> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_3);

pub static PARSE_RESULT_HOLDER_ID_4: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfJsonMember);

rt::forward!(ParseResultHolder<VectorStringPairJsonValue_2> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_4);

pub unsafe fn make_bool_literal<const VALUE: bool>(
    ret: Ptr<OptionalParseResult>,
    child_results: Ptr<ParseResultIterator>,
) {
    *ret.m() = {
        rt::temp!(t, JsonValue);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_value({
            *t_2.p().m() = ParseResult::new_2::<JsonValue>({
                JsonValue::from_bool(t.p(), VALUE);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_bool_literal_plain_no_value(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_bool_literal::<false>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_bool_literal_plain_value(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_bool_literal::<true>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_null_literal(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    rt::scoped!(JsonValue, result = JsonValue::new());
    result.tag = JsonValue::IS_NULL;
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(JsonValue::new_move(result.p())).0))).0,
        ))
    };
}

pub unsafe fn make_null_literal_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_null_literal(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_number_literal(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut number = rt::room!(string);
    child_results.next_as_2(number.p());
    let _number = rt::guard(number.p());
    let d: f64 = stod(number.p().raw(), ptr::null_mut());
    *ret.m() = {
        rt::temp!(t, JsonValue);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_value({
            *t_2.p().m() = ParseResult::new_2::<JsonValue>({
                JsonValue::from(t.p(), d);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_number_literal_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_number_literal(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_string_literal(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut literal = rt::room!(string);
    child_results.next_as_2(literal.p());
    let _literal = rt::guard(literal.p());
    *ret.m() = {
        rt::temp!(t, string);
        rt::temp!(t_2, JsonValue);
        rt::temp!(t_3, ParseResult);
        OptionalParseResult::from_value({
            *t_3.p().m() = ParseResult::new_2::<JsonValue>({
                JsonValue::from_string(t_2.p(), {
                    string_literal_unquote(t.p(), literal.p());
                    t.live()
                });
                t_2.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn make_string_literal_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_string_literal(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_array(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut array = rt::room!(JsonArray);
    child_results.next_as_2(array.p());
    let _array = rt::guard(array.p());
    *ret.m() = {
        rt::temp!(t, JsonArray);
        rt::temp!(t_2, JsonValue);
        rt::temp!(t_3, ParseResult);
        OptionalParseResult::from_value({
            *t_3.p().m() = ParseResult::new_2::<JsonValue>({
                JsonValue::from_json_array(t_2.p(), {
                    *t.p().m() = JsonArray::new_move(array.p());
                    t.live()
                });
                t_2.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn make_array_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_array(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_member(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    rt::scoped!(pair<string, JsonValue>, result = pair::<string, JsonValue>::new());
    let mut key = rt::room!(string);
    child_results.next_as_2(key.p());
    let _key = rt::guard(key.p());
    {
        rt::temp!(t, string);
        result.first.assign_move({
            string_literal_unquote(t.p(), key.p());
            t.live()
        });
    }
    {
        rt::temp!(t, JsonValue);
        result.second.assign_move({
            child_results.next_as_2::<JsonValue>(t.p());
            t.live()
        });
    }
    *ret.m() = {
        OptionalParseResult::from_value(Ptr::to(
            &mut rt::scoped(ParseResult::from_string(Ptr::to(
                &mut rt::scoped(pair::new_move_pair_move_2(result.p())).0,
            )))
            .0,
        ))
    };
}

pub unsafe fn make_member_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_member(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn make_object(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    let mut members = rt::room!(VectorStringPairJsonValue_2);
    child_results.next_as_2(members.p());
    let _members = rt::guard(members.p());
    rt::local!(object, JsonObject);
    object.construct();
    let _object = rt::guard(object);
    for member in rt::each(members.begin_mut().__i, members.end_mut().__i) {
        object.insert_pair_string(member);
    }
    *ret.m() = {
        rt::temp!(t, JsonObject);
        rt::temp!(t_2, JsonValue);
        rt::temp!(t_3, ParseResult);
        OptionalParseResult::from_value({
            *t_3.p().m() = ParseResult::new_2::<JsonValue>({
                JsonValue::from_json_object(t_2.p(), {
                    t.p().construct_move(object);
                    t.live()
                });
                t_2.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn make_object_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    make_object(Ptr::new(p0), Ptr::new(p1))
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
    pub element_list: Ptr<Symbol>,
    pub array: Symbol,
    pub member: Symbol,
    pub member_list: Ptr<Symbol>,
    pub object: Symbol,
    pub value: Symbol,
    pub file: Symbol,
}

rt::derives!(JsonGrammar, base: Grammar);

impl JsonGrammar {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.file.destroy();
        self.value.destroy();
        self.object.destroy();
        self.member.destroy();
        self.array.destroy();
        self.string_literal.destroy();
        self.decimal_literal.destroy();
        self.null_literal.destroy();
        self.false_literal.destroy();
        self.true_literal.destroy();
        Grammar::destroy(self);
    }

    #[inline]
    pub unsafe fn match_whitespace(pos: Ptr<Ptr<i8>>) -> bool {
        while Grammar::match_char(Some(isspace), pos) {}
        true
    }

    pub unsafe fn match_whitespace_plain(p0: *mut Ptr<i8>) -> bool { Self::match_whitespace(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn match_string_literal(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        if Grammar::match_string(c"\"".p(), current.p()) {
            while (Grammar::match_string(c"\\".p(), current.p()) && Grammar::match_any_char(current.p()))
                || Grammar::match_char_2(JsonGrammarMatchStringLiteralClosure { _empty: 0 }.to_fn(), current.p())
            {
            }
            if Grammar::match_string(c"\"".p(), current.p()) {
                *pos.m() = current;
                return true;
            }
        }
        current = *pos;
        if Grammar::match_string(c"'".p(), current.p()) {
            while (Grammar::match_string(c"\\".p(), current.p()) && Grammar::match_any_char(current.p()))
                || Grammar::match_char_2(JsonGrammarMatchStringLiteralClosure_2 { _empty: 0 }.to_fn(), current.p())
            {
            }
            if Grammar::match_string(c"'".p(), current.p()) {
                *pos.m() = current;
                return true;
            }
        }
        false
    }

    pub unsafe fn match_string_literal_plain(p0: *mut Ptr<i8>) -> bool { Self::match_string_literal(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonGrammarMatchStringLiteralClosure {
    pub _empty: u8,
}

impl JsonGrammarMatchStringLiteralClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { rt::zeroed!(Self).call(c) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(&self, c: i8) -> bool { c as u8 != b'"' && c as u8 != b'\n' }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonGrammarMatchStringLiteralClosure_2 {
    pub _empty: u8,
}

impl JsonGrammarMatchStringLiteralClosure_2 {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { rt::zeroed!(Self).call(c) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(&self, c: i8) -> bool { c != 39 && c as u8 != b'\n' }
}

impl JsonGrammar {
    #[inline]
    pub unsafe fn match_hex_literal(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        Grammar::match_string(c"-".p(), current.p());
        if Grammar::match_string(c"0x".p(), current.p()) && Grammar::match_char(Some(isxdigit), current.p()) {
            while Grammar::match_char(Some(isxdigit), current.p()) {}
            *pos.m() = current;
            return true;
        }
        false
    }

    pub unsafe fn match_hex_literal_plain(p0: *mut Ptr<i8>) -> bool { Self::match_hex_literal(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn match_decimal_literal(pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        let mut found_digit = false;
        Grammar::match_string(c"-".p(), current.p());
        while Grammar::match_char(Some(isdigit), current.p()) {
            found_digit = true;
        }
        Grammar::match_string(c".".p(), current.p());
        while Grammar::match_char(Some(isdigit), current.p()) {
            found_digit = true;
        }
        if !found_digit {
            return false;
        }
        *pos.m() = current;
        if (Grammar::match_string(c"e".p(), current.p()) || Grammar::match_string(c"E".p(), current.p()))
            && (Grammar::match_string(c"+".p(), current.p()) || Grammar::match_string(c"-".p(), current.p()) || true)
            && Grammar::match_char(Some(isdigit), current.p())
        {
            while Grammar::match_char(Some(isdigit), current.p()) {}
            *pos.m() = current;
            return true;
        }
        true
    }

    pub unsafe fn match_decimal_literal_plain(p0: *mut Ptr<i8>) -> bool { Self::match_decimal_literal(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn construct(&self) {
        Grammar::construct(self, self.file.p());

        self.true_literal.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[self.token(Ptr::to(
                            &mut rt::scoped(string::with_value(c"true".p(), rt::zeroed!(allocator<i8>))).0,
                        ))]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        self.false_literal.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[self.token(Ptr::to(
                            &mut rt::scoped(string::with_value(c"false".p(), rt::zeroed!(allocator<i8>))).0,
                        ))]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        self.null_literal.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[self.token(Ptr::to(
                            &mut rt::scoped(string::with_value(c"null".p(), rt::zeroed!(allocator<i8>))).0,
                        ))]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        self.decimal_literal.construct(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[
                                self.pattern(Some(Self::match_decimal_literal_plain))
                            ]),
                        ))
                        .0,
                    ),
                    Some(Grammar::yield_matched_input_plain),
                ),
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::<Ptr<Symbol>>::of(&[self.pattern(Some(Self::match_hex_literal_plain))]),
                        ))
                        .0,
                    ),
                    Some(Grammar::yield_matched_input_plain),
                ),
            ])
            .0,
        ));

        self.string_literal.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::<Ptr<Symbol>>::of(&[self.pattern(Some(Self::match_string_literal_plain))]),
                    ))
                    .0,
                ),
                Some(Grammar::yield_matched_input_plain),
            )])
            .0,
        ));

        self.m().element_list = {
            self.list::<JsonValue>(
                self.value.p(),
                optional_2::<Ptr<Symbol>>::from_value(
                    self.token(Ptr::to(&mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0)),
                ),
            )
        };
        self.array.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"[".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.element_list,
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"]".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        self.member.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.string_literal.p(),
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c":".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.value.p(),
                        ]),
                    ))
                    .0,
                ),
                Some(make_member_plain),
            )])
            .0,
        ));

        self.m().member_list = {
            self.list::<pair<string, JsonValue>>(
                self.member.p(),
                optional_2::<Ptr<Symbol>>::from_value(
                    self.token(Ptr::to(&mut rt::scoped(string::with_value(c",".p(), rt::zeroed!(allocator<i8>))).0)),
                ),
            )
        };
        self.object.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"{".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                            self.member_list,
                            self.token(Ptr::to(
                                &mut rt::scoped(string::with_value(c"}".p(), rt::zeroed!(allocator<i8>))).0,
                            )),
                        ]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        {
            let mut t = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_2, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_3 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_4, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_5 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_6, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_7 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_8, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_9 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_10, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_11 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_12, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_13 = rt::room!([Ptr<Symbol>; 1]);
            rt::temp!(t_14, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_15, [Rule; 7]);
            self.value.construct(initializer_list::<Rule>::of(
                ({
                    {
                        let a = t_15.p().cast::<Rule>();
                        *a.m() = Rule::new(
                            {
                                *t_2.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t = [self.true_literal.p()];
                                        t.p().raw()
                                    }));
                                t_2.live()
                            },
                            Some(make_bool_literal_plain_value),
                        );

                        *a.add(1).m() = Rule::new(
                            {
                                *t_4.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_3 = [self.false_literal.p()];
                                        t_3.p().raw()
                                    }));
                                t_4.live()
                            },
                            Some(make_bool_literal_plain_no_value),
                        );

                        *a.add(2).m() = Rule::new(
                            {
                                *t_6.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_5 = [self.null_literal.p()];
                                        t_5.p().raw()
                                    }));
                                t_6.live()
                            },
                            Some(make_null_literal_plain),
                        );

                        *a.add(3).m() = Rule::new(
                            {
                                *t_8.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_7 = [self.decimal_literal.p()];
                                        t_7.p().raw()
                                    }));
                                t_8.live()
                            },
                            Some(make_number_literal_plain),
                        );

                        *a.add(4).m() = Rule::new(
                            {
                                *t_10.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_9 = [self.string_literal.p()];
                                        t_9.p().raw()
                                    }));
                                t_10.live()
                            },
                            Some(make_string_literal_plain),
                        );

                        *a.add(5).m() = Rule::new(
                            {
                                *t_12.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_11 = [self.object.p()];
                                        t_11.p().raw()
                                    }));
                                t_12.live()
                            },
                            Some(make_object_plain),
                        );

                        *a.add(6).m() = Rule::new(
                            {
                                *t_14.p().m() =
                                    vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                        t_13 = [self.array.p()];
                                        t_13.p().raw()
                                    }));
                                t_14.live()
                            },
                            Some(make_array_plain),
                        );
                    }
                    t_15.live()
                })
                .raw(),
            ));
        }

        self.file.construct(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                        initializer_list::of(&[self.value.p()]),
                    ))
                    .0,
                ),
                Some(default_action_plain),
            )])
            .0,
        ));

        self.set_whitespace(Some(Self::match_whitespace_plain));
    }
}

impl rt::Destroy for JsonGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonGrammar) { JsonGrammar::destroy(&*this) }
}

pub unsafe fn parse_json(ret: Ptr<JsonParserResult>, input: Ptr<string>) {
    // Torque needs a CurrentSourceFile scope during parsing.
    // As JSON lives in memory only, an unknown file scope is created.
    rt::local!(source_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    source_map_scope.construct(Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]));
    let _source_map_scope = rt::guard(source_map_scope);
    rt::local!(messages_scope, ContextualVariableScopeTorqueMessages);
    messages_scope.construct_2();
    let _messages_scope = rt::guard(messages_scope);
    rt::local!(unkown_file, ContextualVariableScope<CurrentSourceFile, SourceId>);
    unkown_file.construct_3(SourceFileMap::add_source(Ptr::to(
        &mut rt::scoped(string::with_value(c"<json>".p(), rt::zeroed!(allocator<i8>))).0,
    )));
    let _unkown_file = rt::guard(unkown_file);
    ret.construct();
    let _result = rt::guard(ret);
    'tried: {
        'caught: {
            rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
            {
                rt::temp!(t, JsonGrammar);
                rt::temp!(t_2, OptionalParseResult);
                ret.value.assign_move(
                    (*(*{
                        rt::ok!(
                            ({
                                t.p().construct();
                                t.live()
                            })
                            .parse(t_2.p(), input),
                            break 'caught
                        );
                        t_2.live()
                    })
                    .deref_move())
                    .cast_move::<JsonValue>(),
                );
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught::<TorqueAbortCompilation>(c"N2v88internal6torque22TorqueAbortCompilationE") {
            check!(!ContextualVariableTorqueMessages::get().empty(), c"!TorqueMessages::Get().empty()");
            ret.error.assign_value(ContextualVariableTorqueMessages::get().front_mut());
            break 'tried;
        }
        return rt::nothing();
    }
    core::mem::forget(_result);
}

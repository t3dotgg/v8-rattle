// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/earley-parser.cc, src/torque/earley-parser.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_dcdc1;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_8171f;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{unique_ptr_ParseResultHolderBase, unique_ptr_Symbol};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_AnnotationParameter_0,
    __optional_move_base_ImplicitParameters_0, __optional_move_base_ParseResult_0, __optional_move_base_string_0,
    __optional_move_base_vector_TypeExpression_ptr_0,
};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_const_Item_ptr_8a12, __tree_iterator_a6cf,
    __tree_iterator_b180,
};
use crate::lib::__utility::pair::{__Cr_get_T_598_adfe9, __Cr_get_T_598_ee0ff, pair, pair_const_fn_Symbol};
use crate::lib::__vector::swap::swap;
use crate::lib::__vector::vector::{
    GenericParameters, JsonArray, LabelAndTypesVector, __Cr_vector_Expression_ptr_8aae8,
    __Cr_vector_Identifier_ptr_91199, __Cr_vector_Statement_ptr_8e4f4, __Cr_vector_pair_string_JsonValue_37168,
    vector_Annotation, vector_BitFieldDeclaration, vector_ClassFieldExpression, vector_Declaration_ptr,
    vector_EnumEntry, vector_Item, vector_MatchedInput, vector_NameAndExpression, vector_NameAndTypeExpression,
    vector_ParseResult, vector_StructFieldExpression, vector_Symbol_ptr, vector_TryHandler_ptr,
    vector_TypeExpression_ptr, vector_TypeswitchCase, vector_const_Item_ptr, vector_string, vector_unique_ptr_Rule,
    vector_unique_ptr_Symbol, vector_vector_Declaration_ptr,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_fn_Symbol, map_string_Symbol};
use crate::lib::set::set_const_Item_ptr;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
    string,
};
use crate::opaque::__value_type_fn_Symbol;
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::base::hashing::{hash, hash_pair_usize_Symbol_ptr};
use crate::src::base::iterator::iterator_range_150e;
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    Annotation, AnnotationParameter, BitFieldDeclaration, ClassBody, ClassFieldExpression, Declaration, Expression,
    GenericParameter, Identifier, ImplicitParameters, IncrementDecrementOperator, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, ParameterList, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
    implicit_kind,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::op_ne_e639;
use crate::src::torque::copies::lib::__memory::unique_ptr::{make_unique_Rule_Rule_ref_0, make_unique_Symbol_a787};
use crate::src::torque::copies::src::base::hashing::hash_combine_const_Rule_ptr_usize_usize_usize;
use crate::src::torque::copies::src::base::iterator::Reversed_map_string_Symbol;
use crate::src::torque::copies::src::base::logging::{CmpEQImpl_SourceId_ref_SourceId_ref, CmpEQImpl_TypeId_TypeId};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::json_parser::{
    ParseResultHolder_JsonArray_id, ParseResultHolder_JsonValue_id, ParseResultHolder_pair_string_JsonValue_id,
    ParseResultHolder_vector_pair_string_JsonValue_id,
};
use crate::src::torque::source_positions::{
    CurrentSourceFile, CurrentSourcePosition, LineAndColumn, SourceId, SourcePosition,
};
use crate::src::torque::torque_parser::{
    EnumEntry, ExpressionWithSource, MakeBitFieldStructDeclaration, MakeCppIncludeDeclaration,
    MakeExternConstDeclaration, MakeExternalRuntime, MakeIntrinsicDeclaration, MakeNamespaceDeclaration,
    MakeStructDeclaration, ParseResultHolder_AnnotationParameter_id, ParseResultHolder_Annotation_id,
    ParseResultHolder_BitFieldDeclaration_id, ParseResultHolder_ClassFieldExpression_id,
    ParseResultHolder_Declaration_ptr_id, ParseResultHolder_EnumEntry_id, ParseResultHolder_ExpressionWithSource_id,
    ParseResultHolder_Expression_ptr_id, ParseResultHolder_GenericParameter_id, ParseResultHolder_GenericParameters_id,
    ParseResultHolder_Identifier_ptr_id, ParseResultHolder_ImplicitParameters_id,
    ParseResultHolder_IncrementDecrementOperator_id, ParseResultHolder_IntegerLiteral_id,
    ParseResultHolder_LabelAndTypesVector_id, ParseResultHolder_LabelAndTypes_id,
    ParseResultHolder_NameAndExpression_id, ParseResultHolder_NameAndTypeExpression_id,
    ParseResultHolder_ParameterList_id, ParseResultHolder_Statement_ptr_id, ParseResultHolder_StructFieldExpression_id,
    ParseResultHolder_TryHandler_ptr_id, ParseResultHolder_TypeExpression_ptr_id, ParseResultHolder_TypeswitchCase_id,
    ParseResultHolder_bool_id, ParseResultHolder_f64_id, ParseResultHolder_f7b6_id, ParseResultHolder_i32_id,
    ParseResultHolder_optional_AnnotationParameter_id, ParseResultHolder_optional_ClassBody_ptr_id,
    ParseResultHolder_optional_Expression_ptr_id, ParseResultHolder_optional_Identifier_ptr_id,
    ParseResultHolder_optional_ImplicitParameters_id, ParseResultHolder_optional_Statement_ptr_id,
    ParseResultHolder_optional_TypeExpression_ptr_id, ParseResultHolder_optional_i32_id,
    ParseResultHolder_optional_string_id, ParseResultHolder_string_id, ParseResultHolder_vector_Annotation_id,
    ParseResultHolder_vector_BitFieldDeclaration_id, ParseResultHolder_vector_ClassFieldExpression_id,
    ParseResultHolder_vector_Declaration_ptr_id, ParseResultHolder_vector_EnumEntry_id,
    ParseResultHolder_vector_Expression_ptr_id, ParseResultHolder_vector_NameAndExpression_id,
    ParseResultHolder_vector_NameAndTypeExpression_id, ParseResultHolder_vector_Statement_ptr_id,
    ParseResultHolder_vector_StructFieldExpression_id, ParseResultHolder_vector_TryHandler_ptr_id,
    ParseResultHolder_vector_TypeExpression_ptr_id, ParseResultHolder_vector_TypeswitchCase_id,
    ParseResultHolder_vector_string_id, ParseResultHolder_vector_vector_Declaration_ptr_id,
};
use crate::src::torque::utils::{ReportError_string, StringLiteralQuote};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::container_internal_raw_hash_map_e1163;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_79a49, raw_hash_set_NodeHashSetPolicy_Item_hash_Item,
    raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator,
};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::{NodeHashMapPolicy_5927, node_hash_map_3b20};
use crate::third_party::abseil_cpp::absl::container::node_hash_set::{
    NodeHashSetPolicy_Item, node_hash_set_Item_hash_Item_3d6d,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineAndColumnTracker {
    pub source: SourceId,
    pub previous: LineAndColumn,
    pub current: LineAndColumn,
}

impl LineAndColumnTracker {
    #[inline]
    pub unsafe fn Advance(this: *mut Self, mut from: *const i8, to: *const i8) {
        (*this).previous = (*this).current;
        (*this).current.offset = (*this).current.offset.wrapping_add(__Cr_distance_T_T_73_8171f::<i8>(from, to) as i32);
        while from != to {
            if *from as u8 == b'\n' {
                (*this).current.line = (*this).current.line.wrapping_add(1);
                (*this).current.column = 0;
            } else {
                (*this).current.column = (*this).current.column.wrapping_add(1);
            }
            from = from.add(1);
        }
    }

    #[inline]
    pub unsafe fn ToSourcePosition(this: *mut Self) -> SourcePosition {
        SourcePosition { source: (*this).source, start: (*this).previous, end: (*this).current }
    }
}

impl Rule {
    pub unsafe fn RunAction(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *const Self,
        completed_item: *const Item,
        tokens: *const LexerResult,
    ) {
        let mut results: vector_ParseResult = vector_ParseResult::new();
        let _results = rt::guard(&raw mut results);
        {
            rt::local!(range_1, vector_const_Item_ptr);
            Item::Children(range_1, completed_item);
            let _range_1 = rt::guard(range_1);
            for child in
                rt::values(vector_const_Item_ptr::begin(range_1).__i_, vector_const_Item_ptr::end(range_1).__i_)
            {
                if child.is_null() {
                    continue;
                }
                let mut child_result = rt::room!(__Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
                rt::ok!(Symbol::RunAction(&raw mut child_result, Item::left(child), child, tokens));
                let _child_result = rt::guard(&raw mut child_result);
                if __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_to_bool_const_a5a8d(
                    &raw const child_result,
                ) {
                    vector_ParseResult::push_back_ParseResult_ref(
                        &raw mut results,
                        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_op_deref_6c06b(
                            &raw mut child_result,
                        ),
                    );
                }
            }
        }
        let mut matched_input: MatchedInput = Item::GetMatchedInput(completed_item, tokens);
        rt::local!(pos_scope, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
            pos_scope,
            &raw mut matched_input.pos,
        );
        let _pos_scope = rt::guard(pos_scope);
        let mut iterator: ParseResultIterator = ParseResultIterator::new(
            &mut rt::scoped(vector_ParseResult::__Cr_new_T_8c437(&raw mut results)).0,
            matched_input,
        );
        let _iterator = rt::guard(&raw mut iterator);
        rt::ok!(rt::known((*this).action_)(ret, &raw mut iterator));
        let _result = rt::guard(ret);
        // Make sure the parse action consumed all the child results.
        rt::check!(!ParseResultIterator::HasNext(&raw const iterator), V8_Fatal, c"!iterator.HasNext()");
        core::mem::forget(_result);
    }
}

impl Symbol {
    pub unsafe fn op_assign(this: *mut Self, rules: initializer_list<Rule>) -> *mut Self {
        vector_unique_ptr_Rule::__Cr_clear_34ae9(&raw mut (*this).rules_);
        for rule in rt::each(rules.begin(), rules.end()) {
            Self::AddRule(this, rule);
        }
        this
    }
}

impl Item {
    /// Collect the items representing the AST children of this completed item.
    pub unsafe fn Children(ret: *mut vector_const_Item_ptr, this: *const Self) {
        *ret = vector_const_Item_ptr::new();
        let _children = rt::guard(ret);
        let mut current = this;
        while !(*current).prev_.is_null() {
            vector_const_Item_ptr::__Cr_push_back_T_dbd19(ret, (*current).child_);
            current = (*current).prev_;
        }
        // The above loop collects the child nodes in reversed order.
        __Cr_reverse_T_T_54_dcdc1::<Self>(vector_const_Item_ptr::begin(ret), vector_const_Item_ptr::end(ret));
        core::mem::forget(_children);
    }

    /// The matched input separated according to the next branching AST level.
    pub unsafe fn SplitByChildren(ret: *mut string, this: *const Self, tokens: *const LexerResult) {
        if vector_Symbol_ptr::size(Self::right(this)) == 1 {
            let child: *const Self = {
                rt::temp!(t_1, vector_const_Item_ptr);
                *vector_const_Item_ptr::op_index(
                    {
                        Self::Children(t_1.p(), this);
                        t_1.live()
                    },
                    0,
                )
            };
            if !child.is_null() {
                Self::SplitByChildren(ret, child, tokens);
                return;
            }
        }
        rt::local!(s, stringstream);
        stringstream::ctor(s);
        let _s = rt::guard(s);
        let mut first = true;
        {
            rt::local!(range_1, vector_const_Item_ptr);
            Self::Children(range_1, this);
            let _range_1 = rt::guard(range_1);
            for item in rt::values(vector_const_Item_ptr::begin(range_1).__i_, vector_const_Item_ptr::end(range_1).__i_)
            {
                if item.is_null() {
                    continue;
                }
                if !first {
                    op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c"  ".as_ptr());
                }
                {
                    let mut t_3 = rt::room!(MatchedInput);
                    rt::temp!(t_2, string);
                    op_shl_i8_char_traits_i8_allocator_i8((s as *mut u8).add(16) as *mut ostream, {
                        MatchedInput::ToString(t_2.p(), {
                            t_3 = Self::GetMatchedInput(item, tokens);
                            &raw const t_3
                        });
                        t_2.live()
                    });
                }
                first = false;
            }
        }
        stringstream::str__const(ret, s);
    }

    /// Check if {other} results in the same AST as this Item.
    pub unsafe fn CheckAmbiguity(this: *const Self, other: *const Self, tokens: *const LexerResult) {
        if (*this).child_ != (*other).child_ {
            rt::local!(s, stringstream);
            stringstream::ctor(s);
            let _s = rt::guard(s);
            {
                let mut t_4 = rt::room!(MatchedInput);
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (s as *mut u8).add(16) as *mut ostream,
                                        c"Ambiguous grammer rules for \"".as_ptr(),
                                    ),
                                    {
                                        MatchedInput::ToString(t_1.p(), {
                                            t_4 = Self::GetMatchedInput((*this).child_, tokens);
                                            &raw const t_4
                                        });
                                        t_1.live()
                                    },
                                ),
                                c"\":\n   ".as_ptr(),
                            ),
                            {
                                Self::SplitByChildren(t_2.p(), (*this).child_, tokens);
                                t_2.live()
                            },
                        ),
                        c"\nvs\n   ".as_ptr(),
                    ),
                    {
                        Self::SplitByChildren(t_3.p(), (*other).child_, tokens);
                        t_3.live()
                    },
                );
            }
            {
                rt::temp!(t_5, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_5.p(), s);
                        t_5.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if (*this).prev_ != (*other).prev_ {
            rt::local!(s, stringstream);
            stringstream::ctor(s);
            let _s_2 = rt::guard(s);
            {
                let mut t_9 = rt::room!(MatchedInput);
                rt::temp!(t_6, string);
                rt::temp!(t_7, string);
                rt::temp!(t_8, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (s as *mut u8).add(16) as *mut ostream,
                                            c"Ambiguous grammer rules for \"".as_ptr(),
                                        ),
                                        {
                                            MatchedInput::ToString(t_6.p(), {
                                                t_9 = Self::GetMatchedInput(this, tokens);
                                                &raw const t_9
                                            });
                                            t_6.live()
                                        },
                                    ),
                                    c"\":\n   ".as_ptr(),
                                ),
                                {
                                    Self::SplitByChildren(t_7.p(), this, tokens);
                                    t_7.live()
                                },
                            ),
                            c"  ...\nvs\n   ".as_ptr(),
                        ),
                        {
                            Self::SplitByChildren(t_8.p(), other, tokens);
                            t_8.live()
                        },
                    ),
                    c"  ...".as_ptr(),
                );
            }
            {
                rt::temp!(t_10, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_10.p(), s);
                        t_10.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }
}

impl Lexer {
    pub unsafe fn RunLexer(ret: *mut LexerResult, this: *mut Self, input: *const string) {
        let zero = LineAndColumn { offset: 0, line: 0, column: 0 };
        rt::ok!(Self::RunLexer_SourcePosition(
            ret,
            this,
            input,
            SourcePosition {
                source: *ContextualVariable::<CurrentSourceFile, SourceId>::base_Get_33263(),
                start: zero,
                end: zero
            }
        ));
    }

    pub unsafe fn RunLexer_SourcePosition(
        ret: *mut LexerResult,
        this: *mut Self,
        input: *const string,
        origin: SourcePosition,
    ) {
        *ret = LexerResult::new();
        let _result = rt::guard(ret);
        let begin: *const i8 = string::__Cr_c_str_const_e0295(input);
        let end = begin.add(string::__Cr_size_const_a6eef(input));
        let mut pos = begin;
        let mut token_start = pos;
        let mut line_column_tracker =
            LineAndColumnTracker { source: origin.source, previous: origin.start, current: origin.start };
        rt::known((*this).match_whitespace_)(&raw mut pos);
        LineAndColumnTracker::Advance(&raw mut line_column_tracker, token_start, pos);
        while pos != end {
            token_start = pos;
            let symbol: *mut Symbol = Self::MatchToken(this, &raw mut pos, end);
            let token_end = pos;
            LineAndColumnTracker::Advance(&raw mut line_column_tracker, token_start, token_end);
            if symbol.is_null() {
                rt::local!(pos_scope, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
                ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
                    pos_scope,
                    &mut LineAndColumnTracker::ToSourcePosition(&raw mut line_column_tracker),
                );
                let _pos_scope = rt::guard(pos_scope);
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    {
                        ReportError_string({
                            op_add_i8_char_traits_i8_allocator_i8_3740(
                                t_1.p(),
                                c"Lexer Error: unknown token ".as_ptr(),
                                {
                                    StringLiteralQuote(t_2.p(), {
                                        string::ctor_const_i8_ptr_0(
                                            t_3.p(),
                                            token_start,
                                            token_start.offset(rt::ptr_diff(end, token_start).min(10)),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_3.live()
                                    });
                                    t_2.live()
                                },
                            );
                            t_1.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            vector_Symbol_ptr::__Cr_push_back_T_dbd19(&raw mut (*ret).token_symbols, symbol);
            vector_MatchedInput::__Cr_push_back_T_55f55(
                &raw mut (*ret).token_contents,
                &mut MatchedInput::new(
                    token_start,
                    pos,
                    LineAndColumnTracker::ToSourcePosition(&raw mut line_column_tracker),
                ),
            );
            rt::known((*this).match_whitespace_)(&raw mut pos);
            LineAndColumnTracker::Advance(&raw mut line_column_tracker, token_end, pos);
        }
        // Add an additional token position to simplify corner cases.
        LineAndColumnTracker::Advance(&raw mut line_column_tracker, token_start, pos);
        vector_MatchedInput::__Cr_push_back_T_55f55(
            &raw mut (*ret).token_contents,
            &mut MatchedInput::new(pos, pos, LineAndColumnTracker::ToSourcePosition(&raw mut line_column_tracker)),
        );
        core::mem::forget(_result);
    }

    pub unsafe fn MatchToken(this: *mut Self, pos: *mut *const i8, end: *const i8) -> *mut Symbol {
        let token_start = *pos;
        let mut symbol: *mut Symbol = std::ptr::null_mut::<Symbol>();
        // Find longest matching pattern.
        let mut begin_1: __map_iterator<__tree_iterator_b180> = map_fn_Symbol::begin::<
            __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
        >(&raw mut (*this).patterns_);
        let end_1: __map_iterator<__tree_iterator_b180> = map_fn_Symbol::end::<
            __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
        >(&raw mut (*this).patterns_);
        while __Cr_op_ne_T_T_c0603::<
            Option<unsafe fn(*mut *const i8) -> bool>,
            Symbol,
            __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
        >(begin_1, end_1)
        {
            let pair: *mut pair_const_fn_Symbol =
                __map_iterator::<__tree_iterator_b180>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
            let mut token_end = token_start;
            let matchPattern = (*pair).first;
            if rt::known(matchPattern)(&raw mut token_end) && token_end > *pos {
                *pos = token_end;
                symbol = &raw mut (*pair).second;
            }
            __map_iterator::<__tree_iterator_b180>::op_inc(&raw mut begin_1);
        }
        let pattern_size = rt::ptr_diff(*pos, token_start) as usize;
        // Now check for keywords. Prefer keywords over patterns unless the pattern is
        // longer. Iterate from the end to ensure that if one keyword is a prefix of
        // another, we first try to match the longer one.
        let range_2: iterator_range_150e = Reversed_map_string_Symbol(&raw mut (*this).keywords_);
        let mut begin_2: reverse_iterator<__map_iterator<__tree_iterator_a6cf>> = range_2.base_begin_const_9c209();
        let end_2: reverse_iterator<__map_iterator<__tree_iterator_a6cf>> = range_2.base_end_const_3780d();
        while op_ne_e639(begin_2, end_2) {
            'next: {
                let parts: *mut pair<string, Symbol> = begin_2.__Cr_op_deref_const_b306b();
                let keyword: *const string = __Cr_get_T_598_adfe9::<string, Symbol>(parts);
                let keyword_symbol: *mut Symbol = __Cr_get_T_598_ee0ff::<string, Symbol>(parts);
                if (rt::ptr_diff(end, token_start) as usize) < string::__Cr_size_const_a6eef(keyword) {
                    break 'next;
                }
                if {
                    rt::temp!(t_1, string);
                    string::__Cr_size_const_a6eef(keyword) >= pattern_size
                        && op_eq_i8_char_traits_i8_allocator_i8_string_ref(keyword, {
                            string::ctor_const_i8_ptr_0(
                                t_1.p(),
                                token_start,
                                token_start.add(string::__Cr_size_const_a6eef(keyword)),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_1.live()
                        })
                } {
                    *pos = token_start.add(string::__Cr_size_const_a6eef(keyword));
                    return keyword_symbol;
                }
            }
            reverse_iterator::<__map_iterator<__tree_iterator_a6cf>>::__Cr_op_inc_a25af(&raw mut begin_2);
        }
        if pattern_size > 0 {
            return symbol;
        }
        std::ptr::null_mut::<Symbol>()
    }
}

/// This is an implementation of Earley's parsing algorithm
/// (https://en.wikipedia.org/wiki/Earley_parser).
pub unsafe fn RunEarleyAlgorithm(
    start: *mut Symbol,
    tokens: *const LexerResult,
    processed: *mut node_hash_set_Item_hash_Item_3d6d,
) -> *const Item {
    // Worklist for items at the current position.
    let mut worklist: vector_Item = vector_Item::new();
    let _worklist = rt::guard(&raw mut worklist);
    // Worklist for items at the next position.
    let mut future_items: vector_Item = vector_Item::new();
    let _future_items = rt::guard(&raw mut future_items);
    rt::local!(source_position, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
    ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
        source_position,
        &mut SourcePosition {
            source: *ContextualVariable::<CurrentSourceFile, SourceId>::base_Get_33263(),
            start: LineAndColumn::Invalid(),
            end: LineAndColumn::Invalid(),
        },
    );
    let _source_position = rt::guard(source_position);
    let _completed_items = rt::scoped(vector_const_Item_ptr::new());
    let mut waiting: node_hash_map_3b20 = node_hash_map_3b20::new();
    let _waiting = rt::guard(&raw mut waiting);
    let mut debug_trace: vector_const_Item_ptr = vector_const_Item_ptr::new();
    let _debug_trace = rt::guard(&raw mut debug_trace);
    // Start with one top_level symbol mapping to the start symbol of the grammar.
    // This simplifies things because the start symbol might have several
    // rules.
    let mut top_level: Symbol = Symbol::new();
    let _top_level = rt::guard(&raw mut top_level);
    {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, Rule);
        Symbol::AddRule(&raw mut top_level, {
            *t_3.p() = Rule::new(
                {
                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                        t_1.p(),
                        initializer_list::<*mut Symbol> {
                            __begin_: {
                                t_2 = [start];
                                &raw const t_2
                            } as *const *mut Symbol,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
                Some(DefaultAction),
            );
            t_3.live()
        });
    }
    vector_Item::__Cr_push_back_T_55f55(
        &raw mut worklist,
        &mut Item::new(Symbol::rule(&raw const top_level, 0), 0, 0, 0),
    );
    let input_length: usize = vector_Symbol_ptr::size(&raw const (*tokens).token_symbols);
    let mut pos: usize = 0;
    while pos <= input_length {
        while !vector_Item::empty(&raw const worklist) {
            let insert_result: pair<raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator, bool> =
                raw_hash_set_NodeHashSetPolicy_Item_hash_Item::insert(
                    processed as *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item,
                    vector_Item::back(&raw mut worklist),
                );
            let item: *const Item =
                raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator::container_internal_op_deref_const_5a38d(
                    &raw const insert_result.first,
                );
            let last_token = *vector_MatchedInput::op_index_const(&raw const (*tokens).token_contents, pos);
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56() = last_token.pos;
            let is_new = insert_result.second;
            if !is_new {
                rt::ok!(Item::CheckAmbiguity(item, vector_Item::back(&raw mut worklist), tokens));
            }
            vector_Item::__Cr_pop_back_a6347(&raw mut worklist);
            if !is_new {
                continue;
            }
            vector_const_Item_ptr::__Cr_push_back_T_208ff(&raw mut debug_trace, item);
            if Item::IsComplete(item) {
                // 'Complete' phase: Advance all items that were waiting to match this
                // symbol next.
                let range_1: *mut set_const_Item_ptr = container_internal_raw_hash_map_e1163::<
                    NodeHashMapPolicy_5927,
                    hash_pair_usize_Symbol_ptr,
                >::op_index_29d6(
                    &raw mut waiting.base,
                    &mut pair::<usize, *mut Symbol>::__Cr_new_T_T_155_a811d(Item::start(item), Item::left(item)),
                );
                let mut begin_1: __tree_const_iterator_const_Item_ptr_8a12 =
                    set_const_Item_ptr::__Cr_begin_23251::<__Cr___tree_node_c55ed<*const Item, *const Item>>(range_1);
                let end_1: __tree_const_iterator_const_Item_ptr_8a12 =
                    set_const_Item_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*const Item, *const Item>>(range_1);
                while __Cr_op_ne_T_T_76893::<*const Item, __Cr___tree_node_c55ed<*const Item, *const Item>>(
                    begin_1, end_1,
                ) {
                    let parent =
                        *__tree_const_iterator_const_Item_ptr_8a12::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                    vector_Item::__Cr_push_back_T_55f55(&raw mut worklist, &mut Item::Advance(parent, pos, item));
                    __tree_const_iterator_const_Item_ptr_8a12::op_inc(&raw mut begin_1);
                }
            } else {
                let next: *mut Symbol = Item::NextSymbol(item);
                // 'Scan' phase: Check if {next} is the next symbol in the input (this
                // is never the case if {next} is a non-terminal).
                if pos < vector_Symbol_ptr::size(&raw const (*tokens).token_symbols)
                    && *vector_Symbol_ptr::op_index_const(&raw const (*tokens).token_symbols, pos) == next
                {
                    vector_Item::__Cr_push_back_T_55f55(
                        &raw mut future_items,
                        &mut Item::Advance(item, pos.wrapping_add(1), std::ptr::null::<Item>()),
                    );
                }
                // 'Predict' phase: Add items for every rule of the non-terminal.
                if !Symbol::IsTerminal(next) {
                    // Remember that this item is waiting for completion with {next}.
                    set_const_Item_ptr::insert_Item_ptr_ref(container_internal_raw_hash_map_e1163::<NodeHashMapPolicy_5927, hash_pair_usize_Symbol_ptr>::op_index_29d6(&raw mut waiting.base, &mut pair::<usize, *mut Symbol>::__Cr_new_T_T_155_a811d(pos, next)), &mut { item });
                }
                let mut i: usize = 0;
                while i < Symbol::rule_number(next) {
                    let rule: *mut Rule = Symbol::rule(next, i);
                    let already_completed: raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator =
                        raw_hash_set_NodeHashSetPolicy_Item_hash_Item::find_Item(
                            processed as *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item,
                            &Item::new(rule, vector_Symbol_ptr::size(Rule::right(rule)), pos, pos),
                        );
                    // As discussed in section 3 of
                    //    Aycock, John, and R. Nigel Horspool. "Practical earley
                    //    parsing." The Computer Journal 45.6 (2002): 620-630.
                    // Earley parsing has the following problem with epsilon rules:
                    // When we complete an item that started at the current position
                    // (that is, it matched zero tokens), we might not yet have
                    // predicted all items it can complete with. Thus we check for the
                    // existence of such items here and complete them immediately.
                    if container_internal_op_ne_iterator_ref_iterator_ref_79a49::<
                        NodeHashSetPolicy_Item,
                        hash<Item>,
                        *mut Item,
                    >(
                        &raw const already_completed,
                        &raw_hash_set_NodeHashSetPolicy_Item_hash_Item::end::<*mut Item>(
                            processed as *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item,
                        ),
                    ) {
                        vector_Item::__Cr_push_back_T_55f55(&raw mut worklist, &mut Item::Advance(item, pos, raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator::container_internal_op_deref_const_5a38d(&raw const already_completed)));
                    } else {
                        vector_Item::__Cr_push_back_T_55f55(&raw mut worklist, &mut Item::new(rule, 0, pos, pos));
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        swap::<Item>(&raw mut worklist, &raw mut future_items);
        pos = pos.wrapping_add(1);
    }
    let final_item: raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator =
        raw_hash_set_NodeHashSetPolicy_Item_hash_Item::find_Item(
            processed as *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item,
            &Item::new(Symbol::rule(&raw const top_level, 0), 1, 0, input_length),
        );
    if container_internal_op_ne_iterator_ref_iterator_ref_79a49::<NodeHashSetPolicy_Item, hash<Item>, *mut Item>(
        &raw const final_item,
        &raw_hash_set_NodeHashSetPolicy_Item_hash_Item::end::<*mut Item>(
            processed as *mut raw_hash_set_NodeHashSetPolicy_Item_hash_Item,
        ),
    ) {
        // Success: The {top_level} rule matches the complete input.
        return {
            rt::temp!(t_4, vector_const_Item_ptr);
            *vector_const_Item_ptr::op_index(
                {
                    Item::Children(
                        t_4.p(),
                        raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator::container_internal_op_arrow_const_52b6d(
                            &raw const final_item,
                        ),
                    );
                    t_4.live()
                },
                0,
            )
        };
    }
    rt::local!(reason, string);
    string::ctor(reason);
    let _reason = rt::guard(reason);
    let last_item = *vector_const_Item_ptr::back(&raw mut debug_trace);
    if Item::pos(last_item) < vector_Symbol_ptr::size(&raw const (*tokens).token_symbols) {
        let mut next_token = rt::room!(string);
        MatchedInput::ToString(
            &raw mut next_token,
            vector_MatchedInput::op_index_const(&raw const (*tokens).token_contents, Item::pos(last_item)),
        );
        let _next_token = rt::guard(&raw mut next_token);
        {
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            string::__Cr_op_assign_string_ref_7549b(reason, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_5.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_6.p(),
                            c"unexpected token \"".as_ptr(),
                            &raw const next_token,
                        );
                        t_6.live()
                    },
                    c"\"".as_ptr(),
                );
                t_5.live()
            });
        }
    } else {
        string::op_assign_i8_ptr(reason, c"unexpected end of input".as_ptr());
    }
    {
        rt::temp!(t_7, string);
        {
            ReportError_string({
                op_add_i8_char_traits_i8_allocator_i8(t_7.p(), c"Parser Error: ".as_ptr(), reason);
                t_7.live()
            });
            return rt::nothing();
        }
    }
}

impl Grammar {
    pub unsafe fn torque_MatchChar_fn_i8_ptr_ptr_7961c(
        char_class: Option<unsafe fn(i32) -> i32>,
        pos: *mut *const i8,
    ) -> bool {
        if **pos != 0 && rt::known(char_class)(**pos as u8 as i32) != 0 {
            *pos = (*pos).add(1);
            return true;
        }
        false
    }

    pub unsafe fn torque_MatchChar_fn_i8_ptr_ptr_457e4(
        char_class: Option<unsafe fn(i8) -> bool>,
        pos: *mut *const i8,
    ) -> bool {
        if **pos != 0 && rt::known(char_class)(**pos) {
            *pos = (*pos).add(1);
            return true;
        }
        false
    }

    pub unsafe fn MatchString(mut s: *const i8, pos: *mut *const i8) -> bool {
        let mut current = *pos;
        while *s != 0 {
            if *s != *current {
                return false;
            }
            s = s.add(1);
            current = current.add(1);
        }
        *pos = current;
        true
    }

    pub unsafe fn MatchAnyChar(pos: *mut *const i8) -> bool {
        Self::torque_MatchChar_fn_i8_ptr_ptr_457e4(
            Grammar_MatchAnyChar_Lambda::to_fn(&Grammar_MatchAnyChar_Lambda { _empty: 0 }),
            pos,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Grammar_MatchAnyChar_Lambda {
    pub _empty: u8,
}

impl Grammar_MatchAnyChar_Lambda {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { true }
}

pub static ParseResultHolderBase_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque21ParseResultHolderBaseE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolderBase_vtable {
    pub destroy: unsafe fn(*mut ParseResultHolderBase),
    pub delete: unsafe fn(*mut ParseResultHolderBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolderBase {
    pub vptr: *const rt::Table,
    pub type_id_: ParseResultHolderBase_TypeId,
}

impl rt::Destroy for ParseResultHolderBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseResultHolderBase) { ParseResultHolderBase::dtor(this) }
}

pub static ParseResultHolderBase_VTABLE: rt::Const<(rt::VTable<ParseResultHolderBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolderBase_TYPE_INFO.p(),
        slots: ParseResultHolderBase_vtable {
            destroy: ParseResultHolderBase::dtor,
            delete: |p0| unsafe {
                ParseResultHolderBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ParseResultHolderBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn ctor(this: *mut Self, type_id: ParseResultHolderBase_TypeId) {
        (*this).vptr = &raw const ParseResultHolderBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).type_id_ = type_id;
        // MSVC wrongly complains about type_id_ being an unused private field.
    }
}

pub type ParseResultHolderBase_TypeId = i32;
pub mod parse_result_holder_base_type_id {
    pub const kStdString: i32 = 0;
    pub const kBool: i32 = 1;
    pub const kInt32: i32 = 2;
    pub const kOptionalInt32: i32 = 3;
    pub const kDouble: i32 = 4;
    pub const kIntegerLiteral: i32 = 5;
    pub const kStdVectorOfString: i32 = 6;
    pub const kExpressionPtr: i32 = 7;
    pub const kIdentifierPtr: i32 = 8;
    pub const kOptionalIdentifierPtr: i32 = 9;
    pub const kStatementPtr: i32 = 10;
    pub const kDeclarationPtr: i32 = 11;
    pub const kTypeExpressionPtr: i32 = 12;
    pub const kOptionalTypeExpressionPtr: i32 = 13;
    pub const kTryHandlerPtr: i32 = 14;
    pub const kNameAndTypeExpression: i32 = 15;
    pub const kEnumEntry: i32 = 16;
    pub const kStdVectorOfEnumEntry: i32 = 17;
    pub const kImplicitParameters: i32 = 18;
    pub const kOptionalImplicitParameters: i32 = 19;
    pub const kNameAndExpression: i32 = 20;
    pub const kAnnotation: i32 = 21;
    pub const kVectorOfAnnotation: i32 = 22;
    pub const kAnnotationParameter: i32 = 23;
    pub const kOptionalAnnotationParameter: i32 = 24;
    pub const kClassFieldExpression: i32 = 25;
    pub const kStructFieldExpression: i32 = 26;
    pub const kBitFieldDeclaration: i32 = 27;
    pub const kStdVectorOfNameAndTypeExpression: i32 = 28;
    pub const kStdVectorOfNameAndExpression: i32 = 29;
    pub const kStdVectorOfClassFieldExpression: i32 = 30;
    pub const kStdVectorOfStructFieldExpression: i32 = 31;
    pub const kStdVectorOfBitFieldDeclaration: i32 = 32;
    pub const kIncrementDecrementOperator: i32 = 33;
    pub const kOptionalStdString: i32 = 34;
    pub const kStdVectorOfStatementPtr: i32 = 35;
    pub const kStdVectorOfDeclarationPtr: i32 = 36;
    pub const kStdVectorOfStdVectorOfDeclarationPtr: i32 = 37;
    pub const kStdVectorOfExpressionPtr: i32 = 38;
    pub const kExpressionWithSource: i32 = 39;
    pub const kParameterList: i32 = 40;
    pub const kTypeList: i32 = 41;
    pub const kOptionalTypeList: i32 = 42;
    pub const kLabelAndTypes: i32 = 43;
    pub const kStdVectorOfLabelAndTypes: i32 = 44;
    pub const kStdVectorOfTryHandlerPtr: i32 = 45;
    pub const kOptionalStatementPtr: i32 = 46;
    pub const kOptionalExpressionPtr: i32 = 47;
    pub const kTypeswitchCase: i32 = 48;
    pub const kStdVectorOfTypeswitchCase: i32 = 49;
    pub const kStdVectorOfIdentifierPtr: i32 = 50;
    pub const kOptionalClassBody: i32 = 51;
    pub const kGenericParameter: i32 = 52;
    pub const kGenericParameters: i32 = 53;
    pub const kJsonValue: i32 = 54;
    pub const kJsonMember: i32 = 55;
    pub const kStdVectorOfJsonValue: i32 = 56;
    pub const kStdVectorOfJsonMember: i32 = 57;
}

pub static ParseResultHolder_bool_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderIbEE", ParseResultHolderBase_TYPE_INFO.p()),
);

pub static ParseResultHolder_f64_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderIdEE", ParseResultHolderBase_TYPE_INFO.p()),
);

pub static ParseResultHolder_i32_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderIiEE", ParseResultHolderBase_TYPE_INFO.p()),
);

pub static ParseResultHolder_optional_i32_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIiEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_optional_string_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEEEEE", ParseResultHolderBase_TYPE_INFO.p()));

pub static ParseResultHolder_f7b6_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS3_6vectorIPNS1_14TypeExpressionENS3_9allocatorIS7_EEEEEEEE", ParseResultHolderBase_TYPE_INFO.p()));

pub static ParseResultHolder_optional_AnnotationParameter_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS1_19AnnotationParameterEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_optional_ClassBody_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_9ClassBodyEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_optional_Expression_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_10ExpressionEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_optional_Identifier_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_10IdentifierEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_optional_ImplicitParameters_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS1_18ImplicitParametersEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_optional_Statement_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_9StatementEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_optional_TypeExpression_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_14TypeExpressionEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_pair_string_JsonValue_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr4pairINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS1_2ls9JsonValueEEEEE", ParseResultHolderBase_TYPE_INFO.p()));

pub static ParseResultHolder_string_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_pair_string_JsonValue_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS3_4pairINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS1_2ls9JsonValueEEENS9_ISE_EEEEEE", ParseResultHolderBase_TYPE_INFO.p()));

pub static ParseResultHolder_vector_string_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS8_ISA_EEEEEE", ParseResultHolderBase_TYPE_INFO.p()));

pub static ParseResultHolder_vector_vector_Declaration_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS4_IPNS1_11DeclarationENS3_9allocatorIS6_EEEENS7_IS9_EEEEEE", ParseResultHolderBase_TYPE_INFO.p()));

pub static ParseResultHolder_vector_Annotation_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_10AnnotationENS3_9allocatorIS5_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_BitFieldDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_19BitFieldDeclarationENS3_9allocatorIS5_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_ClassFieldExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_20ClassFieldExpressionENS3_9allocatorIS5_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_Declaration_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_11DeclarationENS3_9allocatorIS6_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_EnumEntry_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_9EnumEntryENS3_9allocatorIS5_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_Expression_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_10ExpressionENS3_9allocatorIS6_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_GenericParameters_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_16GenericParameterENS3_9allocatorIS5_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_LabelAndTypesVector_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_13LabelAndTypesENS3_9allocatorIS5_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_NameAndExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_17NameAndExpressionENS3_9allocatorIS5_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_NameAndTypeExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_21NameAndTypeExpressionENS3_9allocatorIS5_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_Statement_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_9StatementENS3_9allocatorIS6_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_StructFieldExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_21StructFieldExpressionENS3_9allocatorIS5_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_TryHandler_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_10TryHandlerENS3_9allocatorIS6_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_TypeExpression_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_14TypeExpressionENS3_9allocatorIS6_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_vector_TypeswitchCase_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_14TypeswitchCaseENS3_9allocatorIS5_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_JsonArray_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_2ls9JsonValueENS3_9allocatorIS6_EEEEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_IntegerLiteral_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS0_14IntegerLiteralEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_Annotation_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_10AnnotationEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_AnnotationParameter_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_19AnnotationParameterEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_BitFieldDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_19BitFieldDeclarationEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_ClassFieldExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_20ClassFieldExpressionEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_Declaration_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_11DeclarationEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_EnumEntry_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_9EnumEntryEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_Expression_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10ExpressionEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_ExpressionWithSource_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_20ExpressionWithSourceEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_GenericParameter_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_16GenericParameterEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_Identifier_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10IdentifierEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_ImplicitParameters_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_18ImplicitParametersEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_IncrementDecrementOperator_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_26IncrementDecrementOperatorEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_LabelAndTypes_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_13LabelAndTypesEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_NameAndExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_17NameAndExpressionEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_NameAndTypeExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_21NameAndTypeExpressionEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_ParameterList_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_13ParameterListEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_Statement_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_9StatementEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_StructFieldExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_21StructFieldExpressionEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_TryHandler_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10TryHandlerEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_TypeExpression_ptr_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_14TypeExpressionEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_TypeswitchCase_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_14TypeswitchCaseEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

pub static ParseResultHolder_JsonValue_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_2ls9JsonValueEEE",
        ParseResultHolderBase_TYPE_INFO.p(),
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolder_vtable<T, U> {
    pub destroy: unsafe fn(*mut U),
    pub delete: unsafe fn(*mut U),
    pub _of: std::marker::PhantomData<T>,
}

pub type ParseResultHolder_bool_vtable = ParseResultHolder_vtable<bool, torque_ParseResultHolder_96bfb<bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct torque_ParseResultHolder_96bfb<T> {
    pub vptr: *const rt::Table,
    pub type_id_: ParseResultHolderBase_TypeId,
    pub value_: T,
}

pub static ParseResultHolder_bool_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_bool_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_bool_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_bool_vtable {
            destroy: torque_ParseResultHolder_96bfb::<bool>::torque_dtor_e9bdd,
            delete: |p0| unsafe {
                torque_ParseResultHolder_96bfb::<bool>::torque_dtor_e9bdd(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_96bfb<bool> {
    #[inline]
    pub unsafe fn torque_dtor_e9bdd(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_bool(this: *mut Self, value: bool) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_bool_id.p());
        (*this).vptr = &raw const ParseResultHolder_bool_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct torque_ParseResultHolder_f5c2d<T> {
    pub base: ParseResultHolderBase,
    pub value_: T,
}

pub type ParseResultHolder_f64_vtable = ParseResultHolder_vtable<f64, torque_ParseResultHolder_f5c2d<f64>>;

pub static ParseResultHolder_f64_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_f64_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_f64_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<f64>::torque_dtor_b9660,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<f64>::torque_dtor_b9660(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<f64> {
    #[inline]
    pub unsafe fn torque_dtor_b9660(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: f64) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_f64_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_i32_vtable = ParseResultHolder_vtable<i32, torque_ParseResultHolder_96bfb<i32>>;

pub static ParseResultHolder_i32_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_i32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_i32_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_i32_vtable {
            destroy: torque_ParseResultHolder_96bfb::<i32>::torque_dtor_8936e,
            delete: |p0| unsafe {
                torque_ParseResultHolder_96bfb::<i32>::torque_dtor_8936e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_96bfb<i32> {
    #[inline]
    pub unsafe fn torque_dtor_8936e(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn torque_dtor_4a980(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: i32) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_i32_id.p());
        (*this).vptr = &raw const ParseResultHolder_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }

    #[inline]
    pub unsafe fn ctor_IncrementDecrementOperator(this: *mut Self, value: IncrementDecrementOperator) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_IncrementDecrementOperator_id.p(),
        );
        (*this).vptr = &raw const ParseResultHolder_IncrementDecrementOperator_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_optional_i32_vtable =
    ParseResultHolder_vtable<__Cr_optional_15d95<i32>, torque_ParseResultHolder_96bfb<__Cr_optional_15d95<i32>>>;

pub static ParseResultHolder_optional_i32_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_optional_i32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_optional_i32_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_optional_i32_vtable {
            destroy: torque_ParseResultHolder_96bfb::<__Cr_optional_15d95<i32>>::torque_dtor_d7a9e,
            delete: |p0| unsafe {
                torque_ParseResultHolder_96bfb::<__Cr_optional_15d95<i32>>::torque_dtor_d7a9e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_96bfb<__Cr_optional_15d95<i32>> {
    #[inline]
    pub unsafe fn torque_dtor_d7a9e(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_optional_i32(this: *mut Self, value: __Cr_optional_15d95<i32>) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_optional_i32_id.p());
        (*this).vptr = &raw const ParseResultHolder_optional_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_optional_string =
    torque_ParseResultHolder_f5c2d<__Cr_optional_695cf<string, __optional_move_base_string_0>>;

pub type ParseResultHolder_optional_string_vtable = ParseResultHolder_vtable<
    __Cr_optional_695cf<string, __optional_move_base_string_0>,
    ParseResultHolder_optional_string,
>;

pub static ParseResultHolder_optional_string_VTABLE: rt::Const<
    (rt::VTable<ParseResultHolder_optional_string_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_optional_string_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_optional_string_vtable {
        destroy: ParseResultHolder_optional_string::torque_dtor_f3d42,
        delete: |p0| unsafe {
            ParseResultHolder_optional_string::torque_dtor_f3d42(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ParseResultHolder_optional_string {
    #[inline]
    pub unsafe fn torque_dtor_f3d42(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_optional_string_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_optional_string(
        this: *mut Self,
        value: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    ) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_optional_string_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_optional_string_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
            &raw mut (*this).value_,
            value,
        );
    }
}

pub type ParseResultHolder_f7b6 = torque_ParseResultHolder_f5c2d<
    __Cr_optional_695cf<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>,
>;

pub type ParseResultHolder_f7b6_vtable = ParseResultHolder_vtable<
    __Cr_optional_695cf<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>,
    ParseResultHolder_f7b6,
>;

pub static ParseResultHolder_f7b6_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_f7b6_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_f7b6_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_f7b6_vtable {
            destroy: ParseResultHolder_f7b6::torque_dtor_a3674,
            delete: |p0| unsafe {
                ParseResultHolder_f7b6::torque_dtor_a3674(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ParseResultHolder_f7b6 {
    #[inline]
    pub unsafe fn torque_dtor_a3674(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_f7b6_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>::__Cr_dtor_79b1d(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_optional_vector_TypeExpression_ptr(
        this: *mut Self,
        value: *mut __Cr_optional_695cf<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>,
    ) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_f7b6_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_f7b6_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>::__Cr_ctor_T_bdea5(&raw mut (*this).value_, value);
    }
}

pub type ParseResultHolder_optional_AnnotationParameter = torque_ParseResultHolder_f5c2d<
    __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0>,
>;

pub type ParseResultHolder_optional_AnnotationParameter_vtable = ParseResultHolder_vtable<
    __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0>,
    ParseResultHolder_optional_AnnotationParameter,
>;

pub static ParseResultHolder_optional_AnnotationParameter_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_optional_AnnotationParameter_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_optional_AnnotationParameter_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_optional_AnnotationParameter_vtable {
        destroy: ParseResultHolder_optional_AnnotationParameter::torque_dtor_1902a,
        delete: |p0| unsafe {
            ParseResultHolder_optional_AnnotationParameter::torque_dtor_1902a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ParseResultHolder_optional_AnnotationParameter {
    #[inline]
    pub unsafe fn torque_dtor_1902a(this: *mut Self) {
        (*this).base.vptr =
            &raw const ParseResultHolder_optional_AnnotationParameter_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::__Cr_dtor_5ff30(
            &raw mut (*this).value_,
        );
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_optional_AnnotationParameter(
        this: *mut Self,
        value: *mut __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0>,
    ) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_optional_AnnotationParameter_id.p(),
        );

        (*this).base.vptr =
            &raw const ParseResultHolder_optional_AnnotationParameter_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::ctor_optional_AnnotationParameter_ref(&raw mut (*this).value_, value);
    }
}

pub type ParseResultHolder_optional_ClassBody_ptr_vtable = ParseResultHolder_vtable<
    __Cr_optional_15d95<*mut ClassBody>,
    torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut ClassBody>>,
>;

pub static ParseResultHolder_optional_ClassBody_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_optional_ClassBody_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_optional_ClassBody_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_optional_ClassBody_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut ClassBody>>::torque_dtor_5a237,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut ClassBody>>::torque_dtor_5a237(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut ClassBody>> {
    #[inline]
    pub unsafe fn torque_dtor_5a237(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_optional_ClassBody_ptr(this: *mut Self, value: __Cr_optional_15d95<*mut ClassBody>) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_optional_ClassBody_ptr_id.p(),
        );
        (*this).base.vptr = &raw const ParseResultHolder_optional_ClassBody_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_optional_Expression_ptr_vtable = ParseResultHolder_vtable<
    __Cr_optional_15d95<*mut Expression>,
    torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Expression>>,
>;

pub static ParseResultHolder_optional_Expression_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_optional_Expression_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_optional_Expression_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_optional_Expression_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut Expression>>::torque_dtor_656b5,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut Expression>>::torque_dtor_656b5(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Expression>> {
    #[inline]
    pub unsafe fn torque_dtor_656b5(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_optional_Expression_ptr(this: *mut Self, value: __Cr_optional_15d95<*mut Expression>) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_optional_Expression_ptr_id.p(),
        );
        (*this).base.vptr = &raw const ParseResultHolder_optional_Expression_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_optional_Identifier_ptr_vtable = ParseResultHolder_vtable<
    __Cr_optional_15d95<*mut Identifier>,
    torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Identifier>>,
>;

pub static ParseResultHolder_optional_Identifier_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_optional_Identifier_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_optional_Identifier_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_optional_Identifier_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut Identifier>>::torque_dtor_c84f9,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut Identifier>>::torque_dtor_c84f9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Identifier>> {
    #[inline]
    pub unsafe fn torque_dtor_c84f9(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_optional_Identifier_ptr(this: *mut Self, value: __Cr_optional_15d95<*mut Identifier>) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_optional_Identifier_ptr_id.p(),
        );
        (*this).base.vptr = &raw const ParseResultHolder_optional_Identifier_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_optional_ImplicitParameters =
    torque_ParseResultHolder_f5c2d<__Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>>;

pub type ParseResultHolder_optional_ImplicitParameters_vtable = ParseResultHolder_vtable<
    __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>,
    ParseResultHolder_optional_ImplicitParameters,
>;

pub static ParseResultHolder_optional_ImplicitParameters_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_optional_ImplicitParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_optional_ImplicitParameters_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_optional_ImplicitParameters_vtable {
        destroy: ParseResultHolder_optional_ImplicitParameters::torque_dtor_e97ee,
        delete: |p0| unsafe {
            ParseResultHolder_optional_ImplicitParameters::torque_dtor_e97ee(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ParseResultHolder_optional_ImplicitParameters {
    #[inline]
    pub unsafe fn torque_dtor_e97ee(this: *mut Self) {
        (*this).base.vptr =
            &raw const ParseResultHolder_optional_ImplicitParameters_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::__Cr_dtor_a3f10(
            &raw mut (*this).value_,
        );
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_optional_ImplicitParameters(
        this: *mut Self,
        value: *mut __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>,
    ) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_optional_ImplicitParameters_id.p(),
        );

        (*this).base.vptr =
            &raw const ParseResultHolder_optional_ImplicitParameters_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::ctor_optional_ImplicitParameters_ref(&raw mut (*this).value_, value);
    }
}

pub type ParseResultHolder_optional_Statement_ptr_vtable = ParseResultHolder_vtable<
    __Cr_optional_15d95<*mut Statement>,
    torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Statement>>,
>;

pub static ParseResultHolder_optional_Statement_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_optional_Statement_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_optional_Statement_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_optional_Statement_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut Statement>>::torque_dtor_051a8,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut Statement>>::torque_dtor_051a8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Statement>> {
    #[inline]
    pub unsafe fn torque_dtor_051a8(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_optional_Statement_ptr(this: *mut Self, value: __Cr_optional_15d95<*mut Statement>) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_optional_Statement_ptr_id.p(),
        );
        (*this).base.vptr = &raw const ParseResultHolder_optional_Statement_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_optional_TypeExpression_ptr_vtable = ParseResultHolder_vtable<
    __Cr_optional_15d95<*mut TypeExpression>,
    torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut TypeExpression>>,
>;

pub static ParseResultHolder_optional_TypeExpression_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_optional_TypeExpression_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_optional_TypeExpression_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_optional_TypeExpression_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut TypeExpression>>::torque_dtor_d691b,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut TypeExpression>>::torque_dtor_d691b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut TypeExpression>> {
    #[inline]
    pub unsafe fn torque_dtor_d691b(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_optional_TypeExpression_ptr(this: *mut Self, value: __Cr_optional_15d95<*mut TypeExpression>) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_optional_TypeExpression_ptr_id.p(),
        );
        (*this).base.vptr =
            &raw const ParseResultHolder_optional_TypeExpression_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_pair_string_JsonValue = torque_ParseResultHolder_f5c2d<pair<string, JsonValue>>;

pub type ParseResultHolder_pair_string_JsonValue_vtable =
    ParseResultHolder_vtable<pair<string, JsonValue>, ParseResultHolder_pair_string_JsonValue>;

pub static ParseResultHolder_pair_string_JsonValue_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_pair_string_JsonValue_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_pair_string_JsonValue_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_pair_string_JsonValue_vtable {
        destroy: ParseResultHolder_pair_string_JsonValue::torque_dtor_25aad,
        delete: |p0| unsafe {
            ParseResultHolder_pair_string_JsonValue::torque_dtor_25aad(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ParseResultHolder_pair_string_JsonValue {
    #[inline]
    pub unsafe fn torque_dtor_25aad(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_pair_string_JsonValue_VTABLE.0.0.slots as *const rt::Table;
        pair::<string, JsonValue>::__Cr_dtor_3f12b(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_pair_string_JsonValue(this: *mut Self, value: *mut pair<string, JsonValue>) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_pair_string_JsonValue_id.p(),
        );

        (*this).base.vptr = &raw const ParseResultHolder_pair_string_JsonValue_VTABLE.0.0.slots as *const rt::Table;
        pair::<string, JsonValue>::__Cr_ctor_pair_string_JsonValue_ref_eccc6(&raw mut (*this).value_, value);
    }
}

pub type ParseResultHolder_string_vtable = ParseResultHolder_vtable<string, torque_ParseResultHolder_f5c2d<string>>;

pub static ParseResultHolder_string_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_string_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_string_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_string_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<string>::torque_dtor_d7512,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<string>::torque_dtor_d7512(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<string> {
    #[inline]
    pub unsafe fn torque_dtor_d7512(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_string_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_dtor_8796b(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, value: *mut string) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_string_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_string_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).value_, value);
    }
}

pub type ParseResultHolder_vector_pair_string_JsonValue_vtable = ParseResultHolder_vtable<
    __Cr_vector_pair_string_JsonValue_37168,
    torque_ParseResultHolder_f5c2d<__Cr_vector_pair_string_JsonValue_37168>,
>;

pub static ParseResultHolder_vector_pair_string_JsonValue_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_pair_string_JsonValue_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_pair_string_JsonValue_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_pair_string_JsonValue_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<__Cr_vector_pair_string_JsonValue_37168>::torque_dtor_b2c39,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<__Cr_vector_pair_string_JsonValue_37168>::torque_dtor_b2c39(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<__Cr_vector_pair_string_JsonValue_37168> {
    #[inline]
    pub unsafe fn torque_dtor_b2c39(this: *mut Self) {
        (*this).base.vptr =
            &raw const ParseResultHolder_vector_pair_string_JsonValue_VTABLE.0.0.slots as *const rt::Table;
        __Cr_vector_pair_string_JsonValue_37168::__Cr_dtor_b1a4b(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_pair_string_JsonValue(
        this: *mut Self,
        value: *mut __Cr_vector_pair_string_JsonValue_37168,
    ) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_pair_string_JsonValue_id.p(),
        );

        (*this).base.vptr =
            &raw const ParseResultHolder_vector_pair_string_JsonValue_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = __Cr_vector_pair_string_JsonValue_37168::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_string_vtable =
    ParseResultHolder_vtable<vector_string, torque_ParseResultHolder_f5c2d<vector_string>>;

pub static ParseResultHolder_vector_string_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_vector_string_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_vector_string_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_vector_string_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<vector_string>::torque_dtor_66d58,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<vector_string>::torque_dtor_66d58(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<vector_string> {
    #[inline]
    pub unsafe fn torque_dtor_66d58(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_vector_string_VTABLE.0.0.slots as *const rt::Table;
        vector_string::__Cr_dtor_81355(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_string(this: *mut Self, value: *mut vector_string) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_vector_string_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_vector_string_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_string::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_vector_Declaration_ptr_vtable = ParseResultHolder_vtable<
    vector_vector_Declaration_ptr,
    torque_ParseResultHolder_f5c2d<vector_vector_Declaration_ptr>,
>;

pub static ParseResultHolder_vector_vector_Declaration_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_vector_Declaration_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_vector_Declaration_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_vector_Declaration_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_vector_Declaration_ptr>::torque_dtor_ac951,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_vector_Declaration_ptr>::torque_dtor_ac951(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_vector_Declaration_ptr> {
    #[inline]
    pub unsafe fn torque_dtor_ac951(this: *mut Self) {
        (*this).base.vptr =
            &raw const ParseResultHolder_vector_vector_Declaration_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_vector_Declaration_ptr::__Cr_dtor_326a8(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_vector_Declaration_ptr(this: *mut Self, value: *mut vector_vector_Declaration_ptr) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_vector_Declaration_ptr_id.p(),
        );

        (*this).base.vptr =
            &raw const ParseResultHolder_vector_vector_Declaration_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_vector_Declaration_ptr::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_Annotation_vtable =
    ParseResultHolder_vtable<vector_Annotation, torque_ParseResultHolder_f5c2d<vector_Annotation>>;

pub static ParseResultHolder_vector_Annotation_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_Annotation_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_Annotation_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_Annotation_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_Annotation>::torque_dtor_ed900,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_Annotation>::torque_dtor_ed900(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_Annotation> {
    #[inline]
    pub unsafe fn torque_dtor_ed900(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_vector_Annotation_VTABLE.0.0.slots as *const rt::Table;
        vector_Annotation::__Cr_dtor_29505(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_Annotation(this: *mut Self, value: *mut vector_Annotation) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_vector_Annotation_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_vector_Annotation_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_Annotation::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_BitFieldDeclaration_vtable =
    ParseResultHolder_vtable<vector_BitFieldDeclaration, torque_ParseResultHolder_f5c2d<vector_BitFieldDeclaration>>;

pub static ParseResultHolder_vector_BitFieldDeclaration_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_BitFieldDeclaration_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_BitFieldDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_BitFieldDeclaration_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_BitFieldDeclaration>::torque_dtor_c3e2e,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_BitFieldDeclaration>::torque_dtor_c3e2e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_BitFieldDeclaration> {
    #[inline]
    pub unsafe fn torque_dtor_c3e2e(this: *mut Self) {
        (*this).base.vptr =
            &raw const ParseResultHolder_vector_BitFieldDeclaration_VTABLE.0.0.slots as *const rt::Table;
        vector_BitFieldDeclaration::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_BitFieldDeclaration(this: *mut Self, value: *mut vector_BitFieldDeclaration) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_BitFieldDeclaration_id.p(),
        );

        (*this).base.vptr =
            &raw const ParseResultHolder_vector_BitFieldDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_BitFieldDeclaration::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_ClassFieldExpression_vtable =
    ParseResultHolder_vtable<vector_ClassFieldExpression, torque_ParseResultHolder_f5c2d<vector_ClassFieldExpression>>;

pub static ParseResultHolder_vector_ClassFieldExpression_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_ClassFieldExpression_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_ClassFieldExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_ClassFieldExpression_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_ClassFieldExpression>::torque_dtor_d597b,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_ClassFieldExpression>::torque_dtor_d597b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_ClassFieldExpression> {
    #[inline]
    pub unsafe fn torque_dtor_d597b(this: *mut Self) {
        (*this).base.vptr =
            &raw const ParseResultHolder_vector_ClassFieldExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_ClassFieldExpression::__Cr_dtor_c5cec(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_ClassFieldExpression(this: *mut Self, value: *mut vector_ClassFieldExpression) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_ClassFieldExpression_id.p(),
        );

        (*this).base.vptr =
            &raw const ParseResultHolder_vector_ClassFieldExpression_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_ClassFieldExpression::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_Declaration_ptr_vtable =
    ParseResultHolder_vtable<vector_Declaration_ptr, torque_ParseResultHolder_f5c2d<vector_Declaration_ptr>>;

pub static ParseResultHolder_vector_Declaration_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_Declaration_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_Declaration_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_Declaration_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_Declaration_ptr>::torque_dtor_55752,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_Declaration_ptr>::torque_dtor_55752(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_Declaration_ptr> {
    #[inline]
    pub unsafe fn torque_dtor_55752(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_vector_Declaration_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_Declaration_ptr::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_Declaration_ptr(this: *mut Self, value: *mut vector_Declaration_ptr) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_Declaration_ptr_id.p(),
        );

        (*this).base.vptr = &raw const ParseResultHolder_vector_Declaration_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_Declaration_ptr::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_EnumEntry_vtable =
    ParseResultHolder_vtable<vector_EnumEntry, torque_ParseResultHolder_f5c2d<vector_EnumEntry>>;

pub static ParseResultHolder_vector_EnumEntry_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_EnumEntry_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_EnumEntry_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_EnumEntry_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_EnumEntry>::torque_dtor_e361a,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_EnumEntry>::torque_dtor_e361a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_EnumEntry> {
    #[inline]
    pub unsafe fn torque_dtor_e361a(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_vector_EnumEntry_VTABLE.0.0.slots as *const rt::Table;
        vector_EnumEntry::__Cr_dtor_cc98d(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_EnumEntry(this: *mut Self, value: *mut vector_EnumEntry) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_vector_EnumEntry_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_vector_EnumEntry_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_EnumEntry::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_Expression_ptr_vtable = ParseResultHolder_vtable<
    __Cr_vector_Expression_ptr_8aae8,
    torque_ParseResultHolder_f5c2d<__Cr_vector_Expression_ptr_8aae8>,
>;

pub static ParseResultHolder_vector_Expression_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_Expression_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_Expression_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_Expression_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<__Cr_vector_Expression_ptr_8aae8>::torque_dtor_c1fa9,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<__Cr_vector_Expression_ptr_8aae8>::torque_dtor_c1fa9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<__Cr_vector_Expression_ptr_8aae8> {
    #[inline]
    pub unsafe fn torque_dtor_c1fa9(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_vector_Expression_ptr_VTABLE.0.0.slots as *const rt::Table;
        __Cr_vector_Expression_ptr_8aae8::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_Expression_ptr(this: *mut Self, value: *mut __Cr_vector_Expression_ptr_8aae8) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_Expression_ptr_id.p(),
        );

        (*this).base.vptr = &raw const ParseResultHolder_vector_Expression_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = __Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_GenericParameters_vtable =
    ParseResultHolder_vtable<GenericParameters, torque_ParseResultHolder_f5c2d<GenericParameters>>;

pub static ParseResultHolder_GenericParameters_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_GenericParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_GenericParameters_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_GenericParameters_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<GenericParameters>::torque_dtor_03772,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<GenericParameters>::torque_dtor_03772(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<GenericParameters> {
    #[inline]
    pub unsafe fn torque_dtor_03772(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_GenericParameters_VTABLE.0.0.slots as *const rt::Table;
        GenericParameters::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_GenericParameters(this: *mut Self, value: *mut GenericParameters) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_GenericParameters_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_GenericParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = GenericParameters::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_LabelAndTypesVector_vtable =
    ParseResultHolder_vtable<LabelAndTypesVector, torque_ParseResultHolder_f5c2d<LabelAndTypesVector>>;

pub static ParseResultHolder_LabelAndTypesVector_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_LabelAndTypesVector_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_LabelAndTypesVector_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_LabelAndTypesVector_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<LabelAndTypesVector>::torque_dtor_ecbe8,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<LabelAndTypesVector>::torque_dtor_ecbe8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<LabelAndTypesVector> {
    #[inline]
    pub unsafe fn torque_dtor_ecbe8(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_LabelAndTypesVector_VTABLE.0.0.slots as *const rt::Table;
        LabelAndTypesVector::__Cr_dtor_c7a91(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_LabelAndTypesVector(this: *mut Self, value: *mut LabelAndTypesVector) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_LabelAndTypesVector_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_LabelAndTypesVector_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = LabelAndTypesVector::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_NameAndExpression_vtable =
    ParseResultHolder_vtable<vector_NameAndExpression, torque_ParseResultHolder_f5c2d<vector_NameAndExpression>>;

pub static ParseResultHolder_vector_NameAndExpression_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_NameAndExpression_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_NameAndExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_NameAndExpression_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_NameAndExpression>::torque_dtor_6d70c,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_NameAndExpression>::torque_dtor_6d70c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_NameAndExpression> {
    #[inline]
    pub unsafe fn torque_dtor_6d70c(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_vector_NameAndExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_NameAndExpression::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_NameAndExpression(this: *mut Self, value: *mut vector_NameAndExpression) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_NameAndExpression_id.p(),
        );

        (*this).base.vptr = &raw const ParseResultHolder_vector_NameAndExpression_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_NameAndExpression::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_NameAndTypeExpression_vtable = ParseResultHolder_vtable<
    vector_NameAndTypeExpression,
    torque_ParseResultHolder_f5c2d<vector_NameAndTypeExpression>,
>;

pub static ParseResultHolder_vector_NameAndTypeExpression_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_NameAndTypeExpression_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_NameAndTypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_NameAndTypeExpression_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_NameAndTypeExpression>::torque_dtor_9d5b2,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_NameAndTypeExpression>::torque_dtor_9d5b2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_NameAndTypeExpression> {
    #[inline]
    pub unsafe fn torque_dtor_9d5b2(this: *mut Self) {
        (*this).base.vptr =
            &raw const ParseResultHolder_vector_NameAndTypeExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_NameAndTypeExpression::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_NameAndTypeExpression(this: *mut Self, value: *mut vector_NameAndTypeExpression) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_NameAndTypeExpression_id.p(),
        );

        (*this).base.vptr =
            &raw const ParseResultHolder_vector_NameAndTypeExpression_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_NameAndTypeExpression::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_Statement_ptr_vtable = ParseResultHolder_vtable<
    __Cr_vector_Statement_ptr_8e4f4,
    torque_ParseResultHolder_f5c2d<__Cr_vector_Statement_ptr_8e4f4>,
>;

pub static ParseResultHolder_vector_Statement_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_Statement_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_Statement_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_Statement_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<__Cr_vector_Statement_ptr_8e4f4>::torque_dtor_d3a40,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<__Cr_vector_Statement_ptr_8e4f4>::torque_dtor_d3a40(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<__Cr_vector_Statement_ptr_8e4f4> {
    #[inline]
    pub unsafe fn torque_dtor_d3a40(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_vector_Statement_ptr_VTABLE.0.0.slots as *const rt::Table;
        __Cr_vector_Statement_ptr_8e4f4::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_Statement_ptr(this: *mut Self, value: *mut __Cr_vector_Statement_ptr_8e4f4) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_vector_Statement_ptr_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_vector_Statement_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = __Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_StructFieldExpression_vtable = ParseResultHolder_vtable<
    vector_StructFieldExpression,
    torque_ParseResultHolder_f5c2d<vector_StructFieldExpression>,
>;

pub static ParseResultHolder_vector_StructFieldExpression_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_StructFieldExpression_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_StructFieldExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_StructFieldExpression_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_StructFieldExpression>::torque_dtor_23eac,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_StructFieldExpression>::torque_dtor_23eac(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_StructFieldExpression> {
    #[inline]
    pub unsafe fn torque_dtor_23eac(this: *mut Self) {
        (*this).base.vptr =
            &raw const ParseResultHolder_vector_StructFieldExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_StructFieldExpression::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_StructFieldExpression(this: *mut Self, value: *mut vector_StructFieldExpression) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_StructFieldExpression_id.p(),
        );

        (*this).base.vptr =
            &raw const ParseResultHolder_vector_StructFieldExpression_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_StructFieldExpression::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_TryHandler_ptr_vtable =
    ParseResultHolder_vtable<vector_TryHandler_ptr, torque_ParseResultHolder_f5c2d<vector_TryHandler_ptr>>;

pub static ParseResultHolder_vector_TryHandler_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_TryHandler_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_TryHandler_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_TryHandler_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_TryHandler_ptr>::torque_dtor_08d2d,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_TryHandler_ptr>::torque_dtor_08d2d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_TryHandler_ptr> {
    #[inline]
    pub unsafe fn torque_dtor_08d2d(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_vector_TryHandler_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_TryHandler_ptr::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_TryHandler_ptr(this: *mut Self, value: *mut vector_TryHandler_ptr) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_TryHandler_ptr_id.p(),
        );

        (*this).base.vptr = &raw const ParseResultHolder_vector_TryHandler_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_TryHandler_ptr::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_TypeExpression_ptr_vtable =
    ParseResultHolder_vtable<vector_TypeExpression_ptr, torque_ParseResultHolder_f5c2d<vector_TypeExpression_ptr>>;

pub static ParseResultHolder_vector_TypeExpression_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_TypeExpression_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_TypeExpression_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_TypeExpression_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_TypeExpression_ptr>::torque_dtor_8ce17,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_TypeExpression_ptr>::torque_dtor_8ce17(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_TypeExpression_ptr> {
    #[inline]
    pub unsafe fn torque_dtor_8ce17(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_vector_TypeExpression_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_TypeExpression_ptr::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_TypeExpression_ptr(this: *mut Self, value: *mut vector_TypeExpression_ptr) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_TypeExpression_ptr_id.p(),
        );

        (*this).base.vptr = &raw const ParseResultHolder_vector_TypeExpression_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_TypeExpression_ptr::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_vector_TypeswitchCase_vtable =
    ParseResultHolder_vtable<vector_TypeswitchCase, torque_ParseResultHolder_f5c2d<vector_TypeswitchCase>>;

pub static ParseResultHolder_vector_TypeswitchCase_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_vector_TypeswitchCase_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_vector_TypeswitchCase_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_vector_TypeswitchCase_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<vector_TypeswitchCase>::torque_dtor_87ab2,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<vector_TypeswitchCase>::torque_dtor_87ab2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<vector_TypeswitchCase> {
    #[inline]
    pub unsafe fn torque_dtor_87ab2(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_vector_TypeswitchCase_VTABLE.0.0.slots as *const rt::Table;
        vector_TypeswitchCase::__Cr_dtor_29b11(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_vector_TypeswitchCase(this: *mut Self, value: *mut vector_TypeswitchCase) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_vector_TypeswitchCase_id.p(),
        );

        (*this).base.vptr = &raw const ParseResultHolder_vector_TypeswitchCase_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = vector_TypeswitchCase::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_JsonArray_vtable =
    ParseResultHolder_vtable<JsonArray, torque_ParseResultHolder_f5c2d<JsonArray>>;

pub static ParseResultHolder_JsonArray_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_JsonArray_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_JsonArray_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_JsonArray_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<JsonArray>::torque_dtor_2bc12,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<JsonArray>::torque_dtor_2bc12(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<JsonArray> {
    #[inline]
    pub unsafe fn torque_dtor_2bc12(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_JsonArray_VTABLE.0.0.slots as *const rt::Table;
        JsonArray::__Cr_dtor_35e10(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_JsonArray(this: *mut Self, value: *mut JsonArray) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_JsonArray_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_JsonArray_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = JsonArray::__Cr_new_T_8c437(value);
    }
}

pub type ParseResultHolder_IntegerLiteral_vtable =
    ParseResultHolder_vtable<IntegerLiteral, torque_ParseResultHolder_f5c2d<IntegerLiteral>>;

pub static ParseResultHolder_IntegerLiteral_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_IntegerLiteral_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_IntegerLiteral_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_IntegerLiteral_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<IntegerLiteral>::torque_dtor_c41b4,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<IntegerLiteral>::torque_dtor_c41b4(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<IntegerLiteral> {
    #[inline]
    pub unsafe fn torque_dtor_c41b4(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_IntegerLiteral(this: *mut Self, value: IntegerLiteral) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_IntegerLiteral_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_IntegerLiteral_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_Annotation_vtable =
    ParseResultHolder_vtable<Annotation, torque_ParseResultHolder_f5c2d<Annotation>>;

pub static ParseResultHolder_Annotation_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_Annotation_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_Annotation_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_Annotation_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<Annotation>::torque_dtor_882cd,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<Annotation>::torque_dtor_882cd(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<Annotation> {
    #[inline]
    pub unsafe fn torque_dtor_882cd(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_Annotation_VTABLE.0.0.slots as *const rt::Table;
        Annotation::dtor(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_Annotation(this: *mut Self, value: *mut Annotation) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_Annotation_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_Annotation_VTABLE.0.0.slots as *const rt::Table;
        Annotation::ctor(&raw mut (*this).value_, value);
    }
}

pub type ParseResultHolder_AnnotationParameter_vtable =
    ParseResultHolder_vtable<AnnotationParameter, torque_ParseResultHolder_f5c2d<AnnotationParameter>>;

pub static ParseResultHolder_AnnotationParameter_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_AnnotationParameter_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_AnnotationParameter_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_AnnotationParameter_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<AnnotationParameter>::torque_dtor_b6217,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<AnnotationParameter>::torque_dtor_b6217(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<AnnotationParameter> {
    #[inline]
    pub unsafe fn torque_dtor_b6217(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_AnnotationParameter_VTABLE.0.0.slots as *const rt::Table;
        AnnotationParameter::dtor(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_AnnotationParameter(this: *mut Self, value: *mut AnnotationParameter) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_AnnotationParameter_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_AnnotationParameter_VTABLE.0.0.slots as *const rt::Table;
        AnnotationParameter::torque_ctor_AnnotationParameter_ref_89cdd(&raw mut (*this).value_, value);
    }
}

pub type ParseResultHolder_BitFieldDeclaration_vtable =
    ParseResultHolder_vtable<BitFieldDeclaration, torque_ParseResultHolder_f5c2d<BitFieldDeclaration>>;

pub static ParseResultHolder_BitFieldDeclaration_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_BitFieldDeclaration_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_BitFieldDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_BitFieldDeclaration_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<BitFieldDeclaration>::torque_dtor_12bdf,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<BitFieldDeclaration>::torque_dtor_12bdf(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<BitFieldDeclaration> {
    #[inline]
    pub unsafe fn torque_dtor_12bdf(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_BitFieldDeclaration(this: *mut Self, value: BitFieldDeclaration) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_BitFieldDeclaration_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_BitFieldDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_ClassFieldExpression_vtable =
    ParseResultHolder_vtable<ClassFieldExpression, torque_ParseResultHolder_f5c2d<ClassFieldExpression>>;

pub static ParseResultHolder_ClassFieldExpression_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_ClassFieldExpression_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_ClassFieldExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_ClassFieldExpression_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<ClassFieldExpression>::torque_dtor_d599c,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<ClassFieldExpression>::torque_dtor_d599c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<ClassFieldExpression> {
    #[inline]
    pub unsafe fn torque_dtor_d599c(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_ClassFieldExpression_VTABLE.0.0.slots as *const rt::Table;
        ClassFieldExpression::dtor(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_ClassFieldExpression(this: *mut Self, value: *mut ClassFieldExpression) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_ClassFieldExpression_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_ClassFieldExpression_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = ClassFieldExpression::new(value);
    }
}

pub type ParseResultHolder_Declaration_ptr_vtable =
    ParseResultHolder_vtable<*mut Declaration, torque_ParseResultHolder_f5c2d<*mut Declaration>>;

pub static ParseResultHolder_Declaration_ptr_VTABLE: rt::Const<
    (rt::VTable<ParseResultHolder_Declaration_ptr_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_Declaration_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_Declaration_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<*mut Declaration>::torque_dtor_76fb2,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<*mut Declaration>::torque_dtor_76fb2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<*mut Declaration> {
    #[inline]
    pub unsafe fn torque_dtor_76fb2(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_Declaration_ptr(this: *mut Self, value: *mut Declaration) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_Declaration_ptr_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_Declaration_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_EnumEntry_vtable =
    ParseResultHolder_vtable<EnumEntry, torque_ParseResultHolder_f5c2d<EnumEntry>>;

pub static ParseResultHolder_EnumEntry_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_EnumEntry_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_EnumEntry_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_EnumEntry_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<EnumEntry>::torque_dtor_c11b5,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<EnumEntry>::torque_dtor_c11b5(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<EnumEntry> {
    #[inline]
    pub unsafe fn torque_dtor_c11b5(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_EnumEntry_VTABLE.0.0.slots as *const rt::Table;
        EnumEntry::dtor(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_EnumEntry(this: *mut Self, value: *mut EnumEntry) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_EnumEntry_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_EnumEntry_VTABLE.0.0.slots as *const rt::Table;
        EnumEntry::ctor(&raw mut (*this).value_, value);
    }
}

pub type ParseResultHolder_Expression_ptr_vtable =
    ParseResultHolder_vtable<*mut Expression, torque_ParseResultHolder_f5c2d<*mut Expression>>;

pub static ParseResultHolder_Expression_ptr_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_Expression_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_Expression_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_Expression_ptr_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<*mut Expression>::torque_dtor_a614d,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<*mut Expression>::torque_dtor_a614d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<*mut Expression> {
    #[inline]
    pub unsafe fn torque_dtor_a614d(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_Expression_ptr(this: *mut Self, value: *mut Expression) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_Expression_ptr_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_Expression_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_ExpressionWithSource_vtable =
    ParseResultHolder_vtable<ExpressionWithSource, torque_ParseResultHolder_f5c2d<ExpressionWithSource>>;

pub static ParseResultHolder_ExpressionWithSource_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_ExpressionWithSource_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_ExpressionWithSource_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_ExpressionWithSource_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<ExpressionWithSource>::torque_dtor_37571,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<ExpressionWithSource>::torque_dtor_37571(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<ExpressionWithSource> {
    #[inline]
    pub unsafe fn torque_dtor_37571(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_ExpressionWithSource_VTABLE.0.0.slots as *const rt::Table;
        ExpressionWithSource::dtor(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_ExpressionWithSource(this: *mut Self, value: *mut ExpressionWithSource) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_ExpressionWithSource_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_ExpressionWithSource_VTABLE.0.0.slots as *const rt::Table;
        ExpressionWithSource::ctor(&raw mut (*this).value_, value);
    }
}

pub type ParseResultHolder_GenericParameter_vtable =
    ParseResultHolder_vtable<GenericParameter, torque_ParseResultHolder_f5c2d<GenericParameter>>;

pub static ParseResultHolder_GenericParameter_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_GenericParameter_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_GenericParameter_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_GenericParameter_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<GenericParameter>::torque_dtor_48dcd,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<GenericParameter>::torque_dtor_48dcd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<GenericParameter> {
    #[inline]
    pub unsafe fn torque_dtor_48dcd(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_GenericParameter(this: *mut Self, value: GenericParameter) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_GenericParameter_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_GenericParameter_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_Identifier_ptr_vtable =
    ParseResultHolder_vtable<*mut Identifier, torque_ParseResultHolder_f5c2d<*mut Identifier>>;

pub static ParseResultHolder_Identifier_ptr_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_Identifier_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_Identifier_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_Identifier_ptr_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<*mut Identifier>::torque_dtor_8fc2e,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<*mut Identifier>::torque_dtor_8fc2e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<*mut Identifier> {
    #[inline]
    pub unsafe fn torque_dtor_8fc2e(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_Identifier_ptr(this: *mut Self, value: *mut Identifier) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_Identifier_ptr_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_Identifier_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_ImplicitParameters_vtable =
    ParseResultHolder_vtable<ImplicitParameters, torque_ParseResultHolder_f5c2d<ImplicitParameters>>;

pub static ParseResultHolder_ImplicitParameters_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_ImplicitParameters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_ImplicitParameters_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_ImplicitParameters_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<ImplicitParameters>::torque_dtor_b2822,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<ImplicitParameters>::torque_dtor_b2822(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<ImplicitParameters> {
    #[inline]
    pub unsafe fn torque_dtor_b2822(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_ImplicitParameters_VTABLE.0.0.slots as *const rt::Table;
        ImplicitParameters::dtor(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_ImplicitParameters(this: *mut Self, value: *mut ImplicitParameters) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_ImplicitParameters_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_ImplicitParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = ImplicitParameters::new(value);
    }
}

pub static ParseResultHolder_IncrementDecrementOperator_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_i32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_IncrementDecrementOperator_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_i32_vtable {
            destroy: torque_ParseResultHolder_96bfb::<i32>::torque_dtor_4a980,
            delete: |p0| unsafe {
                torque_ParseResultHolder_96bfb::<i32>::torque_dtor_4a980(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub type ParseResultHolder_LabelAndTypes_vtable =
    ParseResultHolder_vtable<LabelAndTypes, torque_ParseResultHolder_f5c2d<LabelAndTypes>>;

pub static ParseResultHolder_LabelAndTypes_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_LabelAndTypes_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_LabelAndTypes_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_LabelAndTypes_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<LabelAndTypes>::torque_dtor_fd87a,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<LabelAndTypes>::torque_dtor_fd87a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<LabelAndTypes> {
    #[inline]
    pub unsafe fn torque_dtor_fd87a(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_LabelAndTypes_VTABLE.0.0.slots as *const rt::Table;
        LabelAndTypes::dtor(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_LabelAndTypes(this: *mut Self, value: *mut LabelAndTypes) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_LabelAndTypes_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_LabelAndTypes_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = LabelAndTypes::new(value);
    }
}

pub type ParseResultHolder_NameAndExpression_vtable =
    ParseResultHolder_vtable<NameAndExpression, torque_ParseResultHolder_f5c2d<NameAndExpression>>;

pub static ParseResultHolder_NameAndExpression_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_NameAndExpression_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_NameAndExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_NameAndExpression_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<NameAndExpression>::torque_dtor_04a2a,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<NameAndExpression>::torque_dtor_04a2a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<NameAndExpression> {
    #[inline]
    pub unsafe fn torque_dtor_04a2a(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_NameAndExpression(this: *mut Self, value: NameAndExpression) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_NameAndExpression_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_NameAndExpression_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_NameAndTypeExpression_vtable =
    ParseResultHolder_vtable<NameAndTypeExpression, torque_ParseResultHolder_f5c2d<NameAndTypeExpression>>;

pub static ParseResultHolder_NameAndTypeExpression_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_NameAndTypeExpression_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_NameAndTypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_NameAndTypeExpression_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<NameAndTypeExpression>::torque_dtor_b72e1,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<NameAndTypeExpression>::torque_dtor_b72e1(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<NameAndTypeExpression> {
    #[inline]
    pub unsafe fn torque_dtor_b72e1(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_NameAndTypeExpression(this: *mut Self, value: NameAndTypeExpression) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_NameAndTypeExpression_id.p(),
        );
        (*this).base.vptr = &raw const ParseResultHolder_NameAndTypeExpression_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_ParameterList_vtable =
    ParseResultHolder_vtable<ParameterList, torque_ParseResultHolder_f5c2d<ParameterList>>;

pub static ParseResultHolder_ParameterList_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_ParameterList_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_ParameterList_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_ParameterList_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<ParameterList>::torque_dtor_24a32,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<ParameterList>::torque_dtor_24a32(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<ParameterList> {
    #[inline]
    pub unsafe fn torque_dtor_24a32(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_ParameterList_VTABLE.0.0.slots as *const rt::Table;
        ParameterList::dtor(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_ParameterList(this: *mut Self, value: *mut ParameterList) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_ParameterList_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_ParameterList_VTABLE.0.0.slots as *const rt::Table;
        ParameterList::torque_ctor_ParameterList_ref_52ac9(&raw mut (*this).value_, value);
    }
}

pub type ParseResultHolder_Statement_ptr_vtable =
    ParseResultHolder_vtable<*mut Statement, torque_ParseResultHolder_f5c2d<*mut Statement>>;

pub static ParseResultHolder_Statement_ptr_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_Statement_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_Statement_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_Statement_ptr_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<*mut Statement>::torque_dtor_01e19,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<*mut Statement>::torque_dtor_01e19(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<*mut Statement> {
    #[inline]
    pub unsafe fn torque_dtor_01e19(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_Statement_ptr(this: *mut Self, value: *mut Statement) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_Statement_ptr_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_Statement_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_StructFieldExpression_vtable =
    ParseResultHolder_vtable<StructFieldExpression, torque_ParseResultHolder_f5c2d<StructFieldExpression>>;

pub static ParseResultHolder_StructFieldExpression_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_StructFieldExpression_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_StructFieldExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_StructFieldExpression_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<StructFieldExpression>::torque_dtor_0bf00,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<StructFieldExpression>::torque_dtor_0bf00(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<StructFieldExpression> {
    #[inline]
    pub unsafe fn torque_dtor_0bf00(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_StructFieldExpression(this: *mut Self, value: StructFieldExpression) {
        ParseResultHolderBase::ctor(
            this as *mut ParseResultHolderBase,
            *ParseResultHolder_StructFieldExpression_id.p(),
        );
        (*this).base.vptr = &raw const ParseResultHolder_StructFieldExpression_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_TryHandler_ptr_vtable =
    ParseResultHolder_vtable<*mut TryHandler, torque_ParseResultHolder_f5c2d<*mut TryHandler>>;

pub static ParseResultHolder_TryHandler_ptr_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_TryHandler_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_TryHandler_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_TryHandler_ptr_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<*mut TryHandler>::torque_dtor_3d54e,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<*mut TryHandler>::torque_dtor_3d54e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<*mut TryHandler> {
    #[inline]
    pub unsafe fn torque_dtor_3d54e(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_TryHandler_ptr(this: *mut Self, value: *mut TryHandler) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_TryHandler_ptr_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_TryHandler_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_TypeExpression_ptr_vtable =
    ParseResultHolder_vtable<*mut TypeExpression, torque_ParseResultHolder_f5c2d<*mut TypeExpression>>;

pub static ParseResultHolder_TypeExpression_ptr_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolder_TypeExpression_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ParseResultHolder_TypeExpression_ptr_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolder_TypeExpression_ptr_vtable {
        destroy: torque_ParseResultHolder_f5c2d::<*mut TypeExpression>::torque_dtor_18b60,
        delete: |p0| unsafe {
            torque_ParseResultHolder_f5c2d::<*mut TypeExpression>::torque_dtor_18b60(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl torque_ParseResultHolder_f5c2d<*mut TypeExpression> {
    #[inline]
    pub unsafe fn torque_dtor_18b60(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_TypeExpression_ptr(this: *mut Self, value: *mut TypeExpression) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_TypeExpression_ptr_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_TypeExpression_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_TypeswitchCase_vtable =
    ParseResultHolder_vtable<TypeswitchCase, torque_ParseResultHolder_f5c2d<TypeswitchCase>>;

pub static ParseResultHolder_TypeswitchCase_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_TypeswitchCase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_TypeswitchCase_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_TypeswitchCase_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<TypeswitchCase>::torque_dtor_8ae41,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<TypeswitchCase>::torque_dtor_8ae41(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<TypeswitchCase> {
    #[inline]
    pub unsafe fn torque_dtor_8ae41(this: *mut Self) {
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_TypeswitchCase(this: *mut Self, value: TypeswitchCase) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_TypeswitchCase_id.p());
        (*this).base.vptr = &raw const ParseResultHolder_TypeswitchCase_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_ = value;
    }
}

pub type ParseResultHolder_JsonValue_vtable =
    ParseResultHolder_vtable<JsonValue, torque_ParseResultHolder_f5c2d<JsonValue>>;

pub static ParseResultHolder_JsonValue_VTABLE: rt::Const<(rt::VTable<ParseResultHolder_JsonValue_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ParseResultHolder_JsonValue_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolder_JsonValue_vtable {
            destroy: torque_ParseResultHolder_f5c2d::<JsonValue>::torque_dtor_6182a,
            delete: |p0| unsafe {
                torque_ParseResultHolder_f5c2d::<JsonValue>::torque_dtor_6182a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl torque_ParseResultHolder_f5c2d<JsonValue> {
    #[inline]
    pub unsafe fn torque_dtor_6182a(this: *mut Self) {
        (*this).base.vptr = &raw const ParseResultHolder_JsonValue_VTABLE.0.0.slots as *const rt::Table;
        JsonValue::dtor(&raw mut (*this).value_);
        ParseResultHolderBase::dtor(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        ParseResultHolderBase::ctor(this as *mut ParseResultHolderBase, *ParseResultHolder_JsonValue_id.p());

        (*this).base.vptr = &raw const ParseResultHolder_JsonValue_VTABLE.0.0.slots as *const rt::Table;
        JsonValue::ctor_JsonValue_ref(&raw mut (*this).value_, value);
    }
}

impl ParseResultHolderBase {
    pub unsafe fn Cast_bool(this: *mut Self) -> *mut bool {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_bool_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_96bfb<bool>)).value_
    }

    pub unsafe fn Cast_f64(this: *mut Self) -> *mut f64 {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_f64_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<f64>)).value_
    }

    pub unsafe fn Cast_i32(this: *mut Self) -> *mut i32 {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_i32_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_96bfb<i32>)).value_
    }

    pub unsafe fn Cast_optional_i32(this: *mut Self) -> *mut __Cr_optional_15d95<i32> {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_optional_i32_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_96bfb<__Cr_optional_15d95<i32>>)).value_
    }

    pub unsafe fn Cast_optional_string(
        this: *mut Self,
    ) -> *mut __Cr_optional_695cf<string, __optional_move_base_string_0> {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_optional_string_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut ParseResultHolder_optional_string)).value_
    }

    pub unsafe fn Cast_optional_AnnotationParameter(
        this: *mut Self,
    ) -> *mut __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0> {
        let _cmp: bool =
            CmpEQImpl_TypeId_TypeId(*ParseResultHolder_optional_AnnotationParameter_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut ParseResultHolder_optional_AnnotationParameter)).value_
    }

    pub unsafe fn Cast_optional_ClassBody_ptr(this: *mut Self) -> *mut __Cr_optional_15d95<*mut ClassBody> {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_optional_ClassBody_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut ClassBody>>)).value_
    }

    pub unsafe fn Cast_optional_Expression_ptr(this: *mut Self) -> *mut __Cr_optional_15d95<*mut Expression> {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_optional_Expression_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Expression>>)).value_
    }

    pub unsafe fn Cast_optional_Identifier_ptr(this: *mut Self) -> *mut __Cr_optional_15d95<*mut Identifier> {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_optional_Identifier_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Identifier>>)).value_
    }

    pub unsafe fn Cast_optional_ImplicitParameters(
        this: *mut Self,
    ) -> *mut __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0> {
        let _cmp: bool =
            CmpEQImpl_TypeId_TypeId(*ParseResultHolder_optional_ImplicitParameters_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut ParseResultHolder_optional_ImplicitParameters)).value_
    }

    pub unsafe fn Cast_optional_Statement_ptr(this: *mut Self) -> *mut __Cr_optional_15d95<*mut Statement> {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_optional_Statement_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Statement>>)).value_
    }

    pub unsafe fn Cast_optional_TypeExpression_ptr(this: *mut Self) -> *mut __Cr_optional_15d95<*mut TypeExpression> {
        let _cmp: bool =
            CmpEQImpl_TypeId_TypeId(*ParseResultHolder_optional_TypeExpression_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut TypeExpression>>)).value_
    }

    pub unsafe fn Cast_pair_string_JsonValue(this: *mut Self) -> *mut pair<string, JsonValue> {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_pair_string_JsonValue_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut ParseResultHolder_pair_string_JsonValue)).value_
    }

    pub unsafe fn Cast_string(this: *mut Self) -> *mut string {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_string_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<string>)).value_
    }

    pub unsafe fn Cast_vector_pair_string_JsonValue(this: *mut Self) -> *mut __Cr_vector_pair_string_JsonValue_37168 {
        let _cmp: bool =
            CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_pair_string_JsonValue_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<__Cr_vector_pair_string_JsonValue_37168>)).value_
    }

    pub unsafe fn Cast_vector_string(this: *mut Self) -> *mut vector_string {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_string_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_string>)).value_
    }

    pub unsafe fn Cast_vector_vector_Declaration_ptr(this: *mut Self) -> *mut vector_vector_Declaration_ptr {
        let _cmp: bool =
            CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_vector_Declaration_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_vector_Declaration_ptr>)).value_
    }

    pub unsafe fn Cast_vector_Annotation(this: *mut Self) -> *mut vector_Annotation {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_Annotation_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_Annotation>)).value_
    }

    pub unsafe fn Cast_vector_BitFieldDeclaration(this: *mut Self) -> *mut vector_BitFieldDeclaration {
        let _cmp: bool =
            CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_BitFieldDeclaration_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_BitFieldDeclaration>)).value_
    }

    pub unsafe fn Cast_vector_ClassFieldExpression(this: *mut Self) -> *mut vector_ClassFieldExpression {
        let _cmp: bool =
            CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_ClassFieldExpression_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_ClassFieldExpression>)).value_
    }

    pub unsafe fn Cast_vector_Declaration_ptr(this: *mut Self) -> *mut vector_Declaration_ptr {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_Declaration_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_Declaration_ptr>)).value_
    }

    pub unsafe fn Cast_vector_EnumEntry(this: *mut Self) -> *mut vector_EnumEntry {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_EnumEntry_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_EnumEntry>)).value_
    }

    pub unsafe fn Cast_vector_Expression_ptr(this: *mut Self) -> *mut __Cr_vector_Expression_ptr_8aae8 {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_Expression_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<__Cr_vector_Expression_ptr_8aae8>)).value_
    }

    pub unsafe fn Cast_GenericParameters(this: *mut Self) -> *mut GenericParameters {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_GenericParameters_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<GenericParameters>)).value_
    }

    pub unsafe fn Cast_LabelAndTypesVector(this: *mut Self) -> *mut LabelAndTypesVector {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_LabelAndTypesVector_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<LabelAndTypesVector>)).value_
    }

    pub unsafe fn Cast_vector_NameAndExpression(this: *mut Self) -> *mut vector_NameAndExpression {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_NameAndExpression_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_NameAndExpression>)).value_
    }

    pub unsafe fn Cast_vector_NameAndTypeExpression(this: *mut Self) -> *mut vector_NameAndTypeExpression {
        let _cmp: bool =
            CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_NameAndTypeExpression_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_NameAndTypeExpression>)).value_
    }

    pub unsafe fn Cast_vector_Statement_ptr(this: *mut Self) -> *mut __Cr_vector_Statement_ptr_8e4f4 {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_Statement_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<__Cr_vector_Statement_ptr_8e4f4>)).value_
    }

    pub unsafe fn Cast_vector_StructFieldExpression(this: *mut Self) -> *mut vector_StructFieldExpression {
        let _cmp: bool =
            CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_StructFieldExpression_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_StructFieldExpression>)).value_
    }

    pub unsafe fn Cast_vector_TryHandler_ptr(this: *mut Self) -> *mut vector_TryHandler_ptr {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_TryHandler_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_TryHandler_ptr>)).value_
    }

    pub unsafe fn Cast_vector_TypeExpression_ptr(this: *mut Self) -> *mut vector_TypeExpression_ptr {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_TypeExpression_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_TypeExpression_ptr>)).value_
    }

    pub unsafe fn Cast_vector_TypeswitchCase(this: *mut Self) -> *mut vector_TypeswitchCase {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_vector_TypeswitchCase_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<vector_TypeswitchCase>)).value_
    }

    pub unsafe fn Cast_JsonArray(this: *mut Self) -> *mut JsonArray {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_JsonArray_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<JsonArray>)).value_
    }

    pub unsafe fn Cast_IntegerLiteral(this: *mut Self) -> *mut IntegerLiteral {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_IntegerLiteral_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<IntegerLiteral>)).value_
    }

    pub unsafe fn Cast_Annotation(this: *mut Self) -> *mut Annotation {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_Annotation_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<Annotation>)).value_
    }

    pub unsafe fn Cast_AnnotationParameter(this: *mut Self) -> *mut AnnotationParameter {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_AnnotationParameter_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<AnnotationParameter>)).value_
    }

    pub unsafe fn Cast_BitFieldDeclaration(this: *mut Self) -> *mut BitFieldDeclaration {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_BitFieldDeclaration_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<BitFieldDeclaration>)).value_
    }

    pub unsafe fn Cast_ClassFieldExpression(this: *mut Self) -> *mut ClassFieldExpression {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_ClassFieldExpression_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<ClassFieldExpression>)).value_
    }

    pub unsafe fn Cast_Declaration_ptr(this: *mut Self) -> *mut *mut Declaration {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_Declaration_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<*mut Declaration>)).value_
    }

    pub unsafe fn Cast_EnumEntry(this: *mut Self) -> *mut EnumEntry {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_EnumEntry_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<EnumEntry>)).value_
    }

    pub unsafe fn Cast_Expression_ptr(this: *mut Self) -> *mut *mut Expression {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_Expression_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<*mut Expression>)).value_
    }

    pub unsafe fn Cast_ExpressionWithSource(this: *mut Self) -> *mut ExpressionWithSource {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_ExpressionWithSource_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<ExpressionWithSource>)).value_
    }

    pub unsafe fn Cast_GenericParameter(this: *mut Self) -> *mut GenericParameter {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_GenericParameter_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<GenericParameter>)).value_
    }

    pub unsafe fn Cast_Identifier_ptr(this: *mut Self) -> *mut *mut Identifier {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_Identifier_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<*mut Identifier>)).value_
    }

    pub unsafe fn Cast_ImplicitParameters(this: *mut Self) -> *mut ImplicitParameters {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_ImplicitParameters_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<ImplicitParameters>)).value_
    }

    pub unsafe fn Cast_IncrementDecrementOperator(this: *mut Self) -> *mut IncrementDecrementOperator {
        let _cmp: bool =
            CmpEQImpl_TypeId_TypeId(*ParseResultHolder_IncrementDecrementOperator_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_96bfb<i32>)).value_
    }

    pub unsafe fn Cast_LabelAndTypes(this: *mut Self) -> *mut LabelAndTypes {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_LabelAndTypes_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<LabelAndTypes>)).value_
    }

    pub unsafe fn Cast_NameAndExpression(this: *mut Self) -> *mut NameAndExpression {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_NameAndExpression_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<NameAndExpression>)).value_
    }

    pub unsafe fn Cast_NameAndTypeExpression(this: *mut Self) -> *mut NameAndTypeExpression {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_NameAndTypeExpression_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<NameAndTypeExpression>)).value_
    }

    pub unsafe fn Cast_ParameterList(this: *mut Self) -> *mut ParameterList {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_ParameterList_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<ParameterList>)).value_
    }

    pub unsafe fn Cast_Statement_ptr(this: *mut Self) -> *mut *mut Statement {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_Statement_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<*mut Statement>)).value_
    }

    pub unsafe fn Cast_StructFieldExpression(this: *mut Self) -> *mut StructFieldExpression {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_StructFieldExpression_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<StructFieldExpression>)).value_
    }

    pub unsafe fn Cast_TryHandler_ptr(this: *mut Self) -> *mut *mut TryHandler {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_TryHandler_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<*mut TryHandler>)).value_
    }

    pub unsafe fn Cast_TypeExpression_ptr(this: *mut Self) -> *mut *mut TypeExpression {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_TypeExpression_ptr_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<*mut TypeExpression>)).value_
    }

    pub unsafe fn Cast_TypeswitchCase(this: *mut Self) -> *mut TypeswitchCase {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_TypeswitchCase_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<TypeswitchCase>)).value_
    }

    pub unsafe fn Cast_JsonValue(this: *mut Self) -> *mut JsonValue {
        let _cmp: bool = CmpEQImpl_TypeId_TypeId(*ParseResultHolder_JsonValue_id.p(), (*this).type_id_);
        rt::check!(_cmp, V8_Fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut torque_ParseResultHolder_f5c2d<JsonValue>)).value_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResult {
    pub value_: unique_ptr_ParseResultHolderBase,
}

impl rt::Destroy for ParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseResult) { ParseResult::dtor(this) }
}

impl ParseResult {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { value_: unique_ptr_ParseResultHolderBase::new(&raw mut (*p1).value_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ParseResultHolderBase::__Cr_dtor_51096(&raw mut (*this).value_); }

    #[inline]
    pub unsafe fn new_bool(x: bool) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_96bfb<bool>>())
                    as *mut torque_ParseResultHolder_96bfb<bool>;

                torque_ParseResultHolder_96bfb::<bool>::ctor_bool(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_f64(x: f64) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<f64>>())
                    as *mut torque_ParseResultHolder_f5c2d<f64>;

                torque_ParseResultHolder_f5c2d::<f64>::ctor(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_i32(x: i32) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_96bfb<i32>>())
                    as *mut torque_ParseResultHolder_96bfb<i32>;

                torque_ParseResultHolder_96bfb::<i32>::ctor(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_optional_i32(x: __Cr_optional_15d95<i32>) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_96bfb<__Cr_optional_15d95<i32>>>())
                    as *mut torque_ParseResultHolder_96bfb<__Cr_optional_15d95<i32>>;

                torque_ParseResultHolder_96bfb::<__Cr_optional_15d95<i32>>::ctor_optional_i32(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_optional_string(x: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<ParseResultHolder_optional_string>())
                        as *mut ParseResultHolder_optional_string;

                    ParseResultHolder_optional_string::ctor_optional_string(p_1, {
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_a46c(
        x: *mut __Cr_optional_695cf<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>,
    ) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, __Cr_optional_695cf<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<ParseResultHolder_f7b6>()) as *mut ParseResultHolder_f7b6;

                    ParseResultHolder_f7b6::ctor_optional_vector_TypeExpression_ptr(p_1, {
                        __Cr_optional_695cf::<
                            vector_TypeExpression_ptr,
                            __optional_move_base_vector_TypeExpression_ptr_0,
                        >::__Cr_ctor_T_bdea5(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_optional_AnnotationParameter(
        x: *mut __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0>,
    ) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0>);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<ParseResultHolder_optional_AnnotationParameter>())
                        as *mut ParseResultHolder_optional_AnnotationParameter;

                    ParseResultHolder_optional_AnnotationParameter::ctor_optional_AnnotationParameter(p_1, {
                        __Cr_optional_695cf::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::ctor_optional_AnnotationParameter_ref(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_optional_ClassBody_ptr(x: __Cr_optional_15d95<*mut ClassBody>) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 =
                    rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut ClassBody>>>())
                        as *mut torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut ClassBody>>;

                torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut ClassBody>>::ctor_optional_ClassBody_ptr(
                    p_1, x,
                );
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_optional_Expression_ptr(x: __Cr_optional_15d95<*mut Expression>) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 =
                    rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Expression>>>())
                        as *mut torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Expression>>;

                torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut Expression>>::ctor_optional_Expression_ptr(
                    p_1, x,
                );
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_optional_Identifier_ptr(x: __Cr_optional_15d95<*mut Identifier>) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 =
                    rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Identifier>>>())
                        as *mut torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Identifier>>;

                torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut Identifier>>::ctor_optional_Identifier_ptr(
                    p_1, x,
                );
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_optional_ImplicitParameters(
        x: *mut __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>,
    ) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<ParseResultHolder_optional_ImplicitParameters>())
                        as *mut ParseResultHolder_optional_ImplicitParameters;

                    ParseResultHolder_optional_ImplicitParameters::ctor_optional_ImplicitParameters(p_1, {
                        __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::ctor_optional_ImplicitParameters_ref(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_optional_Statement_ptr(x: __Cr_optional_15d95<*mut Statement>) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 =
                    rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Statement>>>())
                        as *mut torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut Statement>>;

                torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut Statement>>::ctor_optional_Statement_ptr(
                    p_1, x,
                );
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_optional_TypeExpression_ptr(x: __Cr_optional_15d95<*mut TypeExpression>) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<
                    torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut TypeExpression>>,
                >())
                    as *mut torque_ParseResultHolder_f5c2d<__Cr_optional_15d95<*mut TypeExpression>>;

                torque_ParseResultHolder_f5c2d::<__Cr_optional_15d95<*mut TypeExpression>>::ctor_optional_TypeExpression_ptr(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_pair_string_JsonValue(x: *mut pair<string, JsonValue>) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, pair<string, JsonValue>);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<ParseResultHolder_pair_string_JsonValue>())
                        as *mut ParseResultHolder_pair_string_JsonValue;

                    ParseResultHolder_pair_string_JsonValue::ctor_pair_string_JsonValue(p_1, {
                        pair::<string, JsonValue>::__Cr_ctor_pair_string_JsonValue_ref_eccc6(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_string(x: *mut string) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, string);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<string>>())
                        as *mut torque_ParseResultHolder_f5c2d<string>;

                    torque_ParseResultHolder_f5c2d::<string>::ctor_string(p_1, {
                        string::__Cr_ctor_string_ref_c350e(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_pair_string_JsonValue(x: *mut __Cr_vector_pair_string_JsonValue_37168) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, __Cr_vector_pair_string_JsonValue_37168);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<
                        torque_ParseResultHolder_f5c2d<__Cr_vector_pair_string_JsonValue_37168>,
                    >())
                        as *mut torque_ParseResultHolder_f5c2d<__Cr_vector_pair_string_JsonValue_37168>;

                    torque_ParseResultHolder_f5c2d::<__Cr_vector_pair_string_JsonValue_37168>::ctor_vector_pair_string_JsonValue(p_1, {
                    *t_2.p() = __Cr_vector_pair_string_JsonValue_37168::__Cr_new_T_8c437(x);
                    t_2.live()
                });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_string(x: *mut vector_string) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_string);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_string>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_string>;

                    torque_ParseResultHolder_f5c2d::<vector_string>::ctor_vector_string(p_1, {
                        *t_2.p() = vector_string::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_vector_Declaration_ptr(x: *mut vector_vector_Declaration_ptr) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_vector_Declaration_ptr);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 =
                        rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_vector_Declaration_ptr>>())
                            as *mut torque_ParseResultHolder_f5c2d<vector_vector_Declaration_ptr>;

                    torque_ParseResultHolder_f5c2d::<vector_vector_Declaration_ptr>::ctor_vector_vector_Declaration_ptr(
                        p_1,
                        {
                            *t_2.p() = vector_vector_Declaration_ptr::__Cr_new_T_8c437(x);
                            t_2.live()
                        },
                    );
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_Annotation(x: *mut vector_Annotation) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_Annotation);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_Annotation>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_Annotation>;

                    torque_ParseResultHolder_f5c2d::<vector_Annotation>::ctor_vector_Annotation(p_1, {
                        *t_2.p() = vector_Annotation::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_BitFieldDeclaration(x: *mut vector_BitFieldDeclaration) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_BitFieldDeclaration);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_BitFieldDeclaration>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_BitFieldDeclaration>;

                    torque_ParseResultHolder_f5c2d::<vector_BitFieldDeclaration>::ctor_vector_BitFieldDeclaration(
                        p_1,
                        {
                            *t_2.p() = vector_BitFieldDeclaration::__Cr_new_T_8c437(x);
                            t_2.live()
                        },
                    );
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_ClassFieldExpression(x: *mut vector_ClassFieldExpression) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_ClassFieldExpression);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_ClassFieldExpression>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_ClassFieldExpression>;

                    torque_ParseResultHolder_f5c2d::<vector_ClassFieldExpression>::ctor_vector_ClassFieldExpression(
                        p_1,
                        {
                            *t_2.p() = vector_ClassFieldExpression::__Cr_new_T_8c437(x);
                            t_2.live()
                        },
                    );
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_Declaration_ptr(x: *mut vector_Declaration_ptr) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_Declaration_ptr);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_Declaration_ptr>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_Declaration_ptr>;

                    torque_ParseResultHolder_f5c2d::<vector_Declaration_ptr>::ctor_vector_Declaration_ptr(p_1, {
                        *t_2.p() = vector_Declaration_ptr::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_EnumEntry(x: *mut vector_EnumEntry) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_EnumEntry);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_EnumEntry>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_EnumEntry>;

                    torque_ParseResultHolder_f5c2d::<vector_EnumEntry>::ctor_vector_EnumEntry(p_1, {
                        *t_2.p() = vector_EnumEntry::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_Expression_ptr(x: *mut __Cr_vector_Expression_ptr_8aae8) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, __Cr_vector_Expression_ptr_8aae8);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 =
                        rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<__Cr_vector_Expression_ptr_8aae8>>())
                            as *mut torque_ParseResultHolder_f5c2d<__Cr_vector_Expression_ptr_8aae8>;

                    torque_ParseResultHolder_f5c2d::<__Cr_vector_Expression_ptr_8aae8>::ctor_vector_Expression_ptr(
                        p_1,
                        {
                            *t_2.p() = __Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(x);
                            t_2.live()
                        },
                    );
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_GenericParameters(x: *mut GenericParameters) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, GenericParameters);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<GenericParameters>>())
                        as *mut torque_ParseResultHolder_f5c2d<GenericParameters>;

                    torque_ParseResultHolder_f5c2d::<GenericParameters>::ctor_GenericParameters(p_1, {
                        *t_2.p() = GenericParameters::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_LabelAndTypesVector(x: *mut LabelAndTypesVector) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, LabelAndTypesVector);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<LabelAndTypesVector>>())
                        as *mut torque_ParseResultHolder_f5c2d<LabelAndTypesVector>;

                    torque_ParseResultHolder_f5c2d::<LabelAndTypesVector>::ctor_LabelAndTypesVector(p_1, {
                        *t_2.p() = LabelAndTypesVector::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_NameAndExpression(x: *mut vector_NameAndExpression) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_NameAndExpression);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_NameAndExpression>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_NameAndExpression>;

                    torque_ParseResultHolder_f5c2d::<vector_NameAndExpression>::ctor_vector_NameAndExpression(p_1, {
                        *t_2.p() = vector_NameAndExpression::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_NameAndTypeExpression(x: *mut vector_NameAndTypeExpression) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_NameAndTypeExpression);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_NameAndTypeExpression>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_NameAndTypeExpression>;

                    torque_ParseResultHolder_f5c2d::<vector_NameAndTypeExpression>::ctor_vector_NameAndTypeExpression(
                        p_1,
                        {
                            *t_2.p() = vector_NameAndTypeExpression::__Cr_new_T_8c437(x);
                            t_2.live()
                        },
                    );
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_Statement_ptr(x: *mut __Cr_vector_Statement_ptr_8e4f4) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, __Cr_vector_Statement_ptr_8e4f4);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 =
                        rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<__Cr_vector_Statement_ptr_8e4f4>>())
                            as *mut torque_ParseResultHolder_f5c2d<__Cr_vector_Statement_ptr_8e4f4>;

                    torque_ParseResultHolder_f5c2d::<__Cr_vector_Statement_ptr_8e4f4>::ctor_vector_Statement_ptr(
                        p_1,
                        {
                            *t_2.p() = __Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(x);
                            t_2.live()
                        },
                    );
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_StructFieldExpression(x: *mut vector_StructFieldExpression) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_StructFieldExpression);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_StructFieldExpression>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_StructFieldExpression>;

                    torque_ParseResultHolder_f5c2d::<vector_StructFieldExpression>::ctor_vector_StructFieldExpression(
                        p_1,
                        {
                            *t_2.p() = vector_StructFieldExpression::__Cr_new_T_8c437(x);
                            t_2.live()
                        },
                    );
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_TryHandler_ptr(x: *mut vector_TryHandler_ptr) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_TryHandler_ptr);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_TryHandler_ptr>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_TryHandler_ptr>;

                    torque_ParseResultHolder_f5c2d::<vector_TryHandler_ptr>::ctor_vector_TryHandler_ptr(p_1, {
                        *t_2.p() = vector_TryHandler_ptr::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_TypeExpression_ptr(x: *mut vector_TypeExpression_ptr) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_TypeExpression_ptr);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_TypeExpression_ptr>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_TypeExpression_ptr>;

                    torque_ParseResultHolder_f5c2d::<vector_TypeExpression_ptr>::ctor_vector_TypeExpression_ptr(p_1, {
                        *t_2.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_vector_TypeswitchCase(x: *mut vector_TypeswitchCase) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, vector_TypeswitchCase);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<vector_TypeswitchCase>>())
                        as *mut torque_ParseResultHolder_f5c2d<vector_TypeswitchCase>;

                    torque_ParseResultHolder_f5c2d::<vector_TypeswitchCase>::ctor_vector_TypeswitchCase(p_1, {
                        *t_2.p() = vector_TypeswitchCase::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_JsonArray(x: *mut JsonArray) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, JsonArray);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<JsonArray>>())
                        as *mut torque_ParseResultHolder_f5c2d<JsonArray>;

                    torque_ParseResultHolder_f5c2d::<JsonArray>::ctor_JsonArray(p_1, {
                        *t_2.p() = JsonArray::__Cr_new_T_8c437(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_IntegerLiteral(x: IntegerLiteral) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<IntegerLiteral>>())
                    as *mut torque_ParseResultHolder_f5c2d<IntegerLiteral>;

                torque_ParseResultHolder_f5c2d::<IntegerLiteral>::ctor_IntegerLiteral(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_Annotation(x: *mut Annotation) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, Annotation);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<Annotation>>())
                        as *mut torque_ParseResultHolder_f5c2d<Annotation>;

                    torque_ParseResultHolder_f5c2d::<Annotation>::ctor_Annotation(p_1, {
                        Annotation::ctor(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_AnnotationParameter(x: *mut AnnotationParameter) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, AnnotationParameter);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<AnnotationParameter>>())
                        as *mut torque_ParseResultHolder_f5c2d<AnnotationParameter>;

                    torque_ParseResultHolder_f5c2d::<AnnotationParameter>::ctor_AnnotationParameter(p_1, {
                        AnnotationParameter::torque_ctor_AnnotationParameter_ref_89cdd(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_BitFieldDeclaration(x: BitFieldDeclaration) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<BitFieldDeclaration>>())
                    as *mut torque_ParseResultHolder_f5c2d<BitFieldDeclaration>;

                torque_ParseResultHolder_f5c2d::<BitFieldDeclaration>::ctor_BitFieldDeclaration(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_ClassFieldExpression(x: *mut ClassFieldExpression) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, ClassFieldExpression);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<ClassFieldExpression>>())
                        as *mut torque_ParseResultHolder_f5c2d<ClassFieldExpression>;

                    torque_ParseResultHolder_f5c2d::<ClassFieldExpression>::ctor_ClassFieldExpression(p_1, {
                        *t_2.p() = ClassFieldExpression::new(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_Declaration_ptr(x: *mut Declaration) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<*mut Declaration>>())
                    as *mut torque_ParseResultHolder_f5c2d<*mut Declaration>;

                torque_ParseResultHolder_f5c2d::<*mut Declaration>::ctor_Declaration_ptr(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_EnumEntry(x: *mut EnumEntry) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, EnumEntry);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<EnumEntry>>())
                        as *mut torque_ParseResultHolder_f5c2d<EnumEntry>;

                    torque_ParseResultHolder_f5c2d::<EnumEntry>::ctor_EnumEntry(p_1, {
                        EnumEntry::ctor(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_Expression_ptr(x: *mut Expression) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<*mut Expression>>())
                    as *mut torque_ParseResultHolder_f5c2d<*mut Expression>;

                torque_ParseResultHolder_f5c2d::<*mut Expression>::ctor_Expression_ptr(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_ExpressionWithSource(x: *mut ExpressionWithSource) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, ExpressionWithSource);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<ExpressionWithSource>>())
                        as *mut torque_ParseResultHolder_f5c2d<ExpressionWithSource>;

                    torque_ParseResultHolder_f5c2d::<ExpressionWithSource>::ctor_ExpressionWithSource(p_1, {
                        ExpressionWithSource::ctor(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_GenericParameter(x: GenericParameter) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<GenericParameter>>())
                    as *mut torque_ParseResultHolder_f5c2d<GenericParameter>;

                torque_ParseResultHolder_f5c2d::<GenericParameter>::ctor_GenericParameter(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_Identifier_ptr(x: *mut Identifier) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<*mut Identifier>>())
                    as *mut torque_ParseResultHolder_f5c2d<*mut Identifier>;

                torque_ParseResultHolder_f5c2d::<*mut Identifier>::ctor_Identifier_ptr(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_ImplicitParameters(x: *mut ImplicitParameters) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, ImplicitParameters);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<ImplicitParameters>>())
                        as *mut torque_ParseResultHolder_f5c2d<ImplicitParameters>;

                    torque_ParseResultHolder_f5c2d::<ImplicitParameters>::ctor_ImplicitParameters(p_1, {
                        *t_2.p() = ImplicitParameters::new(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_IncrementDecrementOperator(x: IncrementDecrementOperator) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_96bfb<i32>>())
                    as *mut torque_ParseResultHolder_96bfb<i32>;

                torque_ParseResultHolder_96bfb::<i32>::ctor_IncrementDecrementOperator(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_LabelAndTypes(x: *mut LabelAndTypes) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, LabelAndTypes);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<LabelAndTypes>>())
                        as *mut torque_ParseResultHolder_f5c2d<LabelAndTypes>;

                    torque_ParseResultHolder_f5c2d::<LabelAndTypes>::ctor_LabelAndTypes(p_1, {
                        *t_2.p() = LabelAndTypes::new(x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_NameAndExpression(x: NameAndExpression) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<NameAndExpression>>())
                    as *mut torque_ParseResultHolder_f5c2d<NameAndExpression>;

                torque_ParseResultHolder_f5c2d::<NameAndExpression>::ctor_NameAndExpression(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_NameAndTypeExpression(x: NameAndTypeExpression) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<NameAndTypeExpression>>())
                    as *mut torque_ParseResultHolder_f5c2d<NameAndTypeExpression>;

                torque_ParseResultHolder_f5c2d::<NameAndTypeExpression>::ctor_NameAndTypeExpression(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_ParameterList(x: *mut ParameterList) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, ParameterList);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<ParameterList>>())
                        as *mut torque_ParseResultHolder_f5c2d<ParameterList>;

                    torque_ParseResultHolder_f5c2d::<ParameterList>::ctor_ParameterList(p_1, {
                        ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_Statement_ptr(x: *mut Statement) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<*mut Statement>>())
                    as *mut torque_ParseResultHolder_f5c2d<*mut Statement>;

                torque_ParseResultHolder_f5c2d::<*mut Statement>::ctor_Statement_ptr(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_StructFieldExpression(x: StructFieldExpression) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<StructFieldExpression>>())
                    as *mut torque_ParseResultHolder_f5c2d<StructFieldExpression>;

                torque_ParseResultHolder_f5c2d::<StructFieldExpression>::ctor_StructFieldExpression(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_TryHandler_ptr(x: *mut TryHandler) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<*mut TryHandler>>())
                    as *mut torque_ParseResultHolder_f5c2d<*mut TryHandler>;

                torque_ParseResultHolder_f5c2d::<*mut TryHandler>::ctor_TryHandler_ptr(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_TypeExpression_ptr(x: *mut TypeExpression) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<*mut TypeExpression>>())
                    as *mut torque_ParseResultHolder_f5c2d<*mut TypeExpression>;

                torque_ParseResultHolder_f5c2d::<*mut TypeExpression>::ctor_TypeExpression_ptr(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_TypeswitchCase(x: TypeswitchCase) -> Self {
        Self {
            value_: unique_ptr_ParseResultHolderBase::new_165({
                let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<TypeswitchCase>>())
                    as *mut torque_ParseResultHolder_f5c2d<TypeswitchCase>;

                torque_ParseResultHolder_f5c2d::<TypeswitchCase>::ctor_TypeswitchCase(p_1, x);
                p_1
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn new_JsonValue(x: *mut JsonValue) -> Self {
        Self {
            value_: {
                rt::temp!(t_2, JsonValue);
                unique_ptr_ParseResultHolderBase::new_165({
                    let p_1 = rt::operator_new(size_of::<torque_ParseResultHolder_f5c2d<JsonValue>>())
                        as *mut torque_ParseResultHolder_f5c2d<JsonValue>;

                    torque_ParseResultHolder_f5c2d::<JsonValue>::ctor_JsonValue(p_1, {
                        JsonValue::ctor_JsonValue_ref(t_2.p(), x);
                        t_2.live()
                    });
                    p_1
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn Cast_Declaration_ptr(this: *mut Self) -> *mut *mut Declaration {
        ParseResultHolderBase::Cast_Declaration_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_bool(this: *mut Self) -> *mut bool {
        ParseResultHolderBase::Cast_bool((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_f64(this: *mut Self) -> *mut f64 { ParseResultHolderBase::Cast_f64((*this).value_.op_arrow()) }

    #[inline]
    pub unsafe fn Cast_i32(this: *mut Self) -> *mut i32 { ParseResultHolderBase::Cast_i32((*this).value_.op_arrow()) }

    #[inline]
    pub unsafe fn Cast_optional_i32(this: *mut Self) -> *mut __Cr_optional_15d95<i32> {
        ParseResultHolderBase::Cast_optional_i32((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_optional_string(
        this: *mut Self,
    ) -> *mut __Cr_optional_695cf<string, __optional_move_base_string_0> {
        ParseResultHolderBase::Cast_optional_string((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_optional_AnnotationParameter(
        this: *mut Self,
    ) -> *mut __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0> {
        ParseResultHolderBase::Cast_optional_AnnotationParameter((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_optional_ClassBody_ptr(this: *mut Self) -> *mut __Cr_optional_15d95<*mut ClassBody> {
        ParseResultHolderBase::Cast_optional_ClassBody_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_optional_Expression_ptr(this: *mut Self) -> *mut __Cr_optional_15d95<*mut Expression> {
        ParseResultHolderBase::Cast_optional_Expression_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_optional_Identifier_ptr(this: *mut Self) -> *mut __Cr_optional_15d95<*mut Identifier> {
        ParseResultHolderBase::Cast_optional_Identifier_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_optional_ImplicitParameters(
        this: *mut Self,
    ) -> *mut __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0> {
        ParseResultHolderBase::Cast_optional_ImplicitParameters((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_optional_Statement_ptr(this: *mut Self) -> *mut __Cr_optional_15d95<*mut Statement> {
        ParseResultHolderBase::Cast_optional_Statement_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_optional_TypeExpression_ptr(this: *mut Self) -> *mut __Cr_optional_15d95<*mut TypeExpression> {
        ParseResultHolderBase::Cast_optional_TypeExpression_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_pair_string_JsonValue(this: *mut Self) -> *mut pair<string, JsonValue> {
        ParseResultHolderBase::Cast_pair_string_JsonValue((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_string_144(this: *mut Self) -> *mut string {
        ParseResultHolderBase::Cast_string((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_pair_string_JsonValue(this: *mut Self) -> *mut __Cr_vector_pair_string_JsonValue_37168 {
        ParseResultHolderBase::Cast_vector_pair_string_JsonValue((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_string(this: *mut Self) -> *mut vector_string {
        ParseResultHolderBase::Cast_vector_string((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_vector_Declaration_ptr(this: *mut Self) -> *mut vector_vector_Declaration_ptr {
        ParseResultHolderBase::Cast_vector_vector_Declaration_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_Annotation(this: *mut Self) -> *mut vector_Annotation {
        ParseResultHolderBase::Cast_vector_Annotation((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_BitFieldDeclaration(this: *mut Self) -> *mut vector_BitFieldDeclaration {
        ParseResultHolderBase::Cast_vector_BitFieldDeclaration((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_ClassFieldExpression(this: *mut Self) -> *mut vector_ClassFieldExpression {
        ParseResultHolderBase::Cast_vector_ClassFieldExpression((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_Declaration_ptr(this: *mut Self) -> *mut vector_Declaration_ptr {
        ParseResultHolderBase::Cast_vector_Declaration_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_EnumEntry(this: *mut Self) -> *mut vector_EnumEntry {
        ParseResultHolderBase::Cast_vector_EnumEntry((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_Expression_ptr(this: *mut Self) -> *mut __Cr_vector_Expression_ptr_8aae8 {
        ParseResultHolderBase::Cast_vector_Expression_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_GenericParameters(this: *mut Self) -> *mut GenericParameters {
        ParseResultHolderBase::Cast_GenericParameters((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_LabelAndTypesVector(this: *mut Self) -> *mut LabelAndTypesVector {
        ParseResultHolderBase::Cast_LabelAndTypesVector((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_NameAndExpression(this: *mut Self) -> *mut vector_NameAndExpression {
        ParseResultHolderBase::Cast_vector_NameAndExpression((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_NameAndTypeExpression(this: *mut Self) -> *mut vector_NameAndTypeExpression {
        ParseResultHolderBase::Cast_vector_NameAndTypeExpression((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_Statement_ptr(this: *mut Self) -> *mut __Cr_vector_Statement_ptr_8e4f4 {
        ParseResultHolderBase::Cast_vector_Statement_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_StructFieldExpression(this: *mut Self) -> *mut vector_StructFieldExpression {
        ParseResultHolderBase::Cast_vector_StructFieldExpression((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_TryHandler_ptr(this: *mut Self) -> *mut vector_TryHandler_ptr {
        ParseResultHolderBase::Cast_vector_TryHandler_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_TypeExpression_ptr(this: *mut Self) -> *mut vector_TypeExpression_ptr {
        ParseResultHolderBase::Cast_vector_TypeExpression_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_vector_TypeswitchCase(this: *mut Self) -> *mut vector_TypeswitchCase {
        ParseResultHolderBase::Cast_vector_TypeswitchCase((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_JsonArray(this: *mut Self) -> *mut JsonArray {
        ParseResultHolderBase::Cast_JsonArray((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_IntegerLiteral(this: *mut Self) -> *mut IntegerLiteral {
        ParseResultHolderBase::Cast_IntegerLiteral((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_Annotation(this: *mut Self) -> *mut Annotation {
        ParseResultHolderBase::Cast_Annotation((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_AnnotationParameter(this: *mut Self) -> *mut AnnotationParameter {
        ParseResultHolderBase::Cast_AnnotationParameter((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_BitFieldDeclaration(this: *mut Self) -> *mut BitFieldDeclaration {
        ParseResultHolderBase::Cast_BitFieldDeclaration((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_ClassFieldExpression(this: *mut Self) -> *mut ClassFieldExpression {
        ParseResultHolderBase::Cast_ClassFieldExpression((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_Declaration_ptr_144(this: *mut Self) -> *mut *mut Declaration {
        ParseResultHolderBase::Cast_Declaration_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_EnumEntry(this: *mut Self) -> *mut EnumEntry {
        ParseResultHolderBase::Cast_EnumEntry((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_Expression_ptr(this: *mut Self) -> *mut *mut Expression {
        ParseResultHolderBase::Cast_Expression_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_ExpressionWithSource(this: *mut Self) -> *mut ExpressionWithSource {
        ParseResultHolderBase::Cast_ExpressionWithSource((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_GenericParameter(this: *mut Self) -> *mut GenericParameter {
        ParseResultHolderBase::Cast_GenericParameter((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_Identifier_ptr(this: *mut Self) -> *mut *mut Identifier {
        ParseResultHolderBase::Cast_Identifier_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_ImplicitParameters(this: *mut Self) -> *mut ImplicitParameters {
        ParseResultHolderBase::Cast_ImplicitParameters((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_IncrementDecrementOperator(this: *mut Self) -> *mut IncrementDecrementOperator {
        ParseResultHolderBase::Cast_IncrementDecrementOperator((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_LabelAndTypes(this: *mut Self) -> *mut LabelAndTypes {
        ParseResultHolderBase::Cast_LabelAndTypes((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_NameAndExpression(this: *mut Self) -> *mut NameAndExpression {
        ParseResultHolderBase::Cast_NameAndExpression((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_NameAndTypeExpression(this: *mut Self) -> *mut NameAndTypeExpression {
        ParseResultHolderBase::Cast_NameAndTypeExpression((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_ParameterList(this: *mut Self) -> *mut ParameterList {
        ParseResultHolderBase::Cast_ParameterList((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_Statement_ptr(this: *mut Self) -> *mut *mut Statement {
        ParseResultHolderBase::Cast_Statement_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_StructFieldExpression(this: *mut Self) -> *mut StructFieldExpression {
        ParseResultHolderBase::Cast_StructFieldExpression((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_TryHandler_ptr(this: *mut Self) -> *mut *mut TryHandler {
        ParseResultHolderBase::Cast_TryHandler_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_TypeExpression_ptr(this: *mut Self) -> *mut *mut TypeExpression {
        ParseResultHolderBase::Cast_TypeExpression_ptr((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_TypeswitchCase(this: *mut Self) -> *mut TypeswitchCase {
        ParseResultHolderBase::Cast_TypeswitchCase((*this).value_.op_arrow())
    }

    #[inline]
    pub unsafe fn Cast_JsonValue(this: *mut Self) -> *mut JsonValue {
        ParseResultHolderBase::Cast_JsonValue((*this).value_.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchedInput {
    pub begin: *const i8,
    pub end: *const i8,
    pub pos: SourcePosition,
}

impl MatchedInput {
    #[inline]
    pub unsafe fn new(begin: *const i8, end: *const i8, pos: SourcePosition) -> Self { Self { begin, end, pos } }

    #[inline]
    pub unsafe fn ToString(ret: *mut string, this: *const Self) {
        string::ctor_const_i8_ptr_0(ret, (*this).begin, (*this).end, rt::zeroed!(allocator<i8>));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultIterator {
    pub results_: vector_ParseResult,
    pub i_: usize,
    pub matched_input_: MatchedInput,
}

impl rt::Destroy for ParseResultIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseResultIterator) { ParseResultIterator::dtor(this) }
}

impl ParseResultIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_ParseResult::__Cr_dtor_4071e(&raw mut (*this).results_); }

    #[inline]
    pub unsafe fn new(results: *mut vector_ParseResult, matched_input: MatchedInput) -> Self {
        Self { results_: vector_ParseResult::__Cr_new_T_8c437(results), i_: 0, matched_input_: matched_input }
    }

    #[inline]
    pub unsafe fn Next(this: *mut Self) -> ParseResult {
        let _cmp: bool = CmpLTImpl_usize_usize((*this).i_, vector_ParseResult::size(&raw const (*this).results_));
        rt::check!(_cmp, V8_Fatal, c"i_ < results_.size()");
        ParseResult::new(vector_ParseResult::op_index(&raw mut (*this).results_, {
            let v_1 = (*this).i_;
            (*this).i_ = v_1.wrapping_add(1);
            v_1
        }))
    }

    #[inline]
    pub unsafe fn NextAs_bool(this: *mut Self) -> bool { *ParseResult::Cast_bool(&mut rt::scoped(Self::Next(this)).0) }

    #[inline]
    pub unsafe fn NextAs_f64(this: *mut Self) -> f64 { *ParseResult::Cast_f64(&mut rt::scoped(Self::Next(this)).0) }

    #[inline]
    pub unsafe fn NextAs_i32(this: *mut Self) -> i32 { *ParseResult::Cast_i32(&mut rt::scoped(Self::Next(this)).0) }

    #[inline]
    pub unsafe fn NextAs_optional_i32(this: *mut Self) -> __Cr_optional_15d95<i32> {
        *ParseResult::Cast_optional_i32(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_optional_string(
        ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        this: *mut Self,
    ) {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
            ret,
            ParseResult::Cast_optional_string(&mut rt::scoped(Self::Next(this)).0),
        );
    }

    #[inline]
    pub unsafe fn NextAs_optional_AnnotationParameter(
        ret: *mut __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0>,
        this: *mut Self,
    ) {
        __Cr_optional_695cf::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::ctor_optional_AnnotationParameter_ref(ret, ParseResult::Cast_optional_AnnotationParameter(&mut rt::scoped(Self::Next(this)).0));
    }

    #[inline]
    pub unsafe fn NextAs_optional_ClassBody_ptr(this: *mut Self) -> __Cr_optional_15d95<*mut ClassBody> {
        *ParseResult::Cast_optional_ClassBody_ptr(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_optional_Expression_ptr(this: *mut Self) -> __Cr_optional_15d95<*mut Expression> {
        *ParseResult::Cast_optional_Expression_ptr(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_optional_Identifier_ptr(this: *mut Self) -> __Cr_optional_15d95<*mut Identifier> {
        *ParseResult::Cast_optional_Identifier_ptr(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_optional_ImplicitParameters(
        ret: *mut __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>,
        this: *mut Self,
    ) {
        __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::ctor_optional_ImplicitParameters_ref(ret, ParseResult::Cast_optional_ImplicitParameters(&mut rt::scoped(Self::Next(this)).0));
    }

    #[inline]
    pub unsafe fn NextAs_optional_Statement_ptr(this: *mut Self) -> __Cr_optional_15d95<*mut Statement> {
        *ParseResult::Cast_optional_Statement_ptr(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_optional_TypeExpression_ptr(this: *mut Self) -> __Cr_optional_15d95<*mut TypeExpression> {
        *ParseResult::Cast_optional_TypeExpression_ptr(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_pair_string_JsonValue(ret: *mut pair<string, JsonValue>, this: *mut Self) {
        pair::<string, JsonValue>::__Cr_ctor_pair_string_JsonValue_ref_eccc6(
            ret,
            ParseResult::Cast_pair_string_JsonValue(&mut rt::scoped(Self::Next(this)).0),
        );
    }

    #[inline]
    pub unsafe fn NextAs_string(ret: *mut string, this: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(ret, ParseResult::Cast_string_144(&mut rt::scoped(Self::Next(this)).0));
    }

    #[inline]
    pub unsafe fn NextAs_vector_pair_string_JsonValue(
        ret: *mut __Cr_vector_pair_string_JsonValue_37168,
        this: *mut Self,
    ) {
        *ret = {
            __Cr_vector_pair_string_JsonValue_37168::__Cr_new_T_8c437(ParseResult::Cast_vector_pair_string_JsonValue(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_string(ret: *mut vector_string, this: *mut Self) {
        *ret =
            { vector_string::__Cr_new_T_8c437(ParseResult::Cast_vector_string(&mut rt::scoped(Self::Next(this)).0)) };
    }

    #[inline]
    pub unsafe fn NextAs_vector_vector_Declaration_ptr(ret: *mut vector_vector_Declaration_ptr, this: *mut Self) {
        *ret = {
            vector_vector_Declaration_ptr::__Cr_new_T_8c437(ParseResult::Cast_vector_vector_Declaration_ptr(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_Annotation(ret: *mut vector_Annotation, this: *mut Self) {
        *ret = {
            vector_Annotation::__Cr_new_T_8c437(ParseResult::Cast_vector_Annotation(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_BitFieldDeclaration(ret: *mut vector_BitFieldDeclaration, this: *mut Self) {
        *ret = {
            vector_BitFieldDeclaration::__Cr_new_T_8c437(ParseResult::Cast_vector_BitFieldDeclaration(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_ClassFieldExpression(ret: *mut vector_ClassFieldExpression, this: *mut Self) {
        *ret = {
            vector_ClassFieldExpression::__Cr_new_T_8c437(ParseResult::Cast_vector_ClassFieldExpression(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_Declaration_ptr(ret: *mut vector_Declaration_ptr, this: *mut Self) {
        *ret = {
            vector_Declaration_ptr::__Cr_new_T_8c437(ParseResult::Cast_vector_Declaration_ptr(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_EnumEntry(ret: *mut vector_EnumEntry, this: *mut Self) {
        *ret = {
            vector_EnumEntry::__Cr_new_T_8c437(ParseResult::Cast_vector_EnumEntry(&mut rt::scoped(Self::Next(this)).0))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_Expression_ptr(ret: *mut __Cr_vector_Expression_ptr_8aae8, this: *mut Self) {
        *ret = {
            __Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(ParseResult::Cast_vector_Expression_ptr(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_GenericParameters(ret: *mut GenericParameters, this: *mut Self) {
        *ret = {
            GenericParameters::__Cr_new_T_8c437(ParseResult::Cast_GenericParameters(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_LabelAndTypesVector(ret: *mut LabelAndTypesVector, this: *mut Self) {
        *ret = {
            LabelAndTypesVector::__Cr_new_T_8c437(ParseResult::Cast_LabelAndTypesVector(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_NameAndExpression(ret: *mut vector_NameAndExpression, this: *mut Self) {
        *ret = {
            vector_NameAndExpression::__Cr_new_T_8c437(ParseResult::Cast_vector_NameAndExpression(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_NameAndTypeExpression(ret: *mut vector_NameAndTypeExpression, this: *mut Self) {
        *ret = {
            vector_NameAndTypeExpression::__Cr_new_T_8c437(ParseResult::Cast_vector_NameAndTypeExpression(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_Statement_ptr(ret: *mut __Cr_vector_Statement_ptr_8e4f4, this: *mut Self) {
        *ret = {
            __Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(ParseResult::Cast_vector_Statement_ptr(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_StructFieldExpression(ret: *mut vector_StructFieldExpression, this: *mut Self) {
        *ret = {
            vector_StructFieldExpression::__Cr_new_T_8c437(ParseResult::Cast_vector_StructFieldExpression(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_TryHandler_ptr(ret: *mut vector_TryHandler_ptr, this: *mut Self) {
        *ret = {
            vector_TryHandler_ptr::__Cr_new_T_8c437(ParseResult::Cast_vector_TryHandler_ptr(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_TypeExpression_ptr(ret: *mut vector_TypeExpression_ptr, this: *mut Self) {
        *ret = {
            vector_TypeExpression_ptr::__Cr_new_T_8c437(ParseResult::Cast_vector_TypeExpression_ptr(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_vector_TypeswitchCase(ret: *mut vector_TypeswitchCase, this: *mut Self) {
        *ret = {
            vector_TypeswitchCase::__Cr_new_T_8c437(ParseResult::Cast_vector_TypeswitchCase(
                &mut rt::scoped(Self::Next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn NextAs_JsonArray(ret: *mut JsonArray, this: *mut Self) {
        *ret = { JsonArray::__Cr_new_T_8c437(ParseResult::Cast_JsonArray(&mut rt::scoped(Self::Next(this)).0)) };
    }

    #[inline]
    pub unsafe fn NextAs_IntegerLiteral(this: *mut Self) -> IntegerLiteral {
        *ParseResult::Cast_IntegerLiteral(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_Annotation(ret: *mut Annotation, this: *mut Self) {
        Annotation::ctor(ret, ParseResult::Cast_Annotation(&mut rt::scoped(Self::Next(this)).0));
    }

    #[inline]
    pub unsafe fn NextAs_AnnotationParameter(ret: *mut AnnotationParameter, this: *mut Self) {
        AnnotationParameter::torque_ctor_AnnotationParameter_ref_89cdd(
            ret,
            ParseResult::Cast_AnnotationParameter(&mut rt::scoped(Self::Next(this)).0),
        );
    }

    #[inline]
    pub unsafe fn NextAs_BitFieldDeclaration(this: *mut Self) -> BitFieldDeclaration {
        *ParseResult::Cast_BitFieldDeclaration(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_ClassFieldExpression(ret: *mut ClassFieldExpression, this: *mut Self) {
        *ret =
            { ClassFieldExpression::new(ParseResult::Cast_ClassFieldExpression(&mut rt::scoped(Self::Next(this)).0)) };
    }

    #[inline]
    pub unsafe fn NextAs_Declaration_ptr(this: *mut Self) -> *mut Declaration {
        *ParseResult::Cast_Declaration_ptr_144(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_EnumEntry(ret: *mut EnumEntry, this: *mut Self) {
        EnumEntry::ctor(ret, ParseResult::Cast_EnumEntry(&mut rt::scoped(Self::Next(this)).0));
    }

    #[inline]
    pub unsafe fn NextAs_Expression_ptr(this: *mut Self) -> *mut Expression {
        *ParseResult::Cast_Expression_ptr(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_ExpressionWithSource(ret: *mut ExpressionWithSource, this: *mut Self) {
        ExpressionWithSource::ctor(ret, ParseResult::Cast_ExpressionWithSource(&mut rt::scoped(Self::Next(this)).0));
    }

    #[inline]
    pub unsafe fn NextAs_GenericParameter(this: *mut Self) -> GenericParameter {
        *ParseResult::Cast_GenericParameter(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_Identifier_ptr(this: *mut Self) -> *mut Identifier {
        *ParseResult::Cast_Identifier_ptr(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_ImplicitParameters(ret: *mut ImplicitParameters, this: *mut Self) {
        *ret = { ImplicitParameters::new(ParseResult::Cast_ImplicitParameters(&mut rt::scoped(Self::Next(this)).0)) };
    }

    #[inline]
    pub unsafe fn NextAs_IncrementDecrementOperator(this: *mut Self) -> IncrementDecrementOperator {
        *ParseResult::Cast_IncrementDecrementOperator(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_LabelAndTypes(ret: *mut LabelAndTypes, this: *mut Self) {
        *ret = { LabelAndTypes::new(ParseResult::Cast_LabelAndTypes(&mut rt::scoped(Self::Next(this)).0)) };
    }

    #[inline]
    pub unsafe fn NextAs_NameAndExpression(this: *mut Self) -> NameAndExpression {
        *ParseResult::Cast_NameAndExpression(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_NameAndTypeExpression(this: *mut Self) -> NameAndTypeExpression {
        *ParseResult::Cast_NameAndTypeExpression(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_ParameterList(ret: *mut ParameterList, this: *mut Self) {
        ParameterList::torque_ctor_ParameterList_ref_52ac9(
            ret,
            ParseResult::Cast_ParameterList(&mut rt::scoped(Self::Next(this)).0),
        );
    }

    #[inline]
    pub unsafe fn NextAs_Statement_ptr(this: *mut Self) -> *mut Statement {
        *ParseResult::Cast_Statement_ptr(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_StructFieldExpression(this: *mut Self) -> StructFieldExpression {
        *ParseResult::Cast_StructFieldExpression(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_TryHandler_ptr(this: *mut Self) -> *mut TryHandler {
        *ParseResult::Cast_TryHandler_ptr(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_TypeExpression_ptr(this: *mut Self) -> *mut TypeExpression {
        *ParseResult::Cast_TypeExpression_ptr(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_TypeswitchCase(this: *mut Self) -> TypeswitchCase {
        *ParseResult::Cast_TypeswitchCase(&mut rt::scoped(Self::Next(this)).0)
    }

    #[inline]
    pub unsafe fn NextAs_JsonValue(ret: *mut JsonValue, this: *mut Self) {
        JsonValue::ctor_JsonValue_ref(ret, ParseResult::Cast_JsonValue(&mut rt::scoped(Self::Next(this)).0));
    }

    #[inline]
    pub unsafe fn HasNext(this: *const Self) -> bool {
        (*this).i_ < vector_ParseResult::size(&raw const (*this).results_)
    }

    #[inline]
    pub unsafe fn matched_input(this: *const Self) -> *const MatchedInput { &raw const (*this).matched_input_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LexerResult {
    pub token_symbols: vector_Symbol_ptr,
    pub token_contents: vector_MatchedInput,
}

impl rt::Destroy for LexerResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut LexerResult) { LexerResult::dtor(this) }
}

impl LexerResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { token_symbols: vector_Symbol_ptr::new(), token_contents: vector_MatchedInput::new() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_MatchedInput::__Cr_dtor_29b11(&raw mut (*this).token_contents);
        vector_Symbol_ptr::__Cr_dtor_29b11(&raw mut (*this).token_symbols);
    }
}

#[inline]
pub unsafe fn DefaultAction(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    child_results: *mut ParseResultIterator,
) {
    if !ParseResultIterator::HasNext(child_results) {
        *ret =
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    *ret = {
        __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
            &mut rt::scoped(ParseResultIterator::Next(child_results)).0,
        )
    };
}

#[inline]
pub unsafe fn AsSingletonVector_Declaration_ptr_9437() -> Option<
    unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
> {
    AsSingletonVector_Lambda::torque_to_fn_const_a991c(&AsSingletonVector_Lambda { _empty: 0 })
}

#[inline]
pub unsafe fn AsSingletonVector_Declaration_ptr_9706() -> Option<
    unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
> {
    AsSingletonVector_Lambda::torque_to_fn_const_53ffb(&AsSingletonVector_Lambda { _empty: 0 })
}

#[inline]
pub unsafe fn AsSingletonVector_Declaration_ptr_a44e() -> Option<
    unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
> {
    AsSingletonVector_Lambda::torque_to_fn_const_c1ab9(&AsSingletonVector_Lambda { _empty: 0 })
}

#[inline]
pub unsafe fn AsSingletonVector_Declaration_ptr_a709() -> Option<
    unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
> {
    AsSingletonVector_Lambda::torque_to_fn_const_00b97(&AsSingletonVector_Lambda { _empty: 0 })
}

#[inline]
pub unsafe fn AsSingletonVector_Declaration_ptr_9b49() -> Option<
    unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
> {
    AsSingletonVector_Lambda::torque_to_fn_const_c2f20(&AsSingletonVector_Lambda { _empty: 0 })
}

#[inline]
pub unsafe fn AsSingletonVector_Declaration_ptr_4c8c() -> Option<
    unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
> {
    AsSingletonVector_Lambda::torque_to_fn_const_11253(&AsSingletonVector_Lambda { _empty: 0 })
}

#[inline]
pub unsafe fn AsSingletonVector_Declaration_ptr_801d() -> Option<
    unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
> {
    AsSingletonVector_Lambda::torque_to_fn_const_465fc(&AsSingletonVector_Lambda { _empty: 0 })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsSingletonVector_Lambda {
    pub _empty: u8,
}

impl AsSingletonVector_Lambda {
    #[inline]
    pub unsafe fn torque___invoke_ParseResultIterator_ptr_c46fc(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::torque_call_ParseResultIterator_ptr_const_8979d(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn torque___invoke_ParseResultIterator_ptr_9ce52(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::torque_call_ParseResultIterator_ptr_const_5fca7(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn torque___invoke_ParseResultIterator_ptr_9f5d2(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::torque_call_ParseResultIterator_ptr_const_a9ffb(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn torque___invoke_ParseResultIterator_ptr_8ba0d(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::torque_call_ParseResultIterator_ptr_const_12518(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn torque___invoke_ParseResultIterator_ptr_92cb7(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::torque_call_ParseResultIterator_ptr_const_3283b(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn torque___invoke_ParseResultIterator_ptr_7a217(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::torque_call_ParseResultIterator_ptr_const_5b798(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn torque___invoke_ParseResultIterator_ptr_18315(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::torque_call_ParseResultIterator_ptr_const_22cab(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn torque_to_fn_const_11253(
        this: *const Self,
    ) -> Option<
        unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
    > {
        Some(Self::torque___invoke_ParseResultIterator_ptr_18315)
    }

    #[inline]
    pub unsafe fn torque_to_fn_const_53ffb(
        this: *const Self,
    ) -> Option<
        unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
    > {
        Some(Self::torque___invoke_ParseResultIterator_ptr_8ba0d)
    }

    #[inline]
    pub unsafe fn torque_to_fn_const_a991c(
        this: *const Self,
    ) -> Option<
        unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
    > {
        Some(Self::torque___invoke_ParseResultIterator_ptr_92cb7)
    }

    #[inline]
    pub unsafe fn torque_to_fn_const_00b97(
        this: *const Self,
    ) -> Option<
        unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
    > {
        Some(Self::torque___invoke_ParseResultIterator_ptr_7a217)
    }

    #[inline]
    pub unsafe fn torque_to_fn_const_c2f20(
        this: *const Self,
    ) -> Option<
        unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
    > {
        Some(Self::torque___invoke_ParseResultIterator_ptr_c46fc)
    }

    #[inline]
    pub unsafe fn torque_to_fn_const_c1ab9(
        this: *const Self,
    ) -> Option<
        unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
    > {
        Some(Self::torque___invoke_ParseResultIterator_ptr_9ce52)
    }

    #[inline]
    pub unsafe fn torque_to_fn_const_465fc(
        this: *const Self,
    ) -> Option<
        unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
    > {
        Some(Self::torque___invoke_ParseResultIterator_ptr_9f5d2)
    }

    #[inline]
    pub unsafe fn torque_call_ParseResultIterator_ptr_const_22cab(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
        MakeNamespaceDeclaration(result, child_results);
        let _result = rt::guard(result);
        if !__Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_to_bool_const_a5a8d(result) {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::ctor_optional_ParseResult_ref(
                ret, result,
            );
            return;
        }
        *ret = {
            let mut t_2 = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_1, vector_Declaration_ptr);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_vector_Declaration_ptr({
                    vector_Declaration_ptr::__Cr_ctor_T_65955(
                        t_1.p(),
                        initializer_list::<*mut Declaration> {
                            __begin_: {
                                t_2 = [*ParseResult::Cast_Declaration_ptr(__Cr_optional_695cf::<
                                    ParseResult,
                                    __optional_move_base_ParseResult_0,
                                >::__Cr_op_deref_6c06b(
                                    result
                                ))];
                                &raw const t_2
                            } as *const *mut Declaration,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn torque_call_ParseResultIterator_ptr_const_12518(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
        MakeCppIncludeDeclaration(result, child_results);
        let _result = rt::guard(result);
        if !__Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_to_bool_const_a5a8d(result) {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::ctor_optional_ParseResult_ref(
                ret, result,
            );
            return;
        }
        *ret = {
            let mut t_2 = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_1, vector_Declaration_ptr);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_vector_Declaration_ptr({
                    vector_Declaration_ptr::__Cr_ctor_T_65955(
                        t_1.p(),
                        initializer_list::<*mut Declaration> {
                            __begin_: {
                                t_2 = [*ParseResult::Cast_Declaration_ptr(__Cr_optional_695cf::<
                                    ParseResult,
                                    __optional_move_base_ParseResult_0,
                                >::__Cr_op_deref_6c06b(
                                    result
                                ))];
                                &raw const t_2
                            } as *const *mut Declaration,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn torque_call_ParseResultIterator_ptr_const_3283b(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
        MakeBitFieldStructDeclaration(result, child_results);
        let _result = rt::guard(result);
        if !__Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_to_bool_const_a5a8d(result) {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::ctor_optional_ParseResult_ref(
                ret, result,
            );
            return;
        }
        *ret = {
            let mut t_2 = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_1, vector_Declaration_ptr);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_vector_Declaration_ptr({
                    vector_Declaration_ptr::__Cr_ctor_T_65955(
                        t_1.p(),
                        initializer_list::<*mut Declaration> {
                            __begin_: {
                                t_2 = [*ParseResult::Cast_Declaration_ptr(__Cr_optional_695cf::<
                                    ParseResult,
                                    __optional_move_base_ParseResult_0,
                                >::__Cr_op_deref_6c06b(
                                    result
                                ))];
                                &raw const t_2
                            } as *const *mut Declaration,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn torque_call_ParseResultIterator_ptr_const_5b798(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
        MakeExternalRuntime(result, child_results);
        let _result = rt::guard(result);
        if !__Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_to_bool_const_a5a8d(result) {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::ctor_optional_ParseResult_ref(
                ret, result,
            );
            return;
        }
        *ret = {
            let mut t_2 = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_1, vector_Declaration_ptr);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_vector_Declaration_ptr({
                    vector_Declaration_ptr::__Cr_ctor_T_65955(
                        t_1.p(),
                        initializer_list::<*mut Declaration> {
                            __begin_: {
                                t_2 = [*ParseResult::Cast_Declaration_ptr(__Cr_optional_695cf::<
                                    ParseResult,
                                    __optional_move_base_ParseResult_0,
                                >::__Cr_op_deref_6c06b(
                                    result
                                ))];
                                &raw const t_2
                            } as *const *mut Declaration,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn torque_call_ParseResultIterator_ptr_const_8979d(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
        MakeIntrinsicDeclaration(result, child_results);
        let _result = rt::guard(result);
        if !__Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_to_bool_const_a5a8d(result) {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::ctor_optional_ParseResult_ref(
                ret, result,
            );
            return;
        }
        *ret = {
            let mut t_2 = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_1, vector_Declaration_ptr);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_vector_Declaration_ptr({
                    vector_Declaration_ptr::__Cr_ctor_T_65955(
                        t_1.p(),
                        initializer_list::<*mut Declaration> {
                            __begin_: {
                                t_2 = [*ParseResult::Cast_Declaration_ptr(__Cr_optional_695cf::<
                                    ParseResult,
                                    __optional_move_base_ParseResult_0,
                                >::__Cr_op_deref_6c06b(
                                    result
                                ))];
                                &raw const t_2
                            } as *const *mut Declaration,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn torque_call_ParseResultIterator_ptr_const_5fca7(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
        MakeExternConstDeclaration(result, child_results);
        let _result = rt::guard(result);
        if !__Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_to_bool_const_a5a8d(result) {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::ctor_optional_ParseResult_ref(
                ret, result,
            );
            return;
        }
        *ret = {
            let mut t_2 = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_1, vector_Declaration_ptr);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_vector_Declaration_ptr({
                    vector_Declaration_ptr::__Cr_ctor_T_65955(
                        t_1.p(),
                        initializer_list::<*mut Declaration> {
                            __begin_: {
                                t_2 = [*ParseResult::Cast_Declaration_ptr(__Cr_optional_695cf::<
                                    ParseResult,
                                    __optional_move_base_ParseResult_0,
                                >::__Cr_op_deref_6c06b(
                                    result
                                ))];
                                &raw const t_2
                            } as *const *mut Declaration,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn torque_call_ParseResultIterator_ptr_const_a9ffb(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>);
        MakeStructDeclaration(result, child_results);
        let _result = rt::guard(result);
        if !__Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::__Cr_to_bool_const_a5a8d(result) {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::ctor_optional_ParseResult_ref(
                ret, result,
            );
            return;
        }
        *ret = {
            let mut t_2 = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_1, vector_Declaration_ptr);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_vector_Declaration_ptr({
                    vector_Declaration_ptr::__Cr_ctor_T_65955(
                        t_1.p(),
                        initializer_list::<*mut Declaration> {
                            __begin_: {
                                t_2 = [*ParseResult::Cast_Declaration_ptr(__Cr_optional_695cf::<
                                    ParseResult,
                                    __optional_move_base_ParseResult_0,
                                >::__Cr_op_deref_6c06b(
                                    result
                                ))];
                                &raw const t_2
                            } as *const *mut Declaration,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                });
                t_3.live()
            })
        };
    }
}

/// A rule of the context-free grammar. Each rule can have an action attached to
/// it, which is executed after the parsing is finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rule {
    pub left_hand_side_: *mut Symbol,
    pub right_hand_side_: vector_Symbol_ptr,
    pub action_: Option<
        unsafe fn(*mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>, *mut ParseResultIterator),
    >,
}

impl rt::Destroy for Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut Rule) { Rule::dtor(this) }
}

impl Rule {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).left_hand_side_ = (*p1).left_hand_side_;
        vector_Symbol_ptr::__Cr_ctor_T_7b1d7(&raw mut (*this).right_hand_side_, &raw const (*p1).right_hand_side_);
        (*this).action_ = (*p1).action_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Symbol_ptr::__Cr_dtor_29b11(&raw mut (*this).right_hand_side_); }

    #[inline]
    pub unsafe fn new(
        right_hand_side: *mut vector_Symbol_ptr,
        action: Option<
            unsafe fn(
                *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
                *mut ParseResultIterator,
            ),
        >,
    ) -> Self {
        Self {
            left_hand_side_: std::ptr::null_mut::<Symbol>(),
            right_hand_side_: vector_Symbol_ptr::__Cr_new_T_8c437(right_hand_side),
            action_: action,
        }
    }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *mut Symbol { (*this).left_hand_side_ }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *const vector_Symbol_ptr { &raw const (*this).right_hand_side_ }

    #[inline]
    pub unsafe fn SetLeftHandSide(this: *mut Self, left_hand_side: *mut Symbol) {
        (*this).left_hand_side_ = left_hand_side;
    }
}

/// A Symbol represents a terminal or a non-terminal of the grammar.
/// It stores the list of rules, which have this symbol as the
/// left-hand side.
/// Terminals have an empty list of rules, they are created by the Lexer
/// instead of from rules.
/// Symbols need to reside at stable memory addresses, because the addresses are
/// used in the parser.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbol {
    pub rules_: vector_unique_ptr_Rule,
}

impl rt::Destroy for Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut Symbol) { Symbol::dtor(this) }
}

impl Symbol {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_unique_ptr_Rule::__Cr_dtor_73578(&raw mut (*this).rules_); }

    #[inline]
    pub unsafe fn new() -> Self { Self { rules_: vector_unique_ptr_Rule::new() } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, rules: initializer_list<Rule>) {
        (*this).rules_ = vector_unique_ptr_Rule::new();

        Self::op_assign(this, rules);
    }

    #[inline]
    pub unsafe fn IsTerminal(this: *const Self) -> bool { vector_unique_ptr_Rule::empty(&raw const (*this).rules_) }

    #[inline]
    pub unsafe fn rule(this: *const Self, index: usize) -> *mut Rule {
        (*vector_unique_ptr_Rule::op_index_const(&raw const (*this).rules_, index)).get()
    }

    #[inline]
    pub unsafe fn rule_number(this: *const Self) -> usize { vector_unique_ptr_Rule::size(&raw const (*this).rules_) }

    #[inline]
    pub unsafe fn AddRule(this: *mut Self, rule: *const Rule) {
        vector_unique_ptr_Rule::__Cr_push_back_T_356e9(
            &raw mut (*this).rules_,
            &mut rt::scoped(make_unique_Rule_Rule_ref_0(rule)).0,
        );
        Rule::SetLeftHandSide((*vector_unique_ptr_Rule::back(&raw mut (*this).rules_)).op_arrow(), this);
    }
}

/// Items are the core datastructure of Earley's algorithm.
/// They consist of a (partially) matched rule, a marked position inside of the
/// right-hand side of the rule (traditionally written as a dot) and an input
/// range from {start} to {pos} that matches the symbols of the right-hand side
/// that are left of the mark. In addition, they store a child and a left-sibling
/// pointer to reconstruct the AST in the end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Item {
    pub rule_: *const Rule,
    pub mark_: usize,
    pub start_: usize,
    pub pos_: usize,
    pub prev_: *const Item,
    pub child_: *const Item,
}

impl Item {
    #[inline]
    pub unsafe fn new(rule: *const Rule, mark: usize, start: usize, pos: usize) -> Self {
        Self {
            rule_: rule,
            mark_: mark,
            start_: start,
            pos_: pos,
            prev_: std::ptr::null::<Self>(),
            child_: std::ptr::null::<Self>(),
        }
    }

    /// A complete item has the mark at the right end, which means the input range
    /// matches the complete rule.
    #[inline]
    pub unsafe fn IsComplete(this: *const Self) -> bool { (*this).mark_ == vector_Symbol_ptr::size(Self::right(this)) }

    /// The symbol right after the mark is expected at {pos} for this item to
    /// advance.
    #[inline]
    pub unsafe fn NextSymbol(this: *const Self) -> *mut Symbol {
        *vector_Symbol_ptr::op_index_const(Self::right(this), (*this).mark_)
    }

    /// We successfully parsed NextSymbol() between {pos} and {new_pos}.
    /// If NextSymbol() was a non-terminal, then {child} is a pointer to a
    /// completed item for this parse.
    /// We create a new item, which moves the mark one forward.
    #[inline]
    pub unsafe fn Advance(this: *const Self, new_pos: usize, child: *const Self) -> Self {
        if !child.is_null() {}
        let mut result: Self = Self::new((*this).rule_, (*this).mark_.wrapping_add(1), (*this).start_, new_pos);
        result.prev_ = this;
        result.child_ = child;
        result
    }

    #[inline]
    pub unsafe fn GetMatchedInput(this: *const Self, tokens: *const LexerResult) -> MatchedInput {
        let start: *const MatchedInput =
            vector_MatchedInput::op_index_const(&raw const (*tokens).token_contents, (*this).start_);
        let end: *const MatchedInput = if (*this).start_ == (*this).pos_ {
            vector_MatchedInput::op_index_const(&raw const (*tokens).token_contents, (*this).start_)
        } else {
            vector_MatchedInput::op_index_const(&raw const (*tokens).token_contents, (*this).pos_.wrapping_sub(1))
        };
        let _cmp: bool = CmpEQImpl_SourceId_ref_SourceId_ref((*start).pos.source, (*end).pos.source);
        rt::check!(_cmp, V8_Fatal, c"start.pos.source == end.pos.source");
        let combined = SourcePosition { source: (*start).pos.source, start: (*start).pos.start, end: (*end).pos.end };
        MatchedInput::new((*start).begin, (*end).end, combined)
    }

    /// We exclude {prev_} and {child_} from equality and hash computations,
    /// because they are just globally unique data associated with an item.
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).rule_ == (*other).rule_
            && (*this).mark_ == (*other).mark_
            && (*this).start_ == (*other).start_
            && (*this).pos_ == (*other).pos_
    }
}

#[inline]
pub unsafe fn hash_value(i: *const Item) -> usize {
    hash_combine_const_Rule_ptr_usize_usize_usize(
        (*i).rule_,
        &raw const (*i).mark_,
        &raw const (*i).start_,
        &raw const (*i).pos_,
    )
}

impl Item {
    #[inline]
    pub unsafe fn rule(this: *const Self) -> *const Rule { (*this).rule_ }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *mut Symbol { Rule::left((*this).rule_) }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *const vector_Symbol_ptr { Rule::right((*this).rule_) }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> usize { (*this).pos_ }

    #[inline]
    pub unsafe fn start(this: *const Self) -> usize { (*this).start_ }
}

impl Symbol {
    #[inline]
    pub unsafe fn RunAction(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *mut Self,
        item: *const Item,
        tokens: *const LexerResult,
    ) {
        rt::ok!(Rule::RunAction(ret, Item::rule(item), item, tokens));
    }
}

#[inline]
pub unsafe fn ParseTokens(
    ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
    start: *mut Symbol,
    tokens: *const LexerResult,
) {
    let mut table: node_hash_set_Item_hash_Item_3d6d = node_hash_set_Item_hash_Item_3d6d::new();
    let _table = rt::guard(&raw mut table);
    let final_item: *const Item = rt::ok!(RunEarleyAlgorithm(start, tokens, &raw mut table));
    rt::ok!(Symbol::RunAction(ret, start, final_item, tokens));
}

/// The lexical syntax is dynamically defined while building the grammar by
/// adding patterns and keywords to the Lexer.
/// The term keyword here can stand for any fixed character sequence, including
/// operators and parentheses.
/// Each pattern or keyword automatically gets a terminal symbol associated with
/// it. These symbols form the result of the lexing.
/// Patterns and keywords are matched using the longest match principle. If the
/// longest matching pattern coincides with a keyword, the keyword symbol is
/// chosen instead of the pattern.
/// In addition, there is a single whitespace pattern which is consumed but does
/// not become part of the token list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer {
    pub match_whitespace_: Option<unsafe fn(*mut *const i8) -> bool>,
    pub patterns_: map_fn_Symbol,
    pub keywords_: map_string_Symbol,
}

impl rt::Destroy for Lexer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Lexer) { Lexer::dtor(this) }
}

impl Lexer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).match_whitespace_ = Lexer_Lambda::to_fn(&Lexer_Lambda { _empty: 0 });
        map_fn_Symbol::ctor(&raw mut (*this).patterns_);
        map_string_Symbol::ctor(&raw mut (*this).keywords_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_Symbol::__Cr_dtor_6be80(&raw mut (*this).keywords_);
        map_fn_Symbol::__Cr_dtor_4d13f(&raw mut (*this).patterns_);
    }

    #[inline]
    pub unsafe fn SetWhitespace(this: *mut Self, whitespace: Option<unsafe fn(*mut *const i8) -> bool>) {
        (*this).match_whitespace_ = whitespace;
    }

    #[inline]
    pub unsafe fn Pattern(this: *mut Self, pattern: Option<unsafe fn(*mut *const i8) -> bool>) -> *mut Symbol {
        map_fn_Symbol::op_index(&raw mut (*this).patterns_, &raw const pattern)
    }

    #[inline]
    pub unsafe fn Token(this: *mut Self, keyword: *const string) -> *mut Symbol {
        map_string_Symbol::__Cr_op_index_string_ref_0a4ad(&raw mut (*this).keywords_, keyword)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer_Lambda {
    pub _empty: u8,
}

impl Lexer_Lambda {
    #[inline]
    pub unsafe fn __invoke(p1: *mut *const i8) -> bool { Self::call(std::ptr::null::<Self>(), p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut *const i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut *const i8) -> bool { false }
}

/// A grammar can have a result, which is the results of the start symbol.
/// Grammar is intended to be subclassed, with Symbol members forming the
/// mutually recursive rules of the grammar.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Grammar {
    pub lexer_: Lexer,
    pub generated_symbols_: vector_unique_ptr_Symbol,
    pub start_: *mut Symbol,
}

impl rt::Destroy for Grammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut Grammar) { Grammar::dtor(this) }
}

impl Grammar {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_Symbol::__Cr_dtor_15ee5(&raw mut (*this).generated_symbols_);
        Lexer::dtor(&raw mut (*this).lexer_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, start: *mut Symbol) {
        Lexer::ctor(&raw mut (*this).lexer_);

        (*this).generated_symbols_ = vector_unique_ptr_Symbol::new();
        (*this).start_ = start;
    }

    #[inline]
    pub unsafe fn Parse(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *mut Self,
        input: *const string,
    ) {
        rt::local!(tokens, LexerResult);
        rt::ok!(Lexer::RunLexer(tokens, Self::lexer(this), input));
        let _tokens = rt::guard(tokens);
        rt::ok!(ParseTokens(ret, (*this).start_, tokens));
    }

    #[inline]
    pub unsafe fn Parse_Symbol_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        this: *mut Self,
        start: *mut Symbol,
        input: *const string,
        origin: SourcePosition,
    ) {
        rt::local!(tokens, LexerResult);
        rt::ok!(Lexer::RunLexer_SourcePosition(tokens, Self::lexer(this), input, origin));
        let _tokens = rt::guard(tokens);
        rt::ok!(ParseTokens(ret, start, tokens));
    }

    #[inline]
    pub unsafe fn Token(this: *mut Self, s: *const string) -> *mut Symbol { Lexer::Token(&raw mut (*this).lexer_, s) }

    #[inline]
    pub unsafe fn Pattern(this: *mut Self, pattern: Option<unsafe fn(*mut *const i8) -> bool>) -> *mut Symbol {
        Lexer::Pattern(&raw mut (*this).lexer_, pattern)
    }

    #[inline]
    pub unsafe fn SetWhitespace(this: *mut Self, ws: Option<unsafe fn(*mut *const i8) -> bool>) {
        Lexer::SetWhitespace(&raw mut (*this).lexer_, ws);
    }

    /// NewSymbol() allocates a fresh symbol and stores it in the current grammar.
    /// This is necessary to define helpers that create new symbols.
    #[inline]
    pub unsafe fn NewSymbol(this: *mut Self, rules: initializer_list<Rule>) -> *mut Symbol {
        let mut symbol: unique_ptr_Symbol = make_unique_Symbol_a787(rules);
        let _symbol = rt::guard(&raw mut symbol);
        let result: *mut Symbol = symbol.get();
        vector_unique_ptr_Symbol::__Cr_push_back_T_356e9(&raw mut (*this).generated_symbols_, &raw mut symbol);
        result
    }

    /// The action MatchInput() produces the input matched by the rule as
    /// result.
    #[inline]
    pub unsafe fn YieldMatchedInput(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            rt::temp!(t_1, string);
            rt::temp!(t_2, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_2.p() = ParseResult::new_string({
                    MatchedInput::ToString(t_1.p(), ParseResultIterator::matched_input(child_results));
                    t_1.live()
                });
                t_2.live()
            })
        };
    }

    /// Create a new symbol to parse the given sequence of symbols.
    /// At most one of the symbols can return a result.
    #[inline]
    pub unsafe fn Sequence(this: *mut Self, symbols: *mut vector_Symbol_ptr) -> *mut Symbol {
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: &rt::scoped([Rule::new(
                    &mut rt::scoped(vector_Symbol_ptr::__Cr_new_T_8c437(symbols)).0,
                    Some(DefaultAction),
                )])
                .0 as *const [Rule; 1] as *const Rule,
                __size_: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn YieldIntegralConstant_bool_0(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_bool(false)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldIntegralConstant_bool_1(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_bool(true)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldIntegralConstant_IncrementDecrementOperator_1(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_IncrementDecrementOperator(1)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldIntegralConstant_IncrementDecrementOperator_0(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_IncrementDecrementOperator(0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_optional_i32(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_i32(__Cr_optional_15d95::<i32>::__Cr_new_fc009())).0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_optional_string(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_string(
                    &mut rt::scoped(__Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_5e35f()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_3a95(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_a46c(
                    &mut rt::scoped(__Cr_optional_695cf::<
                        vector_TypeExpression_ptr,
                        __optional_move_base_vector_TypeExpression_ptr_0,
                    >::__Cr_new_5e35f())
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_optional_AnnotationParameter(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_AnnotationParameter(
                    &mut rt::scoped(__Cr_optional_695cf::<
                        AnnotationParameter,
                        __optional_move_base_AnnotationParameter_0,
                    >::__Cr_new_5e35f())
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_optional_ClassBody_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_ClassBody_ptr(
                    __Cr_optional_15d95::<*mut ClassBody>::__Cr_new_192e9(),
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_optional_Expression_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_Expression_ptr(
                    __Cr_optional_15d95::<*mut Expression>::__Cr_new_192e9(),
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_optional_Identifier_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_Identifier_ptr(
                    __Cr_optional_15d95::<*mut Identifier>::__Cr_new_192e9(),
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_optional_ImplicitParameters(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret =
            {
                __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                    &mut rt::scoped(ParseResult::new_optional_ImplicitParameters(
                        &mut rt::scoped(__Cr_optional_695cf::<
                            ImplicitParameters,
                            __optional_move_base_ImplicitParameters_0,
                        >::__Cr_new_5e35f())
                        .0,
                    ))
                    .0,
                )
            };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_optional_Statement_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_Statement_ptr(
                    __Cr_optional_15d95::<*mut Statement>::__Cr_new_192e9(),
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_optional_TypeExpression_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_TypeExpression_ptr(
                    __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_192e9(),
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_pair_string_JsonValue(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_pair_string_JsonValue(
                    &mut rt::scoped(__Cr_vector_pair_string_JsonValue_37168::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_string(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_string(&mut rt::scoped(vector_string::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_vector_Declaration_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_vector_Declaration_ptr(
                    &mut rt::scoped(vector_vector_Declaration_ptr::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_Annotation(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Annotation(&mut rt::scoped(vector_Annotation::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_BitFieldDeclaration(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_BitFieldDeclaration(
                    &mut rt::scoped(vector_BitFieldDeclaration::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_ClassFieldExpression(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_ClassFieldExpression(
                    &mut rt::scoped(vector_ClassFieldExpression::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_Declaration_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                    &mut rt::scoped(vector_Declaration_ptr::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_Expression_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Expression_ptr(
                    &mut rt::scoped(__Cr_vector_Expression_ptr_8aae8::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_GenericParameters(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_GenericParameters(&mut rt::scoped(GenericParameters::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_LabelAndTypesVector(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_LabelAndTypesVector(&mut rt::scoped(LabelAndTypesVector::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_NameAndExpression(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_NameAndExpression(
                    &mut rt::scoped(vector_NameAndExpression::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_NameAndTypeExpression(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_NameAndTypeExpression(
                    &mut rt::scoped(vector_NameAndTypeExpression::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_Statement_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Statement_ptr(
                    &mut rt::scoped(__Cr_vector_Statement_ptr_8e4f4::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_StructFieldExpression(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_StructFieldExpression(
                    &mut rt::scoped(vector_StructFieldExpression::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_TryHandler_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_TryHandler_ptr(
                    &mut rt::scoped(vector_TryHandler_ptr::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_vector_TypeExpression_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_TypeExpression_ptr(
                    &mut rt::scoped(vector_TypeExpression_ptr::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_JsonArray(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_JsonArray(&mut rt::scoped(JsonArray::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn YieldDefaultValue_ParameterList(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            rt::temp!(t_1, ParameterList);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_ParameterList({
                    {
                        let v_2 = t_1.p();
                        (*v_2).names = __Cr_vector_Identifier_ptr_91199::new();

                        (*v_2).types = vector_TypeExpression_ptr::new();

                        (*v_2).implicit_kind = implicit_kind::kNoImplicit;
                        (*v_2).implicit_kind_pos = SourcePosition::Invalid();
                        (*v_2).implicit_count = 0;
                        (*v_2).has_varargs = false;
                        string::ctor_0(
                            &raw mut (*v_2).arguments_variable,
                            rt::EMPTY.as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                    }
                    t_1.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_i32_optional_i32(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let result: __Cr_optional_15d95<i32> =
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(ParseResultIterator::NextAs_i32(child_results));
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_i32(result)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_string_optional_string(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, __Cr_optional_695cf<string, __optional_move_base_string_0>);
        {
            rt::temp!(t_1, string);
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(result, {
                ParseResultIterator::NextAs_string(t_1.p(), child_results);
                t_1.live()
            });
        }
        let _result = rt::guard(result);
        *ret = {
            rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_optional_string({
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
                        t_2.p(),
                        result,
                    );
                    t_2.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_af1f(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(__Cr_vector_pair_string_JsonValue_37168);
        ParseResultIterator::NextAs_vector_pair_string_JsonValue(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_pair_string_JsonValue(
                    &mut rt::scoped(__Cr_vector_pair_string_JsonValue_37168::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_vector_string_vector_string(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_string);
        ParseResultIterator::NextAs_vector_string(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_string(
                    &mut rt::scoped(vector_string::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_1f8a(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_vector_Declaration_ptr);
        ParseResultIterator::NextAs_vector_vector_Declaration_ptr(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_vector_Declaration_ptr(
                    &mut rt::scoped(vector_vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_4246(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_Annotation);
        ParseResultIterator::NextAs_vector_Annotation(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Annotation(
                    &mut rt::scoped(vector_Annotation::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_edc2(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_BitFieldDeclaration);
        ParseResultIterator::NextAs_vector_BitFieldDeclaration(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_BitFieldDeclaration(
                    &mut rt::scoped(vector_BitFieldDeclaration::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_a970(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_ClassFieldExpression);
        ParseResultIterator::NextAs_vector_ClassFieldExpression(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_ClassFieldExpression(
                    &mut rt::scoped(vector_ClassFieldExpression::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_3ef6(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_Declaration_ptr);
        ParseResultIterator::NextAs_vector_Declaration_ptr(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                    &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_73ec(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(__Cr_vector_Expression_ptr_8aae8);
        ParseResultIterator::NextAs_vector_Expression_ptr(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Expression_ptr(
                    &mut rt::scoped(__Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_8ad5(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(GenericParameters);
        ParseResultIterator::NextAs_GenericParameters(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_GenericParameters(
                    &mut rt::scoped(GenericParameters::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_aa4c(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(LabelAndTypesVector);
        ParseResultIterator::NextAs_LabelAndTypesVector(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_LabelAndTypesVector(
                    &mut rt::scoped(LabelAndTypesVector::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_b3a9(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_NameAndExpression);
        ParseResultIterator::NextAs_vector_NameAndExpression(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_NameAndExpression(
                    &mut rt::scoped(vector_NameAndExpression::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_7200(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_NameAndTypeExpression);
        ParseResultIterator::NextAs_vector_NameAndTypeExpression(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_NameAndTypeExpression(
                    &mut rt::scoped(vector_NameAndTypeExpression::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_6e26(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(__Cr_vector_Statement_ptr_8e4f4);
        ParseResultIterator::NextAs_vector_Statement_ptr(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Statement_ptr(
                    &mut rt::scoped(__Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_ee9d(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_StructFieldExpression);
        ParseResultIterator::NextAs_vector_StructFieldExpression(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_StructFieldExpression(
                    &mut rt::scoped(vector_StructFieldExpression::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_1bbe(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_TryHandler_ptr);
        ParseResultIterator::NextAs_vector_TryHandler_ptr(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_TryHandler_ptr(
                    &mut rt::scoped(vector_TryHandler_ptr::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_a3dc(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result: __Cr_optional_695cf<
            vector_TypeExpression_ptr,
            __optional_move_base_vector_TypeExpression_ptr_0,
        > = {
            rt::temp!(t_1, vector_TypeExpression_ptr);
            __Cr_optional_695cf::<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>::__Cr_new_T_389_1142f({
                ParseResultIterator::NextAs_vector_TypeExpression_ptr(t_1.p(), child_results);
                t_1.live()
            })
        };
        let _result = rt::guard(&raw mut result);
        *ret = {
            rt::temp!(t_2, __Cr_optional_695cf<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_a46c({
                    __Cr_optional_695cf::<vector_TypeExpression_ptr, __optional_move_base_vector_TypeExpression_ptr_0>::__Cr_ctor_T_bdea5(t_2.p(), &raw mut result);
                    t_2.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_7f8b(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector_TypeExpression_ptr);
        ParseResultIterator::NextAs_vector_TypeExpression_ptr(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_TypeExpression_ptr(
                    &mut rt::scoped(vector_TypeExpression_ptr::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_JsonArray_JsonArray(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(JsonArray);
        ParseResultIterator::NextAs_JsonArray(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_JsonArray(
                    &mut rt::scoped(JsonArray::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_0566(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0>);
        {
            rt::temp!(t_1, AnnotationParameter);
            __Cr_optional_695cf::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::ctor_AnnotationParameter_0(result, {
                ParseResultIterator::NextAs_AnnotationParameter(t_1.p(), child_results);
                t_1.live()
            });
        }
        let _result = rt::guard(result);
        *ret = {
            rt::temp!(t_2, __Cr_optional_695cf<AnnotationParameter, __optional_move_base_AnnotationParameter_0>);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_optional_AnnotationParameter({
                    __Cr_optional_695cf::<AnnotationParameter, __optional_move_base_AnnotationParameter_0>::ctor_optional_AnnotationParameter_ref(t_2.p(), result);
                    t_2.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_Expression_ptr_d90e(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let result: __Cr_optional_15d95<*mut Expression> = __Cr_optional_15d95::<*mut Expression>::__Cr_new_T_389_124fd(
            ParseResultIterator::NextAs_Expression_ptr(child_results),
        );
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_Expression_ptr(result)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_Identifier_ptr_2066(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let result: __Cr_optional_15d95<*mut Identifier> = __Cr_optional_15d95::<*mut Identifier>::__Cr_new_T_389_124fd(
            ParseResultIterator::NextAs_Identifier_ptr(child_results),
        );
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_Identifier_ptr(result)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_cd01(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result: __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0> = {
            rt::temp!(t_1, ImplicitParameters);
            __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::new_ImplicitParameters_0({
                ParseResultIterator::NextAs_ImplicitParameters(t_1.p(), child_results);
                t_1.live()
            })
        };
        let _result = rt::guard(&raw mut result);
        *ret = {
            rt::temp!(t_2, __Cr_optional_695cf<ImplicitParameters, __optional_move_base_ImplicitParameters_0>);
            rt::temp!(t_3, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_3.p() = ParseResult::new_optional_ImplicitParameters({
                    __Cr_optional_695cf::<ImplicitParameters, __optional_move_base_ImplicitParameters_0>::ctor_optional_ImplicitParameters_ref(t_2.p(), &raw mut result);
                    t_2.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_ParameterList_ParameterList(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(ParameterList);
        ParseResultIterator::NextAs_ParameterList(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            rt::temp!(t_1, ParameterList);
            rt::temp!(t_2, ParseResult);
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref({
                *t_2.p() = ParseResult::new_ParameterList({
                    ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), &raw mut result);
                    t_1.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_Statement_ptr_b4f3(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let result: __Cr_optional_15d95<*mut Statement> = __Cr_optional_15d95::<*mut Statement>::__Cr_new_T_389_124fd(
            ParseResultIterator::NextAs_Statement_ptr(child_results),
        );
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_Statement_ptr(result)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn CastParseResult_9115(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let result: __Cr_optional_15d95<*mut TypeExpression> =
            __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_T_389_124fd(
                ParseResultIterator::NextAs_TypeExpression_ptr(child_results),
            );
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_optional_TypeExpression_ptr(result)).0,
            )
        };
    }

    /// Try to parse {s} and return the result of type {Result} casted to {T}.
    /// Otherwise, the result is a default-constructed {T}.
    #[inline]
    pub unsafe fn TryOrDefault_optional_i32_i32(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_i32_optional_i32),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_optional_i32),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_optional_string_string(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_string_optional_string),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_optional_string),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_7bb1(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_a3dc),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_3a95),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_f0a0(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_0566),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_optional_AnnotationParameter),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_7cbd(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_Expression_ptr_d90e),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_optional_Expression_ptr),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_c22b(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_Identifier_ptr_2066),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_optional_Identifier_ptr),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_0de8(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_cd01),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_optional_ImplicitParameters),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_f600(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_Statement_ptr_b4f3),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_optional_Statement_ptr),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_95d1(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_9115),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_optional_TypeExpression_ptr),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_3118(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_af1f),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_pair_string_JsonValue),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_vector_string_vector_string(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_vector_string_vector_string),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_string),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_6794(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_1f8a),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_vector_Declaration_ptr),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_875c(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_4246),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_Annotation),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_e561(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_edc2),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_BitFieldDeclaration),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_3c45(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_a970),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_ClassFieldExpression),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_0b88(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_3ef6),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_Declaration_ptr),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_87ec(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_73ec),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_Expression_ptr),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_bc74(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_8ad5),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_GenericParameters),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_d8aa(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_aa4c),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_LabelAndTypesVector),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_1eda(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_b3a9),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_NameAndExpression),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_6c32(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_7200),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_NameAndTypeExpression),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_4d4b(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_6e26),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_Statement_ptr),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_27ed(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_ee9d),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_StructFieldExpression),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_96bf(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_1bbe),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_TryHandler_ptr),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_83cd(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_7f8b),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_vector_TypeExpression_ptr),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_JsonArray_JsonArray(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_JsonArray_JsonArray),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_JsonArray),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn TryOrDefault_ParameterList_ParameterList(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [s];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::CastParseResult_ParameterList_ParameterList),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldDefaultValue_ParameterList),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_pair_string_JsonValue(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(pair<string, JsonValue>);
        ParseResultIterator::NextAs_pair_string_JsonValue(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        let mut result: __Cr_vector_pair_string_JsonValue_37168 = __Cr_vector_pair_string_JsonValue_37168::new();
        let _result = rt::guard(&raw mut result);
        __Cr_vector_pair_string_JsonValue_37168::push_back_pair_string_JsonValue_ref(&raw mut result, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_pair_string_JsonValue(
                    &mut rt::scoped(__Cr_vector_pair_string_JsonValue_37168::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_string(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(string);
        ParseResultIterator::NextAs_string(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        let mut result: vector_string = vector_string::new();
        let _result = rt::guard(&raw mut result);
        vector_string::__Cr_push_back_string_ref_dcb97(&raw mut result, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_string(
                    &mut rt::scoped(vector_string::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_vector_Declaration_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(vector_Declaration_ptr);
        ParseResultIterator::NextAs_vector_Declaration_ptr(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        let mut result: vector_vector_Declaration_ptr = vector_vector_Declaration_ptr::new();
        let _result = rt::guard(&raw mut result);
        vector_vector_Declaration_ptr::__Cr_push_back_T_8c12b(&raw mut result, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_vector_Declaration_ptr(
                    &mut rt::scoped(vector_vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_Annotation(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(Annotation);
        ParseResultIterator::NextAs_Annotation(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        let mut result: vector_Annotation = vector_Annotation::new();
        let _result = rt::guard(&raw mut result);
        vector_Annotation::push_back_Annotation_ref(&raw mut result, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Annotation(
                    &mut rt::scoped(vector_Annotation::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_ClassFieldExpression(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(ClassFieldExpression);
        ParseResultIterator::NextAs_ClassFieldExpression(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        let mut result: vector_ClassFieldExpression = vector_ClassFieldExpression::new();
        let _result = rt::guard(&raw mut result);
        vector_ClassFieldExpression::__Cr_push_back_ClassFieldExpression_ref_d8513(&raw mut result, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_ClassFieldExpression(
                    &mut rt::scoped(vector_ClassFieldExpression::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_Declaration_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut Declaration = ParseResultIterator::NextAs_Declaration_ptr(child_results);
        let mut result: vector_Declaration_ptr = vector_Declaration_ptr::new();
        let _result = rt::guard(&raw mut result);
        vector_Declaration_ptr::__Cr_push_back_T_208ff(&raw mut result, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                    &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_Expression_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
        let mut result: __Cr_vector_Expression_ptr_8aae8 = __Cr_vector_Expression_ptr_8aae8::new();
        let _result = rt::guard(&raw mut result);
        __Cr_vector_Expression_ptr_8aae8::__Cr_push_back_T_208ff(&raw mut result, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Expression_ptr(
                    &mut rt::scoped(__Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_GenericParameter(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x: GenericParameter = ParseResultIterator::NextAs_GenericParameter(child_results);
        let mut result: GenericParameters = GenericParameters::new();
        let _result = rt::guard(&raw mut result);
        GenericParameters::__Cr_push_back_T_55f55(&raw mut result, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_GenericParameters(
                    &mut rt::scoped(GenericParameters::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_LabelAndTypes(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(LabelAndTypes);
        ParseResultIterator::NextAs_LabelAndTypes(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        let mut result: LabelAndTypesVector = LabelAndTypesVector::new();
        let _result = rt::guard(&raw mut result);
        LabelAndTypesVector::push_back_LabelAndTypes_ref(&raw mut result, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_LabelAndTypesVector(
                    &mut rt::scoped(LabelAndTypesVector::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_NameAndExpression(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: NameAndExpression = ParseResultIterator::NextAs_NameAndExpression(child_results);
        let mut result: vector_NameAndExpression = vector_NameAndExpression::new();
        let _result = rt::guard(&raw mut result);
        vector_NameAndExpression::__Cr_push_back_T_208ff(&raw mut result, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_NameAndExpression(
                    &mut rt::scoped(vector_NameAndExpression::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_NameAndTypeExpression(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: NameAndTypeExpression = ParseResultIterator::NextAs_NameAndTypeExpression(child_results);
        let mut result: vector_NameAndTypeExpression = vector_NameAndTypeExpression::new();
        let _result = rt::guard(&raw mut result);
        vector_NameAndTypeExpression::__Cr_push_back_T_208ff(&raw mut result, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_NameAndTypeExpression(
                    &mut rt::scoped(vector_NameAndTypeExpression::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_Statement_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
        let mut result: __Cr_vector_Statement_ptr_8e4f4 = __Cr_vector_Statement_ptr_8e4f4::new();
        let _result = rt::guard(&raw mut result);
        __Cr_vector_Statement_ptr_8e4f4::__Cr_push_back_T_208ff(&raw mut result, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Statement_ptr(
                    &mut rt::scoped(__Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_TryHandler_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut TryHandler = ParseResultIterator::NextAs_TryHandler_ptr(child_results);
        let mut result: vector_TryHandler_ptr = vector_TryHandler_ptr::new();
        let _result = rt::guard(&raw mut result);
        vector_TryHandler_ptr::__Cr_push_back_T_208ff(&raw mut result, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_TryHandler_ptr(
                    &mut rt::scoped(vector_TryHandler_ptr::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_TypeExpression_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
        let mut result: vector_TypeExpression_ptr = vector_TypeExpression_ptr::new();
        let _result = rt::guard(&raw mut result);
        vector_TypeExpression_ptr::__Cr_push_back_T_208ff(&raw mut result, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_TypeExpression_ptr(
                    &mut rt::scoped(vector_TypeExpression_ptr::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeSingletonVector_JsonValue(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(JsonValue);
        ParseResultIterator::NextAs_JsonValue(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        let mut result: JsonArray = JsonArray::new();
        let _result = rt::guard(&raw mut result);
        JsonArray::__Cr_push_back_JsonValue_ref_cce2d(&raw mut result, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_JsonArray(
                    &mut rt::scoped(JsonArray::__Cr_new_T_8c437(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_pair_string_JsonValue(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(__Cr_vector_pair_string_JsonValue_37168);
        ParseResultIterator::NextAs_vector_pair_string_JsonValue(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(pair<string, JsonValue>);
        ParseResultIterator::NextAs_pair_string_JsonValue(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        __Cr_vector_pair_string_JsonValue_37168::push_back_pair_string_JsonValue_ref(&raw mut l, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_pair_string_JsonValue(
                    &mut rt::scoped(__Cr_vector_pair_string_JsonValue_37168::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_string(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector_string);
        ParseResultIterator::NextAs_vector_string(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(string);
        ParseResultIterator::NextAs_string(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        vector_string::__Cr_push_back_string_ref_dcb97(&raw mut l, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_string(
                    &mut rt::scoped(vector_string::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_vector_Declaration_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector_vector_Declaration_ptr);
        ParseResultIterator::NextAs_vector_vector_Declaration_ptr(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(vector_Declaration_ptr);
        ParseResultIterator::NextAs_vector_Declaration_ptr(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        vector_vector_Declaration_ptr::__Cr_push_back_T_8c12b(&raw mut l, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_vector_Declaration_ptr(
                    &mut rt::scoped(vector_vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_Annotation(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector_Annotation);
        ParseResultIterator::NextAs_vector_Annotation(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(Annotation);
        ParseResultIterator::NextAs_Annotation(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        vector_Annotation::push_back_Annotation_ref(&raw mut l, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Annotation(
                    &mut rt::scoped(vector_Annotation::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_ClassFieldExpression(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector_ClassFieldExpression);
        ParseResultIterator::NextAs_vector_ClassFieldExpression(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(ClassFieldExpression);
        ParseResultIterator::NextAs_ClassFieldExpression(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        vector_ClassFieldExpression::__Cr_push_back_ClassFieldExpression_ref_d8513(&raw mut l, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_ClassFieldExpression(
                    &mut rt::scoped(vector_ClassFieldExpression::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_Declaration_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector_Declaration_ptr);
        ParseResultIterator::NextAs_vector_Declaration_ptr(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut Declaration = ParseResultIterator::NextAs_Declaration_ptr(child_results);
        vector_Declaration_ptr::__Cr_push_back_T_208ff(&raw mut l, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Declaration_ptr(
                    &mut rt::scoped(vector_Declaration_ptr::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_Expression_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(__Cr_vector_Expression_ptr_8aae8);
        ParseResultIterator::NextAs_vector_Expression_ptr(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut Expression = ParseResultIterator::NextAs_Expression_ptr(child_results);
        __Cr_vector_Expression_ptr_8aae8::__Cr_push_back_T_208ff(&raw mut l, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Expression_ptr(
                    &mut rt::scoped(__Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_GenericParameter(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(GenericParameters);
        ParseResultIterator::NextAs_GenericParameters(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x: GenericParameter = ParseResultIterator::NextAs_GenericParameter(child_results);
        GenericParameters::__Cr_push_back_T_55f55(&raw mut l, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_GenericParameters(
                    &mut rt::scoped(GenericParameters::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_LabelAndTypes(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(LabelAndTypesVector);
        ParseResultIterator::NextAs_LabelAndTypesVector(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(LabelAndTypes);
        ParseResultIterator::NextAs_LabelAndTypes(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        LabelAndTypesVector::push_back_LabelAndTypes_ref(&raw mut l, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_LabelAndTypesVector(
                    &mut rt::scoped(LabelAndTypesVector::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_NameAndExpression(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector_NameAndExpression);
        ParseResultIterator::NextAs_vector_NameAndExpression(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: NameAndExpression = ParseResultIterator::NextAs_NameAndExpression(child_results);
        vector_NameAndExpression::__Cr_push_back_T_208ff(&raw mut l, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_NameAndExpression(
                    &mut rt::scoped(vector_NameAndExpression::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_NameAndTypeExpression(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector_NameAndTypeExpression);
        ParseResultIterator::NextAs_vector_NameAndTypeExpression(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: NameAndTypeExpression = ParseResultIterator::NextAs_NameAndTypeExpression(child_results);
        vector_NameAndTypeExpression::__Cr_push_back_T_208ff(&raw mut l, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_NameAndTypeExpression(
                    &mut rt::scoped(vector_NameAndTypeExpression::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_Statement_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(__Cr_vector_Statement_ptr_8e4f4);
        ParseResultIterator::NextAs_vector_Statement_ptr(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut Statement = ParseResultIterator::NextAs_Statement_ptr(child_results);
        __Cr_vector_Statement_ptr_8e4f4::__Cr_push_back_T_208ff(&raw mut l, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_Statement_ptr(
                    &mut rt::scoped(__Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_TryHandler_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector_TryHandler_ptr);
        ParseResultIterator::NextAs_vector_TryHandler_ptr(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut TryHandler = ParseResultIterator::NextAs_TryHandler_ptr(child_results);
        vector_TryHandler_ptr::__Cr_push_back_T_208ff(&raw mut l, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_TryHandler_ptr(
                    &mut rt::scoped(vector_TryHandler_ptr::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_TypeExpression_ptr(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector_TypeExpression_ptr);
        ParseResultIterator::NextAs_vector_TypeExpression_ptr(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut TypeExpression = ParseResultIterator::NextAs_TypeExpression_ptr(child_results);
        vector_TypeExpression_ptr::__Cr_push_back_T_208ff(&raw mut l, x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_vector_TypeExpression_ptr(
                    &mut rt::scoped(vector_TypeExpression_ptr::__Cr_new_T_8c437(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn MakeExtendedVector_JsonValue(
        ret: *mut __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(JsonArray);
        ParseResultIterator::NextAs_JsonArray(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(JsonValue);
        ParseResultIterator::NextAs_JsonValue(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        JsonArray::__Cr_push_back_JsonValue_ref_cce2d(&raw mut l, &raw mut x);
        *ret = {
            __Cr_optional_695cf::<ParseResult, __optional_move_base_ParseResult_0>::new_ParseResult_ref(
                &mut rt::scoped(ParseResult::new_JsonArray(&mut rt::scoped(JsonArray::__Cr_new_T_8c437(&raw mut l)).0))
                    .0,
            )
        };
    }

    /// For example, NonemptyList(Token("A"), Token(",")) parses any of
    /// A or A,A or A,A,A and so on.
    #[inline]
    pub unsafe fn NonemptyList_pair_string_JsonValue(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_pair_string_JsonValue),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_pair_string_JsonValue),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_pair_string_JsonValue),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_string(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_string),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_string),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_string),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_vector_Declaration_ptr(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_vector_Declaration_ptr),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_vector_Declaration_ptr),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_vector_Declaration_ptr),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_Annotation(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_Annotation),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_Annotation),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_Annotation),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_ClassFieldExpression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_ClassFieldExpression),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_ClassFieldExpression),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_ClassFieldExpression),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_Declaration_ptr(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_Declaration_ptr),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_Declaration_ptr),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_Declaration_ptr),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_Expression_ptr(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_Expression_ptr),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_Expression_ptr),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_Expression_ptr),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_GenericParameter(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_GenericParameter),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_GenericParameter),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_GenericParameter),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_LabelAndTypes(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_LabelAndTypes),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_LabelAndTypes),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_LabelAndTypes),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_NameAndExpression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_NameAndExpression),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_NameAndExpression),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_NameAndExpression),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_NameAndTypeExpression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_NameAndTypeExpression),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_NameAndTypeExpression),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_NameAndTypeExpression),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_Statement_ptr(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_Statement_ptr),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_Statement_ptr),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_Statement_ptr),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_TryHandler_ptr(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_TryHandler_ptr),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_TryHandler_ptr),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_TryHandler_ptr),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_TypeExpression_ptr(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_TypeExpression_ptr),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_TypeExpression_ptr),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_TypeExpression_ptr),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn NonemptyList_JsonValue(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::NewSymbol(this, initializer_list::<Rule>::new());
        {
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_1, vector_Symbol_ptr);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, vector_Symbol_ptr);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, vector_Symbol_ptr);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::op_assign(
                list,
                initializer_list::<Rule> {
                    __begin_: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    vector_Symbol_ptr::__Cr_ctor_T_65955(
                                        t_1.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin_: {
                                                t_4 = [element];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size_: 1,
                                        },
                                    );
                                    t_1.live()
                                },
                                Some(Self::MakeSingletonVector_JsonValue),
                            ),
                            if separator.__Cr_to_bool_const_b2e93() {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_5 = [
                                                        list,
                                                        *__Cr_optional_15d95::<*mut Symbol>::__Cr_op_deref_67575(
                                                            &raw mut separator,
                                                        ),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::MakeExtendedVector_JsonValue),
                                )
                            } else {
                                Rule::new(
                                    {
                                        vector_Symbol_ptr::__Cr_ctor_T_65955(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin_: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size_: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::MakeExtendedVector_JsonValue),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size_: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn List_pair_string_JsonValue(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_3118(this, Self::NonemptyList_pair_string_JsonValue(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_string(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_vector_string_vector_string(this, Self::NonemptyList_string(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_vector_Declaration_ptr(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_6794(this, Self::NonemptyList_vector_Declaration_ptr(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_Annotation(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_875c(this, Self::NonemptyList_Annotation(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_ClassFieldExpression(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_3c45(this, Self::NonemptyList_ClassFieldExpression(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_Declaration_ptr(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_0b88(this, Self::NonemptyList_Declaration_ptr(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_Expression_ptr(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_87ec(this, Self::NonemptyList_Expression_ptr(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_GenericParameter(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_bc74(this, Self::NonemptyList_GenericParameter(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_NameAndExpression(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_1eda(this, Self::NonemptyList_NameAndExpression(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_NameAndTypeExpression(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_6c32(this, Self::NonemptyList_NameAndTypeExpression(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_TryHandler_ptr(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_96bf(this, Self::NonemptyList_TryHandler_ptr(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_TypeExpression_ptr(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_83cd(this, Self::NonemptyList_TypeExpression_ptr(this, element, separator))
    }

    #[inline]
    pub unsafe fn List_JsonValue(
        this: *mut Self,
        element: *mut Symbol,
        separator: __Cr_optional_15d95<*mut Symbol>,
    ) -> *mut Symbol {
        Self::TryOrDefault_JsonArray_JsonArray(this, Self::NonemptyList_JsonValue(this, element, separator))
    }

    #[inline]
    pub unsafe fn Optional_i32(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        Self::TryOrDefault_optional_i32_i32(this, x)
    }

    #[inline]
    pub unsafe fn Optional_string(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        Self::TryOrDefault_optional_string_string(this, x)
    }

    #[inline]
    pub unsafe fn Optional_vector_TypeExpression_ptr(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        Self::TryOrDefault_7bb1(this, x)
    }

    #[inline]
    pub unsafe fn Optional_AnnotationParameter(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        Self::TryOrDefault_f0a0(this, x)
    }

    #[inline]
    pub unsafe fn Optional_Expression_ptr(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        Self::TryOrDefault_7cbd(this, x)
    }

    #[inline]
    pub unsafe fn Optional_Identifier_ptr(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        Self::TryOrDefault_c22b(this, x)
    }

    #[inline]
    pub unsafe fn Optional_ImplicitParameters(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        Self::TryOrDefault_0de8(this, x)
    }

    #[inline]
    pub unsafe fn Optional_Statement_ptr(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        Self::TryOrDefault_f600(this, x)
    }

    #[inline]
    pub unsafe fn Optional_TypeExpression_ptr(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        Self::TryOrDefault_95d1(this, x)
    }

    #[inline]
    pub unsafe fn CheckIf(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        let mut t_2 = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_1, vector_Symbol_ptr);
        rt::temp!(t_3, vector_Symbol_ptr);
        rt::temp!(t_4, [Rule; 2]);
        Self::NewSymbol(
            this,
            initializer_list::<Rule> {
                __begin_: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                vector_Symbol_ptr::__Cr_ctor_T_65955(
                                    t_1.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin_: {
                                            t_2 = [x];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Some(Self::YieldIntegralConstant_bool_1),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = vector_Symbol_ptr::new();
                                t_3.live()
                            },
                            Some(Self::YieldIntegralConstant_bool_0),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn lexer(this: *mut Self) -> *mut Lexer { &raw mut (*this).lexer_ }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/mutators.cc

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::copies::lib::__algorithm::find::find_a73d;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    make_unique_46b6, make_unique_CallMutator_0, make_unique_CombineMutator_0, make_unique_DuplicateMutator_0,
    make_unique_ExploreMutator_0, make_unique_ExpressionMutator_0, make_unique_InputMutator_0,
    make_unique_InsertMutator_06ce, make_unique_InsertMutator_3872, make_unique_InsertMutator_514c,
    make_unique_OperationMutator_0, make_unique_ProbingMutator_0, make_unique_RemoveMutator_0,
    make_unique_ReorderMutator_0, make_unique_SpliceMutator_0, make_unique_WrapMutator_0, make_unique_e76b,
};
use crate::experimental::redline::core_::adaptive_selector::{AdaptiveSelector, AdaptiveSelector_kName};
use crate::experimental::redline::core_::ast_builder::{
    Anchor, Array, Arrow, ArrowExpr, Await, Binary, Block, Bool, Call, CallMethod, ClassMethod_Expression_ptr, Cond,
    CountedLoop, ExprStmt, ForOf, Function, Id, If, Labeled, Let, Logical, Method, New, Num, Object, Prop, Return, Seq,
    Spread, Str, Try, Unary,
};
use crate::experimental::redline::core_::builder::{
    Builder, Builder_Context, Builder_MemberSlot, Builder_Slot, JsType, expression_role, js_type,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{BuiltinFunction, Environment};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    ReadWeightOverrides, SelectorRegistry, SelectorRegistry_Entry, Selector_vtable, kNoChoice,
};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::core_::weighted_selector::{WeightedSelector, WeightedSelector_kName};
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrowFunctionExpression, AssignOp, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BinaryExpression, BlockStatement, BooleanLiteral, BreakStatement, CallExpression, ChainExpression, ClassBody,
    ClassDeclaration, ClassExpression, ContinueStatement, CountNodes, DebuggerStatement, EmptyStatement, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionData, FunctionDeclaration,
    FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement, LogicalExpression,
    MemberExpression, MetaProperty, MethodDefinition, NewExpression, Node, NumericLiteral, ObjectExpression,
    OperatorText, OperatorText_AssignOp, OperatorText_BinaryOp, OperatorText_LogicalOp, PrivateIdentifier, Program,
    Property, PropertyDefinition, RegExpLiteral, ReturnStatement, SpreadElement, Statement, StringLiteral, Super,
    TemplateLiteral, UnaryExpression, UpdateExpression, VariableDeclaration, assign_op, binary_op,
    fast_AsFunctionData_Node_ptr_f1f4a, fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_15549,
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_3fceb, fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_82d65,
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c6027, fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e62bc,
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_fd196, fast_ForEachChild_Node_ptr_Lambda_ref_741_5e23b,
    fast_ForEachChild_Node_ptr_Lambda_ref_741_6e2c5, fast_Walk_Node_ptr_Lambda_ref_752_24c51,
    fast_Walk_Node_ptr_Lambda_ref_752_2a0e5, fast_Walk_Node_ptr_Lambda_ref_752_51453,
    fast_Walk_Node_ptr_Lambda_ref_752_76d79, fast_Walk_Node_ptr_Lambda_ref_752_80377,
    fast_Walk_Node_ptr_Lambda_ref_752_cd259, fast_Walk_Node_ptr_Lambda_ref_752_fefed, meta_property_kind, method_kind,
    node_kind, property_kind, unary_op, update_op, variable_kind,
};
use crate::experimental::redline::fast::printer::{PrintOptions, Print_vector_NodeSpan_ptr};
use crate::experimental::redline::fast::scope::{Binding, RenameBinding, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, IsIdentifierName};
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, NoteGeneratorUsed};
use crate::experimental::redline::generators::values_generators::CannotThrowValueGenerators;
use crate::experimental::redline::mutators::explore::ExploreMutator;
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator, MutatorSet, Mutator_vtable};
use crate::experimental::redline::mutators::probing::ProbingMutator;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__math::abs::abs_f64;
use crate::lib::__math::traits::isinf_f64;
use crate::lib::__memory::allocator::{allocator, allocator_string_view};
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_9a7e5, shared_ptr};
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_InsertMutator, unique_ptr_Mutator, unique_ptr_MutatorSet,
    unique_ptr_Selector_Mutator, unique_ptr_Tree,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Identifier_ptr_0287e, __Cr_vector_Node_ptr_bfb49,
    __Cr_vector_Slot_60d2d, __Cr_vector_Statement_ptr_35b77, vector_Binding_ptr, vector_BuiltinFunction,
    vector_ExploreProbe, vector_Generator_ptr, vector_MemberSlot, vector_Mutator_ptr, vector_NodeSpan, vector_Variable,
    vector_const_Component_ptr, vector_const_Variable_ptr, vector_pair_string_f64, vector_string, vector_string_view,
    vector_unique_ptr_Mutator,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_string_ptr_string;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, flat_hash_map_const_Node_ptr_6420};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_string_view, flat_hash_set_Binding_ptr_Hash_6e52, flat_hash_set_cc20,
    flat_hash_set_const_Node_ptr_d57b, flat_hash_set_string_view_8258,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Eq, HashEq_Hash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_62c9;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_60269, raw_hash_set_3ce2,
    raw_hash_set_3ce2_iterator,
};
use crate::third_party::libc__::src::src::string::to_string_usize;

// --- subtree analysis
// ------------------------------------------------------------

/// What a piece of code needs from its surroundings to stay syntactically
/// valid when moved elsewhere.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Requirements {
    /// `return` outside a nested function
    pub needs_function: bool,
    /// `await` / for-await outside a nested fn
    pub needs_async: bool,
    /// `yield`
    pub needs_generator: bool,
    /// unlabeled `break` outside own loop/switch
    pub needs_break: bool,
    /// unlabeled `continue` outside own loop
    pub needs_continue: bool,
    /// `with`, `delete x`, legacy octal
    pub needs_sloppy: bool,
    /// `arguments` outside own non-arrow fn
    pub needs_arguments: bool,
    /// `super` outside own method
    pub needs_super: bool,
    /// `new.target` outside own function
    pub needs_new_target: bool,
    /// labeled jump to a label not inside
    pub has_external_label: bool,
    /// top-level let/const/class
    pub has_lexical_declaration: bool,
    /// Labels declared by the node itself (outside nested functions): the
    /// destination must not already be inside a label of the same name.
    pub declared_labels: vector_string_view,
}

impl rt::Destroy for Requirements {
    #[inline(always)]
    unsafe fn destroy(this: *mut Requirements) { Requirements::dtor(this) }
}

impl Requirements {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            needs_function: false,
            needs_async: false,
            needs_generator: false,
            needs_break: false,
            needs_continue: false,
            needs_sloppy: false,
            needs_arguments: false,
            needs_super: false,
            needs_new_target: false,
            has_external_label: false,
            has_lexical_declaration: false,
            declared_labels: vector_string_view::new(),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).needs_function = (*p1).needs_function;
        (*this).needs_async = (*p1).needs_async;
        (*this).needs_generator = (*p1).needs_generator;
        (*this).needs_break = (*p1).needs_break;
        (*this).needs_continue = (*p1).needs_continue;
        (*this).needs_sloppy = (*p1).needs_sloppy;
        (*this).needs_arguments = (*p1).needs_arguments;
        (*this).needs_super = (*p1).needs_super;
        (*this).needs_new_target = (*p1).needs_new_target;
        (*this).has_external_label = (*p1).has_external_label;
        (*this).has_lexical_declaration = (*p1).has_lexical_declaration;
        vector_string_view::__Cr_ctor_T_b7b0f(&raw mut (*this).declared_labels, &raw const (*p1).declared_labels);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).needs_function = (*p1).needs_function;
        (*this).needs_async = (*p1).needs_async;
        (*this).needs_generator = (*p1).needs_generator;
        (*this).needs_break = (*p1).needs_break;
        (*this).needs_continue = (*p1).needs_continue;
        (*this).needs_sloppy = (*p1).needs_sloppy;
        (*this).needs_arguments = (*p1).needs_arguments;
        (*this).needs_super = (*p1).needs_super;
        (*this).needs_new_target = (*p1).needs_new_target;
        (*this).has_external_label = (*p1).has_external_label;
        (*this).has_lexical_declaration = (*p1).has_lexical_declaration;
        vector_string_view::__Cr_op_assign_T_3184f(&raw mut (*this).declared_labels, &raw mut (*p1).declared_labels);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_string_view::__Cr_dtor_6810b(&raw mut (*this).declared_labels); }
}

pub unsafe fn IsLegacyOctal(raw: basic_string_view<i8, char_traits_i8>) -> bool {
    if raw.size() < 2 || *raw.op_index(0) as u8 != b'0' {
        return false;
    }
    *raw.op_index(1) >= b'0' as i8 && *raw.op_index(1) <= b'9' as i8
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequirementsAnalyzer {
    pub req_: Requirements,
    pub labels_: vector_string_view,
}

impl rt::Destroy for RequirementsAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut RequirementsAnalyzer) { RequirementsAnalyzer::dtor(this) }
}

impl RequirementsAnalyzer {
    #[inline]
    pub unsafe fn new() -> Self { Self { req_: Requirements::new(), labels_: vector_string_view::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string_view::__Cr_dtor_6810b(&raw mut (*this).labels_);
        Requirements::dtor(&raw mut (*this).req_);
    }

    #[inline]
    pub unsafe fn Analyze(ret: *mut Requirements, this: *mut Self, root: *mut Node) {
        Requirements::op_assign(&raw mut (*this).req_, &mut rt::scoped(Requirements::new()).0);
        if (*root).Is::<{ VariableDeclaration::kKind }>() {
            let k = (*Node::Cast::<VariableDeclaration>(root)).declaration_kind;
            (*this).req_.has_lexical_declaration = k != variable_kind::kVar;
        } else if (*root).Is::<{ ClassDeclaration::kKind }>() {
            (*this).req_.has_lexical_declaration = true;
        }
        Self::Visit(this, root, 0, 0, 0, 0);
        Requirements::ctor(ret, &raw const (*this).req_);
    }

    #[inline]
    pub unsafe fn Visit(
        this: *mut Self,
        node: *mut Node,
        mut fn_depth: i32,
        mut this_fn_depth: i32,
        mut loop_depth: i32,
        mut switch_depth: i32,
    ) {
        if node.is_null() {
            return;
        }
        match (*node).kind {
            node_kind::kReturnStatement => {
                if fn_depth == 0 {
                    (*this).req_.needs_function = true;
                }
            }
            node_kind::kAwaitExpression => {
                if fn_depth == 0 {
                    (*this).req_.needs_async = true;
                }
            }
            node_kind::kYieldExpression => {
                if fn_depth == 0 {
                    (*this).req_.needs_generator = true;
                }
            }
            node_kind::kForOfStatement => {
                if (*Node::Cast::<ForOfStatement>(node)).is_await && fn_depth == 0 {
                    (*this).req_.needs_async = true;
                }
            }
            node_kind::kBreakStatement => {
                let label = (*Node::Cast::<BreakStatement>(node)).label;
                if !label.is_null() {
                    if !Self::HasLabel(this, (*label).name) {
                        (*this).req_.has_external_label = true;
                    }
                } else if loop_depth == 0 && switch_depth == 0 {
                    (*this).req_.needs_break = true;
                }
                return;
            }
            node_kind::kContinueStatement => {
                let label = (*Node::Cast::<ContinueStatement>(node)).label;
                if !label.is_null() {
                    if !Self::HasLabel(this, (*label).name) {
                        (*this).req_.has_external_label = true;
                    }
                } else if loop_depth == 0 {
                    (*this).req_.needs_continue = true;
                }
                return;
            }
            node_kind::kWithStatement => {
                (*this).req_.needs_sloppy = true;
            }
            node_kind::kUnaryExpression => {
                let u = Node::Cast::<UnaryExpression>(node);
                if (*u).op == unary_op::kDelete && (*(*u).argument).base.Is::<{ Identifier::kKind }>() {
                    (*this).req_.needs_sloppy = true;
                }
            }
            node_kind::kNumericLiteral => {
                if IsLegacyOctal((*Node::Cast::<NumericLiteral>(node)).raw) {
                    (*this).req_.needs_sloppy = true;
                }
                return;
            }
            node_kind::kIdentifier => {
                if op_eq_i8_char_traits_i8_1(
                    (*Node::Cast::<Identifier>(node)).name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"arguments".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                ) && this_fn_depth == 0
                {
                    (*this).req_.needs_arguments = true;
                }
                return;
            }
            node_kind::kSuper => {
                if this_fn_depth == 0 {
                    (*this).req_.needs_super = true;
                }
                return;
            }
            node_kind::kMetaProperty => {
                if (*Node::Cast::<MetaProperty>(node)).meta_kind == meta_property_kind::kNewTarget && this_fn_depth == 0
                {
                    (*this).req_.needs_new_target = true;
                }
                return;
            }
            node_kind::kFunctionDeclaration | node_kind::kFunctionExpression | node_kind::kArrowFunctionExpression => {
                let fn_ = fast_AsFunctionData_Node_ptr_f1f4a(node) as *const FunctionData;
                let mut next_this = this_fn_depth.wrapping_add(if (*fn_).is_arrow { 0 } else { 1 });
                let mut saved = vector_string_view::__Cr_new_T_8c437(&raw mut (*this).labels_);
                let _saved = rt::guard(&raw mut saved);
                vector_string_view::__Cr_clear_b473f(&raw mut (*this).labels_);
                fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e62bc(
                    node,
                    &mut RequirementsAnalyzer_Visit_Lambda_161 {
                        this_: this,
                        fn_depth: &raw mut fn_depth,
                        next_this: &raw mut next_this,
                    },
                );
                vector_string_view::__Cr_op_assign_T_3184f(&raw mut (*this).labels_, &raw mut saved);
                return;
            }
            node_kind::kPropertyDefinition | node_kind::kStaticBlock => {
                let mut saved = vector_string_view::__Cr_new_T_8c437(&raw mut (*this).labels_);
                let _saved_2 = rt::guard(&raw mut saved);
                vector_string_view::__Cr_clear_b473f(&raw mut (*this).labels_);
                fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_3fceb(
                    node,
                    &mut RequirementsAnalyzer_Visit_Lambda_171 {
                        this_: this,
                        fn_depth: &raw mut fn_depth,
                        this_fn_depth: &raw mut this_fn_depth,
                    },
                );
                vector_string_view::__Cr_op_assign_T_3184f(&raw mut (*this).labels_, &raw mut saved);
                return;
            }
            node_kind::kLabeledStatement => {
                let l = Node::Cast::<LabeledStatement>(node);
                if fn_depth == 0 {
                    vector_string_view::__Cr_push_back_T_7444b(
                        &raw mut (*this).req_.declared_labels,
                        (*(*l).label).name,
                    );
                }
                vector_string_view::__Cr_push_back_T_7444b(&raw mut (*this).labels_, (*(*l).label).name);
                Self::Visit(this, (*l).body as *mut Node, fn_depth, this_fn_depth, loop_depth, switch_depth);
                vector_string_view::__Cr_pop_back_a6347(&raw mut (*this).labels_);
                return;
            }
            node_kind::kWhileStatement
            | node_kind::kDoWhileStatement
            | node_kind::kForStatement
            | node_kind::kForInStatement => {
                fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_fd196(
                    node,
                    &mut RequirementsAnalyzer_Visit_Lambda_191 {
                        this_: this,
                        fn_depth: &raw mut fn_depth,
                        this_fn_depth: &raw mut this_fn_depth,
                        loop_depth: &raw mut loop_depth,
                        switch_depth: &raw mut switch_depth,
                    },
                );
                return;
            }
            node_kind::kSwitchStatement => {
                fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_15549(
                    node,
                    &mut RequirementsAnalyzer_Visit_Lambda_196 {
                        this_: this,
                        fn_depth: &raw mut fn_depth,
                        this_fn_depth: &raw mut this_fn_depth,
                        loop_depth: &raw mut loop_depth,
                        switch_depth: &raw mut switch_depth,
                    },
                );
                return;
            }
            _ => {}
        }
        if (*node).Is::<{ ForOfStatement::kKind }>() {
            fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c6027(
                node,
                &mut RequirementsAnalyzer_Visit_Lambda_204 {
                    this_: this,
                    fn_depth: &raw mut fn_depth,
                    this_fn_depth: &raw mut this_fn_depth,
                    loop_depth: &raw mut loop_depth,
                    switch_depth: &raw mut switch_depth,
                },
            );
            return;
        }
        fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_82d65(
            node,
            &mut RequirementsAnalyzer_Visit_Lambda_209 {
                this_: this,
                fn_depth: &raw mut fn_depth,
                this_fn_depth: &raw mut this_fn_depth,
                loop_depth: &raw mut loop_depth,
                switch_depth: &raw mut switch_depth,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequirementsAnalyzer_Visit_Lambda_161 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub next_this: *mut i32,
}

impl RequirementsAnalyzer_Visit_Lambda_161 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::Visit(
            (*this).this_,
            child,
            (*(*this).fn_depth).wrapping_add(1),
            *(*this).next_this,
            0,
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequirementsAnalyzer_Visit_Lambda_171 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub this_fn_depth: *mut i32,
}

impl RequirementsAnalyzer_Visit_Lambda_171 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::Visit(
            (*this).this_,
            child,
            (*(*this).fn_depth).wrapping_add(1),
            (*(*this).this_fn_depth).wrapping_add(1),
            0,
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequirementsAnalyzer_Visit_Lambda_191 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub this_fn_depth: *mut i32,
    pub loop_depth: *mut i32,
    pub switch_depth: *mut i32,
}

impl RequirementsAnalyzer_Visit_Lambda_191 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::Visit(
            (*this).this_,
            child,
            *(*this).fn_depth,
            *(*this).this_fn_depth,
            (*(*this).loop_depth).wrapping_add(1),
            *(*this).switch_depth,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequirementsAnalyzer_Visit_Lambda_196 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub this_fn_depth: *mut i32,
    pub loop_depth: *mut i32,
    pub switch_depth: *mut i32,
}

impl RequirementsAnalyzer_Visit_Lambda_196 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::Visit(
            (*this).this_,
            child,
            *(*this).fn_depth,
            *(*this).this_fn_depth,
            *(*this).loop_depth,
            (*(*this).switch_depth).wrapping_add(1),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequirementsAnalyzer_Visit_Lambda_204 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub this_fn_depth: *mut i32,
    pub loop_depth: *mut i32,
    pub switch_depth: *mut i32,
}

impl RequirementsAnalyzer_Visit_Lambda_204 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::Visit(
            (*this).this_,
            child,
            *(*this).fn_depth,
            *(*this).this_fn_depth,
            (*(*this).loop_depth).wrapping_add(1),
            *(*this).switch_depth,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequirementsAnalyzer_Visit_Lambda_209 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub this_fn_depth: *mut i32,
    pub loop_depth: *mut i32,
    pub switch_depth: *mut i32,
}

impl RequirementsAnalyzer_Visit_Lambda_209 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::Visit(
            (*this).this_,
            child,
            *(*this).fn_depth,
            *(*this).this_fn_depth,
            *(*this).loop_depth,
            *(*this).switch_depth,
        );
    }
}

impl RequirementsAnalyzer {
    #[inline]
    pub unsafe fn HasLabel(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> bool {
        !__Cr_op_eq_T_T_1f82b::<basic_string_view<i8, char_traits_i8>>(
            find_a73d(
                vector_string_view::begin_const(&raw const (*this).labels_),
                vector_string_view::end_const(&raw const (*this).labels_),
                &raw const name,
            ),
            vector_string_view::end_const(&raw const (*this).labels_),
        )
    }
}

pub unsafe fn AnalyzeRequirements(ret: *mut Requirements, node: *mut Node) {
    let mut analyzer = RequirementsAnalyzer::new();
    let _analyzer = rt::guard(&raw mut analyzer);
    RequirementsAnalyzer::Analyze(ret, &raw mut analyzer, node);
}

pub unsafe fn Compatible(req: *const Requirements, ctx: *const Builder_Context) -> bool {
    if (*req).has_external_label {
        return false;
    }
    for label in rt::values(
        vector_string_view::begin_const(&raw const (*req).declared_labels).__i_,
        vector_string_view::end_const(&raw const (*req).declared_labels).__i_,
    ) {
        if !__Cr_op_eq_T_T_1f82b::<basic_string_view<i8, char_traits_i8>>(
            find_a73d(
                vector_string_view::begin_const(&raw const (*ctx).labels),
                vector_string_view::end_const(&raw const (*ctx).labels),
                &raw const label,
            ),
            vector_string_view::end_const(&raw const (*ctx).labels),
        ) {
            return false;
        }
    }
    if (*req).needs_function && (!(*ctx).in_function || (*ctx).in_static_block || (*ctx).in_class_field) {
        return false;
    }
    if (*req).needs_async && (!(*ctx).in_async || (*ctx).in_static_block) {
        return false;
    }
    if (*req).needs_generator && !(*ctx).in_generator {
        return false;
    }
    if (*req).needs_break && !Builder_Context::break_allowed(ctx) {
        return false;
    }
    if (*req).needs_continue && !(*ctx).in_loop {
        return false;
    }
    if (*req).needs_sloppy && (*ctx).strict {
        return false;
    }
    if (*req).needs_arguments && !(*ctx).has_arguments {
        return false;
    }
    if (*req).needs_super && !(*ctx).in_method {
        return false;
    }
    if (*req).needs_new_target && !((*ctx).has_arguments || (*ctx).in_class_field || (*ctx).in_static_block) {
        return false;
    }
    true
}

/// Visits two subtrees of identical shape in parallel.
pub unsafe fn ParallelWalk<F: Copy>(a: *mut Node, b: *mut Node, f: *mut SpliceMutator_Splice_Lambda_2237) {
    if a.is_null() || b.is_null() {
        return;
    }
    SpliceMutator_Splice_Lambda_2237::call(f, a, b);
    let mut ca = __Cr_vector_Node_ptr_bfb49::new();
    let _ca = rt::guard(&raw mut ca);
    let mut cb = __Cr_vector_Node_ptr_bfb49::new();
    let _cb = rt::guard(&raw mut cb);
    fast_ForEachChild_Node_ptr_Lambda_ref_741_6e2c5::<F>(
        a,
        &mut ParallelWalk_Lambda_277::<F> { ca: &raw mut ca, _of: std::marker::PhantomData },
    );
    fast_ForEachChild_Node_ptr_Lambda_ref_741_5e23b::<F>(
        b,
        &mut ParallelWalk_Lambda_278::<F> { cb: &raw mut cb, _of: std::marker::PhantomData },
    );
    let mut i: usize = 0;
    while i < __Cr_vector_Node_ptr_bfb49::size(&raw const ca) && i < __Cr_vector_Node_ptr_bfb49::size(&raw const cb) {
        ParallelWalk::<*mut SpliceMutator_Splice_Lambda_2237>(
            *__Cr_vector_Node_ptr_bfb49::op_index(&raw mut ca, i),
            *__Cr_vector_Node_ptr_bfb49::op_index(&raw mut cb, i),
            f,
        );
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWalk_Lambda_277<F> {
    pub ca: *mut __Cr_vector_Node_ptr_bfb49,
    pub _of: std::marker::PhantomData<F>,
}

impl<F: Copy> ParallelWalk_Lambda_277<F> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *mut Node) {
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_7444b((*this).ca, c);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWalk_Lambda_278<F> {
    pub cb: *mut __Cr_vector_Node_ptr_bfb49,
    pub _of: std::marker::PhantomData<F>,
}

impl<F: Copy> ParallelWalk_Lambda_278<F> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *mut Node) {
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_7444b((*this).cb, c);
    }
}

pub unsafe fn IsLexicalDeclaration(s: *const Statement) -> bool {
    let v = Node::As_const::<VariableDeclaration, { VariableDeclaration::kKind }>(s as *const Node);
    if !v.is_null() {
        return (*v).declaration_kind != variable_kind::kVar;
    }
    (*s).base.Is::<{ ClassDeclaration::kKind }>()
}

pub unsafe fn IsDirective(s: *const Statement) -> bool {
    let e = Node::As_const::<ExpressionStatement, { ExpressionStatement::kKind }>(s as *const Node);
    !e.is_null() && (*e).is_directive
}

/// True if `root` mentions a private name (`o.#p`, `#p in o`) without being
/// the class that declares it: moved anywhere else, such code is an early
/// error ("Private field must be declared in an enclosing class").
pub unsafe fn UsesPrivateNameOfEnclosingClass(root: *mut Node) -> bool {
    if Node::IsClass(root) {
        return false;
    }
    let mut found = false;
    fast_Walk_Node_ptr_Lambda_ref_752_80377::<UsesPrivateNameOfEnclosingClass_Lambda>(
        root,
        &mut UsesPrivateNameOfEnclosingClass_Lambda { found: &raw mut found },
    );
    found
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsesPrivateNameOfEnclosingClass_Lambda {
    pub found: *mut bool,
}

impl UsesPrivateNameOfEnclosingClass_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        if *(*this).found || Node::IsClass(n) {
            // a nested class declares its own names
            return false;
        }
        if (*n).Is::<{ PrivateIdentifier::kKind }>() {
            *(*this).found = true;
        }
        true
    }
}

/// True if `root` contains a reference to one of `bindings`.
pub unsafe fn Uses(b: *mut Builder, root: *mut Node, bindings: *const vector_Binding_ptr) -> bool {
    if vector_Binding_ptr::empty(bindings) {
        return false;
    }
    rt::local!(set, flat_hash_set_cc20);
    flat_hash_set_cc20::ctor___wrap_iter_const_Binding_ptr_ptr(
        set,
        vector_Binding_ptr::begin_const(bindings),
        vector_Binding_ptr::end_const(bindings),
        0,
        rt::zeroed!(HashEq_Hash<*const Binding>),
        rt::zeroed!(HashEq_Eq<*const Binding>),
        rt::zeroed!(allocator<*const Binding>),
    );
    let _set = rt::guard(set);
    let mut found = false;
    fast_Walk_Node_ptr_Lambda_ref_752_cd259::<Uses_Lambda>(root, &mut Uses_Lambda { found: &raw mut found, b, set });
    found
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uses_Lambda {
    pub found: *mut bool,
    pub b: *mut Builder,
    pub set: *mut flat_hash_set_cc20,
}

impl Uses_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        if *(*this).found {
            return false;
        }
        let id = Node::As::<Identifier, { Identifier::kKind }>(n);
        if !id.is_null() && ScopeAnalysis::IsReference(Builder::scopes((*this).b), id) && container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Binding>>::container_internal_count_Binding_ptr_Binding_ptr_ref_const_3478_1dc74((*this).set as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const Binding>>, &ScopeAnalysis::BindingOf(Builder::scopes((*this).b), id)) != 0 {
            *(*this).found = true;
        }
        !*(*this).found
    }
}

/// Builds a generation context at a statement slot.
pub unsafe fn ContextForSlot(
    ret: *mut GenContext,
    b: *mut Builder,
    slot: *const Builder_Slot,
    ctx: *mut MutationContext,
) {
    GenContext::ctor_Builder_ref(ret, b, (*ctx).generators, (*ctx).env);
    let _gen = rt::guard(ret);
    (*ret).slot = *slot;
    {
        rt::temp!(t_1, Builder_Context);
        Builder::ContextAtSlot(t_1.p(), b, slot);
        Builder_Context::redline_op_assign_Context_ref_bc580(&raw mut (*ret).syntax, t_1.live());
    }
    {
        rt::temp!(t_2, vector_Variable);
        Builder::VisibleAtSlot(t_2.p(), b, slot);
        vector_Variable::__Cr_op_assign_T_3184f(&raw mut (*ret).visible, t_2.live());
    }
    core::mem::forget(_gen);
}

/// Builds a generation context at an arbitrary node.
pub unsafe fn ContextForNode(ret: *mut GenContext, b: *mut Builder, node: *mut Node, ctx: *mut MutationContext) {
    GenContext::ctor_Builder_ref(ret, b, (*ctx).generators, (*ctx).env);
    let _gen = rt::guard(ret);
    let enclosing = Builder::EnclosingStatement(b, node);
    if !enclosing.is_null() {
        (*ret).slot = Builder::SlotOf(b, enclosing);
    }
    {
        rt::temp!(t_1, Builder_Context);
        Builder::ContextAt(t_1.p(), b, node);
        Builder_Context::redline_op_assign_Context_ref_bc580(&raw mut (*ret).syntax, t_1.live());
    }
    {
        rt::temp!(t_2, vector_Variable);
        Builder::VisibleAt(t_2.p(), b, node);
        vector_Variable::__Cr_op_assign_T_3184f(&raw mut (*ret).visible, t_2.live());
    }
    core::mem::forget(_gen);
}

pub unsafe fn ReplaceAnchored(b: *mut Builder, old_node: *mut Node, new_node: *mut Node) -> *mut Node {
    if (*old_node).start >= 0 {
        Anchor(new_node, (*old_node).start);
    }
    if Builder::Replace(b, old_node, new_node) { new_node } else { std::ptr::null_mut::<Node>() }
}

pub unsafe fn Describe(ret: *mut basic_string<i8>, node: *mut Node) {
    Print_vector_NodeSpan_ptr(
        ret,
        node,
        &PrintOptions { pretty: true, node_ids: false },
        std::ptr::null_mut::<vector_NodeSpan>(),
    );
    let _s = rt::guard(ret);
    if <basic_string<i8>>::__Cr_size_const_a6eef(ret) > 60 {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_2.p(), ret, 0, 57);
                    t_2.live()
                },
                c"...".as_ptr(),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_1.live());
        }
    }
    for c in rt::each(<basic_string<i8>>::__Cr_begin_97e26(ret).__i_, <basic_string<i8>>::end(ret).__i_) {
        if *c as u8 == b'\n' {
            *c = b' ' as i8;
        }
    }
    core::mem::forget(_s);
}

// --- Operation mutator
// --------------------------------------------------------------

pub static kOperationEmptyStringCandidateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOperationEmptyStringCandidateChance() {
    Tunable::ctor(
        kOperationEmptyStringCandidateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Operation.empty_string_candidate_chance".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an empty string literal is kept as an Operation candidate".as_ptr(),
            __size_: 74,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kOperationMaxAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOperationMaxAttempts() {
    Tunable::ctor(
        kOperationMaxAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Operation.max_attempts".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"candidate nodes the Operation mutator tries before giving up".as_ptr(),
            __size_: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kOperationBinaryOpAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOperationBinaryOpAttempts() {
    Tunable::ctor(
        kOperationBinaryOpAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Operation.binary_op_attempts".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"draws to find a binary operator different from the current one".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kOperationPlainAssignChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOperationPlainAssignChance() {
    Tunable::ctor(
        kOperationPlainAssignChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Operation.plain_assign_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a mutated assignment operator becomes plain `=` rather than a compound one"
                .as_ptr(),
            __size_: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kOperationRandomNumberMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOperationRandomNumberMax() {
    Tunable::ctor(
        kOperationRandomNumberMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Operation.random_number_max".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        1e02,
        1.0,
        1024.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"upper bound of the uniform random replacement for a numeric literal (0..max)".as_ptr(),
            __size_: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kOperationPropertyNameAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOperationPropertyNameAttempts() {
    Tunable::ctor(
        kOperationPropertyNameAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Operation.property_name_attempts".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"draws to find a property name different from the current one".as_ptr(),
            __size_: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kOperationCharEditChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOperationCharEditChance() {
    Tunable::ctor(kOperationCharEditChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"mutators.Operation.char_edit_chance".as_ptr(), __size_: 35, _of: std::marker::PhantomData }, 0.4, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a string literal gets a one-character edit (add, remove or replace) rather than a new value".as_ptr(), __size_: 108, _of: std::marker::PhantomData });
}

/// The regular expression flags that do not change the syntax of the
/// pattern. The `u` and `v` flags do, so the mutator never toggles them.
pub static kSyntaxNeutralRegExpFlags: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"dgimsy".as_ptr(),
        __size_: 6,
        _of: std::marker::PhantomData,
    });

/// A printable ASCII character for a one-character string edit.
pub unsafe fn RandomStringChar(r: *mut Random) -> i8 { *(*RandomStringChar_kChars.p()).op_index(Random::Index(r, 48)) }

pub static RandomStringChar_kChars: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"abcxyzABCXYZ0189 _-.,:/\\'\"`$#@!?%&*+=<>()[]{}|~^".as_ptr(),
        __size_: 48,
        _of: std::marker::PhantomData,
    });

/// True if `pos` is not inside a multi-byte WTF-8 sequence of `s`.
pub unsafe fn IsCharBoundary(s: *const basic_string<i8>, pos: usize) -> bool {
    pos >= <basic_string<i8>>::__Cr_size_const_a6eef(s)
        || (*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(s, pos) as u8 & 0xC0) != 0x80
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationMutator {
    pub base: Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationMutator_vtable {
    pub destroy: unsafe fn(*mut OperationMutator),
    pub delete: unsafe fn(*mut OperationMutator),
    pub description: unsafe fn(*const OperationMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut OperationMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const OperationMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut OperationMutator, i32, i32) -> bool,
}

pub static OperationMutator_VTABLE: rt::Const<(rt::VTable<OperationMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperationMutator_vtable {
        destroy: OperationMutator::dtor,
        delete: |p0| unsafe {
            OperationMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: OperationMutator::Mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl OperationMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    /// Fuzzilli: OperationMutator, weight 1, up to 7 simultaneous.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Operation".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::ctor(
                this as *mut Mutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"changes an operator, literal value or property name in place".as_ptr(),
                    __size_: 60,
                    _of: std::marker::PhantomData,
                },
                1.0,
                false,
                7,
            );
        }
        (*this).base.base.vptr = &raw const OperationMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(candidates, __Cr_vector_Node_ptr_bfb49);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*mut Node>);
            <__Cr_function_8eaa9<*mut Node>>::__Cr_ctor_Lambda_void_Lambda_647_691c6(
                t_1.p(),
                OperationMutator_Mutate_Lambda { r },
            );
            Builder::Collect(candidates, b, t_1.live());
        }
        let _candidates = rt::guard(candidates);
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kOperationMaxAttempts.p()) && !__Cr_vector_Node_ptr_bfb49::empty(candidates) {
            let node = *__Cr_vector_Node_ptr_bfb49::op_index(
                candidates,
                Random::Index(r, __Cr_vector_Node_ptr_bfb49::size(candidates)),
            );
            if Self::MutateNode(this, b, node, ctx) {
                return true;
            }
            attempt = attempt.wrapping_add(1);
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationMutator_Mutate_Lambda {
    pub r: *mut Random,
}

impl OperationMutator_Mutate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        match (*n).kind {
            node_kind::kBinaryExpression
            | node_kind::kLogicalExpression
            | node_kind::kUnaryExpression
            | node_kind::kUpdateExpression
            | node_kind::kAssignmentExpression
            | node_kind::kNumericLiteral
            | node_kind::kBooleanLiteral
            | node_kind::kMemberExpression
            | node_kind::kRegExpLiteral
            | node_kind::kIfStatement => true,
            node_kind::kStringLiteral => {
                !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*Node::Cast::<StringLiteral>(n)).value)
                    || Random::Chance((*this).r, Tunable::call(kOperationEmptyStringCandidateChance.p()))
            }
            _ => false,
        }
    }
}

impl OperationMutator {
    #[inline]
    pub unsafe fn MutateNode(this: *mut Self, b: *mut Builder, node: *mut Node, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        let t = Builder::tree(b);
        match (*node).kind {
            node_kind::kBinaryExpression => {
                let e = Node::Cast::<BinaryExpression>(node);
                if (*(*e).left).base.Is::<{ PrivateIdentifier::kKind }>() {
                    return false;
                }
                let mut op = (*e).op;
                let mut i: i32 = 0;
                while i < Tunable::AsInt(kOperationBinaryOpAttempts.p()) && op == (*e).op {
                    op = CodeGen::RandomBinaryOp(r);
                    i = i.wrapping_add(1);
                }
                if op == binary_op::kExp
                    && ((*(*e).left).base.Is::<{ UnaryExpression::kKind }>()
                        || (*(*e).left).base.Is::<{ AwaitExpression::kKind }>())
                {
                    return false;
                }
                {
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            <basic_string<i8>>::ctor_0(
                                                t_4.p(),
                                                c"binary ".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_4.live()
                                        },
                                        OperatorText_BinaryOp((*e).op),
                                    );
                                    t_3.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_2.live()
                        },
                        OperatorText_BinaryOp(op),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_1.live());
                }
                (*e).op = op;
                true
            }
            node_kind::kLogicalExpression => {
                let e = Node::Cast::<LogicalExpression>(node);
                let mut op = (*e).op;
                while op == (*e).op {
                    op = CodeGen::RandomLogicalOp(r);
                }
                // `a ?? b || c` without parentheses is an error; the printer adds
                // them when precedences mix, so this is safe.
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_5.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_6.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_7.p(),
                                        {
                                            <basic_string<i8>>::ctor_0(
                                                t_8.p(),
                                                c"logical ".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_8.live()
                                        },
                                        OperatorText_LogicalOp((*e).op),
                                    );
                                    t_7.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_6.live()
                        },
                        OperatorText_LogicalOp(op),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_5.live());
                }
                (*e).op = op;
                true
            }
            node_kind::kUnaryExpression => {
                let e = Node::Cast::<UnaryExpression>(node);
                if (*e).op == unary_op::kDelete {
                    return false;
                }
                let mut op = (*e).op;
                while op == (*e).op {
                    op = CodeGen::RandomUnaryOp(r);
                }
                let parent = Builder::ParentOf(b, node);
                if !parent.is_null()
                    && (*parent).Is::<{ BinaryExpression::kKind }>()
                    && (*Node::Cast::<BinaryExpression>(parent)).op == binary_op::kExp
                    && (*Node::Cast::<BinaryExpression>(parent)).left as *mut Node == node
                {
                    // `-x ** 2`
                    return false;
                }
                {
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_9.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_10.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_11.p(),
                                        {
                                            <basic_string<i8>>::ctor_0(
                                                t_12.p(),
                                                c"unary ".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_12.live()
                                        },
                                        OperatorText((*e).op),
                                    );
                                    t_11.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_10.live()
                        },
                        OperatorText(op),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_9.live());
                }
                (*e).op = op;
                true
            }
            node_kind::kUpdateExpression => {
                let e = Node::Cast::<UpdateExpression>(node);
                if Random::Coin(r) {
                    (*e).op =
                        if (*e).op == update_op::kIncrement { update_op::kDecrement } else { update_op::kIncrement };
                    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"update operator flipped".as_ptr());
                } else {
                    (*e).prefix = !(*e).prefix;
                    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"update prefix flipped".as_ptr());
                }
                true
            }
            node_kind::kAssignmentExpression => {
                let e = Node::Cast::<AssignmentExpression>(node);
                if !(*(*e).left).base.Is::<{ Identifier::kKind }>()
                    && !(*(*e).left).base.Is::<{ MemberExpression::kKind }>()
                {
                    return false;
                }
                let mut op: AssignOp = if Random::Chance(r, Tunable::call(kOperationPlainAssignChance.p())) {
                    assign_op::kAssign
                } else {
                    CodeGen::RandomCompoundAssignOp(r)
                };
                if op == (*e).op {
                    return false;
                }
                {
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_13.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_14.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_15.p(),
                                        {
                                            <basic_string<i8>>::ctor_0(
                                                t_16.p(),
                                                c"assignment ".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_16.live()
                                        },
                                        OperatorText_AssignOp((*e).op),
                                    );
                                    t_15.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_14.live()
                        },
                        OperatorText_AssignOp(op),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_13.live());
                }
                (*e).op = op;
                true
            }
            node_kind::kNumericLiteral => {
                let n = Node::Cast::<NumericLiteral>(node);
                let old = (*n).value;
                let mut v: f64 = match Random::Index(r, 8) {
                    0 => old + 1.0,
                    1 => old - 1.0,
                    2 => -old,
                    3 => old * 2.0,
                    4 => *Random::Pick::<f64>(r, Environment::numbers((*ctx).env)),
                    5 => Random::Range(r, 0, Tunable::AsInt(kOperationRandomNumberMax.p()) as isize) as f64,
                    6 => old / 2.0,
                    _ => (Random::Next(r) >> 32) as f64,
                }; // Assigned on every path of the switch below.
                if v == old {
                    return false;
                }
                // Negative numbers as object keys or member names are not literals.
                let parent = Builder::ParentOf(b, node);
                let is_key = !parent.is_null()
                    && (((*parent).Is::<{ Property::kKind }>()
                        && (*Node::Cast::<Property>(parent)).key as *mut Node == node
                        && !(*Node::Cast::<Property>(parent)).computed)
                        || ((*parent).Is::<{ MethodDefinition::kKind }>()
                            && (*Node::Cast::<MethodDefinition>(parent)).key as *mut Node == node
                            && !(*Node::Cast::<MethodDefinition>(parent)).computed)
                        || ((*parent).Is::<{ PropertyDefinition::kKind }>()
                            && (*Node::Cast::<PropertyDefinition>(parent)).key as *mut Node == node
                            && !(*Node::Cast::<PropertyDefinition>(parent)).computed));
                if is_key && (v < 0.0 || v != v || isinf_f64(v)) {
                    v = abs_f64(if v == v { v } else { 1.0 });
                }
                if is_key && isinf_f64(v) {
                    v = 1.0;
                }
                (*n).value = v;
                (*n).raw = basic_string_view::<i8, char_traits_i8>::new();
                {
                    rt::temp!(t_17, basic_string<i8>);
                    StringPrintf(t_17.p(), c"number %g -> %g".as_ptr(), rt::va!(old, v));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_17.live());
                }
                true
            }
            node_kind::kBooleanLiteral => {
                let lit = Node::Cast::<BooleanLiteral>(node);
                (*lit).value = !(*lit).value;
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"boolean flipped".as_ptr());
                true
            }
            node_kind::kStringLiteral => {
                let s = Node::Cast::<StringLiteral>(node);
                let parent = Builder::ParentOf(b, node);
                if !parent.is_null()
                    && (*parent).Is::<{ ExpressionStatement::kKind }>()
                    && (*Node::Cast::<ExpressionStatement>(parent)).is_directive
                {
                    return false;
                }
                if !parent.is_null() && (*parent).Is::<{ ImportExpression::kKind }>() {
                    return false;
                }
                rt::local!(old, basic_string<i8>);
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(old, &raw const (*s).value);
                let _old = rt::guard(old);
                rt::local!(v, basic_string<i8>);
                <basic_string<i8>>::ctor(v);
                let _v = rt::guard(v);
                if Random::Chance(r, Tunable::call(kOperationCharEditChance.p())) {
                    // One character added, removed or replaced (Fuzzilli's
                    // OperationMutator edits strings the same way).
                    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(v, old);
                    let pos = Random::Index(r, <basic_string<i8>>::__Cr_size_const_a6eef(old).wrapping_add(1));
                    let action: usize =
                        if <basic_string<i8>>::__Cr_empty_const_672c8(old) { 0 } else { Random::Index(r, 3) };
                    if !IsCharBoundary(old, pos) {
                        return false;
                    }
                    if action == 0 {
                        <basic_string<i8>>::insert_usize_usize_i8(v, pos, 1, RandomStringChar(r));
                    } else if pos >= <basic_string<i8>>::__Cr_size_const_a6eef(old)
                        || *<basic_string<i8>>::__Cr_op_index_usize_7901d(old, pos) as u8 >= 0x80
                    {
                        // Only ASCII characters are removed or replaced.
                        return false;
                    } else if action == 1 {
                        <basic_string<i8>>::erase_usize(v, pos, 1);
                    } else {
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(v, pos) = RandomStringChar(r);
                    }
                } else {
                    match Random::Index(r, 5) {
                        0 => {
                            let t_21: allocator<i8> = rt::zeroed!(allocator<i8>);
                            rt::temp!(t_18, basic_string<i8>);
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(v, {
                                let p_19 = Random::Pick::<basic_string_view<i8, char_traits_i8>>(
                                    r,
                                    Environment::strings((*ctx).env),
                                );
                                <basic_string<i8>>::ctor_string_view_0(t_18.p(), *p_19, t_21);
                                t_18.live()
                            });
                        }
                        1 => {
                            let t_25: allocator<i8> = rt::zeroed!(allocator<i8>);
                            rt::temp!(t_22, basic_string<i8>);
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(v, {
                                let p_23 = Random::Pick::<basic_string_view<i8, char_traits_i8>>(
                                    r,
                                    Environment::property_names((*ctx).env),
                                );
                                <basic_string<i8>>::ctor_string_view_0(t_22.p(), *p_23, t_25);
                                t_22.live()
                            });
                        }
                        2 => {
                            rt::temp!(t_26, basic_string<i8>);
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(v, {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(t_26.p(), old, old);
                                t_26.live()
                            });
                        }
                        3 => {
                            rt::temp!(t_27, basic_string<i8>);
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(v, {
                                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                                    t_27.p(),
                                    old,
                                    0,
                                    <basic_string<i8>>::__Cr_size_const_a6eef(old) / 2,
                                );
                                t_27.live()
                            });
                        }
                        _ => {
                            rt::temp!(t_28, basic_string<i8>);
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(v, {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_28.p(),
                                    old,
                                    c"x".as_ptr(),
                                );
                                t_28.live()
                            });
                        }
                    }
                }
                if op_eq_i8_char_traits_i8_allocator_i8_string_ref(v, old) {
                    return false;
                }
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*s).value, v);
                (*s).raw = basic_string_view::<i8, char_traits_i8>::new();
                {
                    rt::temp!(t_34, basic_string<i8>);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, basic_string<i8>);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, basic_string<i8>);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_29.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_30.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_31.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_3740(
                                                t_32.p(),
                                                c"string \"".as_ptr(),
                                                {
                                                    if <basic_string<i8>>::__Cr_size_const_a6eef(old) > 20 {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                            t_33.p(),
                                                            {
                                                                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                                                                    t_34.p(),
                                                                    old,
                                                                    0,
                                                                    20,
                                                                );
                                                                t_34.live()
                                                            },
                                                            c"...".as_ptr(),
                                                        );
                                                    } else {
                                                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_33.p(), old);
                                                    }
                                                    t_33.live()
                                                },
                                            );
                                            t_32.live()
                                        },
                                        c"\" -> \"".as_ptr(),
                                    );
                                    t_31.live()
                                },
                                {
                                    if <basic_string<i8>>::__Cr_size_const_a6eef(v) > 20 {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_35.p(),
                                            {
                                                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                                                    t_36.p(),
                                                    v,
                                                    0,
                                                    20,
                                                );
                                                t_36.live()
                                            },
                                            c"...".as_ptr(),
                                        );
                                    } else {
                                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_35.p(), v);
                                    }
                                    t_35.live()
                                },
                            );
                            t_30.live()
                        },
                        c"\"".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_29.live());
                }
                true
            }
            node_kind::kMemberExpression => {
                let m = Node::Cast::<MemberExpression>(node);
                if (*m).computed
                    || !(*(*m).property).base.Is::<{ Identifier::kKind }>()
                    || (*(*m).object).base.Is::<{ Super::kKind }>()
                {
                    return false;
                }
                let old = (*Node::Cast::<Identifier>((*m).property as *mut Node)).name;
                let mut name = old;
                // Type-directed names when the object is a known variable.
                let type_ = Builder::GuessType_Expression_ptr((*m).object);
                let bt = Environment::ForType((*ctx).env, type_);
                let mut i: i32 = 0;
                while i < Tunable::AsInt(kOperationPropertyNameAttempts.p()) && op_eq_i8_char_traits_i8_1(name, old) {
                    if !bt.is_null() && Random::Coin(r) {
                        if !vector_BuiltinFunction::empty(&raw const (*bt).methods) && Random::Coin(r) {
                            name = (*Random::Pick::<BuiltinFunction>(r, &raw const (*bt).methods)).name;
                        } else if !vector_string_view::empty(&raw const (*bt).properties) {
                            name =
                                *Random::Pick::<basic_string_view<i8, char_traits_i8>>(r, &raw const (*bt).properties);
                        }
                    } else {
                        name = *Random::Pick::<basic_string_view<i8, char_traits_i8>>(
                            r,
                            Environment::property_names((*ctx).env),
                        );
                    }
                    if !IsIdentifierName(name) {
                        name = old;
                    }
                    i = i.wrapping_add(1);
                }
                if op_eq_i8_char_traits_i8_1(name, old) {
                    return false;
                }
                (*m).property = Id(t, name) as *mut Expression;
                {
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, basic_string<i8>);
                    rt::temp!(t_38, basic_string<i8>);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_37, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_37.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_38.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_39.p(), c"property .".as_ptr(), {
                                        <basic_string<i8>>::ctor_string_view_0(
                                            t_40.p(),
                                            old,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_40.live()
                                    });
                                    t_39.live()
                                },
                                c" -> .".as_ptr(),
                            );
                            t_38.live()
                        },
                        {
                            <basic_string<i8>>::ctor_string_view_0(t_41.p(), name, rt::zeroed!(allocator<i8>));
                            t_41.live()
                        },
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_37.live());
                }
                true
            }
            node_kind::kRegExpLiteral => {
                // Toggles one flag that does not change the pattern syntax.
                let re = Node::Cast::<RegExpLiteral>(node);
                let flag = *(*kSyntaxNeutralRegExpFlags.p()).op_index(Random::Index(r, 6));
                rt::local!(flags, basic_string<i8>);
                <basic_string<i8>>::ctor_string_view_0(flags, (*re).regexp_flags, rt::zeroed!(allocator<i8>));
                let _flags = rt::guard(flags);
                let at = <basic_string<i8>>::find(flags, flag, 0);
                if at == usize::MAX {
                    <basic_string<i8>>::push_back(flags, flag);
                } else {
                    <basic_string<i8>>::erase_usize(flags, at, 1);
                }
                {
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, basic_string<i8>);
                    rt::temp!(t_42, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_42.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_43.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_44.p(), c"regexp flags /".as_ptr(), {
                                        <basic_string<i8>>::ctor_string_view_0(
                                            t_45.p(),
                                            (*re).regexp_flags,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_45.live()
                                    });
                                    t_44.live()
                                },
                                c" -> /".as_ptr(),
                            );
                            t_43.live()
                        },
                        flags,
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_42.live());
                }
                (*re).regexp_flags = Tree::Intern(t, <basic_string<i8>>::to_string_view(flags));
                true
            }
            node_kind::kIfStatement => {
                // Inverts the condition (Fuzzilli: BeginIf.inverted), or removes an
                // inversion.
                let s = Node::Cast::<IfStatement>(node);
                if (*(*s).test).base.Is::<{ UnaryExpression::kKind }>()
                    && (*Node::Cast::<UnaryExpression>((*s).test as *mut Node)).op == unary_op::kNot
                {
                    (*s).test = (*Node::Cast::<UnaryExpression>((*s).test as *mut Node)).argument;
                    <basic_string<i8>>::op_assign_i8_ptr(
                        &raw mut (*ctx).detail,
                        c"if condition: inversion removed".as_ptr(),
                    );
                } else {
                    (*s).test = Unary(t, unary_op::kNot, (*s).test) as *mut Expression;
                    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"if condition inverted".as_ptr());
                }
                Builder::Invalidate(b);
                true
            }
            _ => false,
        }
    }
}

// --- Input mutator
// -------------------------------------------------------------------

pub static kInputSkipUndefinedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kInputSkipUndefinedChance() {
    Tunable::ctor(
        kInputSkipUndefinedChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Input.skip_undefined_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a reference to `undefined` is skipped as an Input candidate".as_ptr(),
            __size_: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kInputMaxAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kInputMaxAttempts() {
    Tunable::ctor(
        kInputMaxAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Input.max_attempts".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"identifier references the Input mutator tries before giving up".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kInputTypeMismatchChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kInputTypeMismatchChance() {
    Tunable::ctor(
        kInputTypeMismatchChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Input.type_mismatch_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a visible variable of a different type is an acceptable replacement".as_ptr(),
            __size_: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kInputLiteralChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kInputLiteralChance() {
    Tunable::ctor(
        kInputLiteralChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Input.literal_chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a value reference is replaced by a literal rather than another variable"
                .as_ptr(),
            __size_: 88,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kInputSubtypeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kInputSubtypeChance() {
    Tunable::ctor(kInputSubtypeChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"mutators.Input.subtype_chance".as_ptr(), __size_: 29, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a visible variable of an object subtype (an array, a map, a function and others) is an acceptable replacement for an object".as_ptr(), __size_: 140, _of: std::marker::PhantomData });
}

/// Types whose values are objects with a more specific behavior. A variable
/// of such a type can replace a plain object. Fuzzilli's InputMutator
/// (aware) uses subtypes the same way.
pub unsafe fn IsObjectSubtype(type_: JsType) -> bool {
    match type_ {
        js_type::kArray
        | js_type::kFunction
        | js_type::kClass
        | js_type::kRegExp
        | js_type::kMap
        | js_type::kSet
        | js_type::kPromise
        | js_type::kTypedArray
        | js_type::kArrayBuffer
        | js_type::kDate
        | js_type::kError
        | js_type::kDataView
        | js_type::kSharedArrayBuffer
        | js_type::kWeakMap
        | js_type::kWeakSet
        | js_type::kWeakRef
        | js_type::kFinalizationRegistry
        | js_type::kIterator
        | js_type::kDisposableStack
        | js_type::kAsyncDisposableStack
        | js_type::kTemporalInstant
        | js_type::kTemporalDuration
        | js_type::kTemporalPlainDate
        | js_type::kTemporalPlainTime
        | js_type::kTemporalPlainDateTime
        | js_type::kTemporalPlainYearMonth
        | js_type::kTemporalPlainMonthDay
        | js_type::kTemporalZonedDateTime
        | js_type::kIntlLocale => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputMutator {
    pub base: Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputMutator_vtable {
    pub destroy: unsafe fn(*mut InputMutator),
    pub delete: unsafe fn(*mut InputMutator),
    pub description: unsafe fn(*const InputMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut InputMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const InputMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut InputMutator, i32, i32) -> bool,
}

pub static InputMutator_VTABLE: rt::Const<(rt::VTable<InputMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InputMutator_vtable {
        destroy: InputMutator::dtor,
        delete: |p0| unsafe {
            InputMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: InputMutator::Mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl InputMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    /// Fuzzilli: InputMutator (loose 2 + aware 1), up to 7 simultaneous.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Input".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::ctor(
                this as *mut Mutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"replaces a variable reference by another visible variable".as_ptr(),
                    __size_: 57,
                    _of: std::marker::PhantomData,
                },
                3.0,
                false,
                7,
            );
        }
        (*this).base.base.vptr = &raw const InputMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        let scopes = Builder::scopes(b);
        rt::local!(candidates, __Cr_vector_Node_ptr_bfb49);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*mut Node>);
            <__Cr_function_8eaa9<*mut Node>>::__Cr_ctor_Lambda_void_Lambda_647_c43d5(
                t_1.p(),
                InputMutator_Mutate_Lambda { scopes, r, b },
            );
            Builder::Collect(candidates, b, t_1.live());
        }
        let _candidates = rt::guard(candidates);
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kInputMaxAttempts.p()) && !__Cr_vector_Node_ptr_bfb49::empty(candidates) {
            'next: {
                let id = Node::Cast::<Identifier>(*__Cr_vector_Node_ptr_bfb49::op_index(
                    candidates,
                    Random::Index(r, __Cr_vector_Node_ptr_bfb49::size(candidates)),
                ));
                let role = Builder::RoleOf(b, &raw mut (*id).base.base);
                rt::local!(visible, vector_Variable);
                Builder::VisibleAt(visible, b, &raw mut (*id).base.base);
                let _visible = rt::guard(visible);
                let binding = ScopeAnalysis::BindingOf(scopes, id);
                let type_: JsType = if !binding.is_null() { Builder::GuessType(b, binding) } else { js_type::kUnknown };
                let mut options = vector_const_Variable_ptr::new();
                let _options = rt::guard(&raw mut options);
                for v in rt::each(vector_Variable::begin(visible).__i_, vector_Variable::end(visible).__i_) {
                    if op_eq_i8_char_traits_i8_1((*v).name, (*id).name) {
                        continue;
                    }
                    if {
                        rt::temp!(t_2, Builder_Context);
                        op_eq_i8_char_traits_i8_1(
                            (*v).name,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"arguments".as_ptr(),
                                __size_: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) && !(*{
                            Builder::ContextAt(t_2.p(), b, &raw mut (*id).base.base);
                            t_2.live()
                        })
                        .has_arguments
                    } {
                        continue;
                    }
                    if role == expression_role::kTarget
                        && ((*v).is_constant
                            || op_eq_i8_char_traits_i8_1(
                                (*v).name,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"arguments".as_ptr(),
                                    __size_: 9,
                                    _of: std::marker::PhantomData,
                                },
                            ))
                    {
                        continue;
                    }
                    if type_ == js_type::kUnknown
                        || (*v).type_ == type_
                        || (*v).type_ == js_type::kUnknown
                        || (type_ == js_type::kObject
                            && IsObjectSubtype((*v).type_)
                            && Random::Chance(r, Tunable::call(kInputSubtypeChance.p())))
                        || Random::Chance(r, Tunable::call(kInputTypeMismatchChance.p()))
                    {
                        vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut options, v);
                    }
                }
                if role == expression_role::kValue && Random::Chance(r, Tunable::call(kInputLiteralChance.p())) {
                    // Replace by a literal of the same type instead.
                    rt::local!(gen_, GenContext);
                    ContextForNode(gen_, b, &raw mut (*id).base.base, ctx);
                    let _gen = rt::guard(gen_);
                    let mut cg = CodeGen::new(gen_);
                    rt::local!(old, basic_string<i8>);
                    <basic_string<i8>>::ctor_string_view_0(old, (*id).name, rt::zeroed!(allocator<i8>));
                    let _old = rt::guard(old);
                    if !ReplaceAnchored(b, &raw mut (*id).base.base, CodeGen::Literal(&raw mut cg, type_) as *mut Node)
                        .is_null()
                    {
                        {
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, basic_string<i8>);
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(t_4.p(), c"input ".as_ptr(), old);
                                    t_4.live()
                                },
                                c" -> literal".as_ptr(),
                            );
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_3.live());
                        }
                        return true;
                    }
                    break 'next;
                }
                if vector_const_Variable_ptr::empty(&raw const options) {
                    break 'next;
                }
                let choice = *vector_const_Variable_ptr::op_index(
                    &raw mut options,
                    Random::Index(r, vector_const_Variable_ptr::size(&raw const options)),
                );
                // Don't create `delete name` in strict code.
                let parent = Builder::ParentOf(b, &raw mut (*id).base.base);
                if !parent.is_null()
                    && (*parent).Is::<{ UnaryExpression::kKind }>()
                    && (*Node::Cast::<UnaryExpression>(parent)).op == unary_op::kDelete
                {
                    break 'next;
                }
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_5.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_6.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_7.p(), c"input ".as_ptr(), {
                                        <basic_string<i8>>::ctor_string_view_0(
                                            t_8.p(),
                                            (*id).name,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_8.live()
                                    });
                                    t_7.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_6.live()
                        },
                        {
                            <basic_string<i8>>::ctor_string_view_0(t_9.p(), (*choice).name, rt::zeroed!(allocator<i8>));
                            t_9.live()
                        },
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_5.live());
                }
                (*id).name = Tree::Intern(Builder::tree(b), (*choice).name);
                Builder::Invalidate(b);
                return true;
            }
            attempt = attempt.wrapping_add(1);
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputMutator_Mutate_Lambda {
    pub scopes: *mut ScopeAnalysis,
    pub r: *mut Random,
    pub b: *mut Builder,
}

impl InputMutator_Mutate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        if !(*n).Is::<{ Identifier::kKind }>() {
            return false;
        }
        let id = Node::Cast::<Identifier>(n);
        if !ScopeAnalysis::IsReference((*this).scopes, id) {
            return false;
        }
        if op_eq_i8_char_traits_i8_1(
            (*id).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"undefined".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) && Random::Chance((*this).r, Tunable::call(kInputSkipUndefinedChance.p()))
        {
            return false;
        }
        Builder::RoleOf((*this).b, n) != expression_role::kNotReplaceable
    }
}

// --- Remove mutator
// -----------------------------------------------------------------

pub static kRemoveElementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRemoveElementChance() {
    Tunable::ctor(
        kRemoveElementChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Remove.element_chance".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of removing an argument, element or property instead of a statement".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kRemoveMaxAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRemoveMaxAttempts() {
    Tunable::ctor(
        kRemoveMaxAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Remove.max_attempts".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"statement slots the Remove mutator tries before giving up".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveMutator {
    pub base: Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveMutator_vtable {
    pub destroy: unsafe fn(*mut RemoveMutator),
    pub delete: unsafe fn(*mut RemoveMutator),
    pub description: unsafe fn(*const RemoveMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut RemoveMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const RemoveMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut RemoveMutator, i32, i32) -> bool,
}

pub static RemoveMutator_VTABLE: rt::Const<(rt::VTable<RemoveMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoveMutator_vtable {
        destroy: RemoveMutator::dtor,
        delete: |p0| unsafe {
            RemoveMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: RemoveMutator::Mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl RemoveMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    /// No Fuzzilli counterpart: weight 0 by default (enable with
    /// --mutator-weights).
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Remove".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::ctor(
                this as *mut Mutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"removes a statement, argument, element or property".as_ptr(),
                    __size_: 50,
                    _of: std::marker::PhantomData,
                },
                0.0,
                false,
                1,
            );
        }
        (*this).base.base.vptr = &raw const RemoveMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        if Random::Chance(r, Tunable::call(kRemoveElementChance.p())) && Self::RemoveElement(this, b, ctx) {
            return true;
        }
        rt::local!(slots, __Cr_vector_Slot_60d2d);
        Builder::StatementSlots(slots, b);
        let _slots = rt::guard(slots);
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kRemoveMaxAttempts.p()) && !__Cr_vector_Slot_60d2d::empty(slots) {
            'next: {
                let slot =
                    __Cr_vector_Slot_60d2d::op_index(slots, Random::Index(r, __Cr_vector_Slot_60d2d::size(slots)))
                        as *const Builder_Slot;
                let s = Builder_Slot::statement(slot);
                if s.is_null() || IsDirective(s) {
                    break 'next;
                }
                // Removing a declaration that later code still uses only produces a
                // ReferenceError: never do that.
                if {
                    let mut t_3 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_2, __Cr_vector_Node_ptr_bfb49);
                    rt::temp!(t_1, vector_Binding_ptr);
                    Builder::EscapingBindings(
                        t_1.p(),
                        b,
                        {
                            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                t_2.p(),
                                initializer_list::<*mut Node> {
                                    __begin_: {
                                        t_3 = [s as *mut Node];
                                        &raw const t_3
                                    } as *const *mut Node,
                                    __size_: 1,
                                },
                            );
                            t_2.live()
                        },
                        /* block_scoped_only= */ false,
                    );
                    !vector_Binding_ptr::empty(t_1.live())
                } {
                    break 'next;
                }
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_4.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_5.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_6.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_7.p(),
                                                {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_8.p(),
                                                        c"removed ".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_8.live()
                                                },
                                                (*s).base.kind_name(),
                                            );
                                            t_7.live()
                                        },
                                        c" `".as_ptr(),
                                    );
                                    t_6.live()
                                },
                                {
                                    Describe(t_9.p(), s as *mut Node);
                                    t_9.live()
                                },
                            );
                            t_5.live()
                        },
                        c"`".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_4.live());
                }
                Builder::Remove(b, slot);
                return true;
            }
            attempt = attempt.wrapping_add(1);
        }
        false
    }

    #[inline]
    pub unsafe fn RemoveElement(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(candidates, __Cr_vector_Node_ptr_bfb49);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*mut Node>);
            <__Cr_function_8eaa9<*mut Node>>::__Cr_ctor_Lambda_void_Lambda_647_3485f(
                t_1.p(),
                RemoveMutator_RemoveElement_Lambda { _empty: 0 },
            );
            Builder::Collect(candidates, b, t_1.live());
        }
        let _candidates = rt::guard(candidates);
        if __Cr_vector_Node_ptr_bfb49::empty(candidates) {
            return false;
        }
        let node = *__Cr_vector_Node_ptr_bfb49::op_index(
            candidates,
            Random::Index(r, __Cr_vector_Node_ptr_bfb49::size(candidates)),
        );
        match (*node).kind {
            node_kind::kCallExpression => {
                let args = &raw mut (*Node::Cast::<CallExpression>(node)).arguments;
                __Cr_vector_Expression_ptr_1a37f::__Cr_erase_T_95407(
                    args,
                    __wrap_iter::<*const *mut Expression>::new_T_56(
                        __Cr_vector_Expression_ptr_1a37f::begin(args).__Cr_op_add_isize_const_972f5(Random::Index(
                            r,
                            __Cr_vector_Expression_ptr_1a37f::size(args),
                        )
                            as isize),
                    ),
                );
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"removed call argument".as_ptr());
            }
            node_kind::kNewExpression => {
                let args = &raw mut (*Node::Cast::<NewExpression>(node)).arguments;
                __Cr_vector_Expression_ptr_1a37f::__Cr_erase_T_95407(
                    args,
                    __wrap_iter::<*const *mut Expression>::new_T_56(
                        __Cr_vector_Expression_ptr_1a37f::begin(args).__Cr_op_add_isize_const_972f5(Random::Index(
                            r,
                            __Cr_vector_Expression_ptr_1a37f::size(args),
                        )
                            as isize),
                    ),
                );
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"removed constructor argument".as_ptr());
            }
            node_kind::kArrayExpression => {
                let elements = &raw mut (*Node::Cast::<ArrayExpression>(node)).elements;
                __Cr_vector_Expression_ptr_1a37f::__Cr_erase_T_95407(
                    elements,
                    __wrap_iter::<*const *mut Expression>::new_T_56(
                        __Cr_vector_Expression_ptr_1a37f::begin(elements).__Cr_op_add_isize_const_972f5(Random::Index(
                            r,
                            __Cr_vector_Expression_ptr_1a37f::size(elements),
                        )
                            as isize),
                    ),
                );
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"removed array element".as_ptr());
            }
            node_kind::kObjectExpression => {
                let props = &raw mut (*Node::Cast::<ObjectExpression>(node)).properties;
                __Cr_vector_Node_ptr_bfb49::__Cr_erase_T_95407(
                    props,
                    __wrap_iter::<*const *mut Node>::new_T_56(
                        __Cr_vector_Node_ptr_bfb49::begin(props).__Cr_op_add_isize_const_972f5(Random::Index(
                            r,
                            __Cr_vector_Node_ptr_bfb49::size(props),
                        )
                            as isize),
                    ),
                );
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"removed object property".as_ptr());
            }
            _ => return false,
        }
        Builder::Invalidate(b);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveMutator_RemoveElement_Lambda {
    pub _empty: u8,
}

impl RemoveMutator_RemoveElement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        match (*n).kind {
            node_kind::kCallExpression => {
                !__Cr_vector_Expression_ptr_1a37f::empty(&raw const (*Node::Cast::<CallExpression>(n)).arguments)
            }
            node_kind::kNewExpression => {
                !__Cr_vector_Expression_ptr_1a37f::empty(&raw const (*Node::Cast::<NewExpression>(n)).arguments)
            }
            node_kind::kArrayExpression => {
                !__Cr_vector_Expression_ptr_1a37f::empty(&raw const (*Node::Cast::<ArrayExpression>(n)).elements)
            }
            node_kind::kObjectExpression => {
                !__Cr_vector_Node_ptr_bfb49::empty(&raw const (*Node::Cast::<ObjectExpression>(n)).properties)
            }
            _ => false,
        }
    }
}

// --- Insert (code generation) mutator
// --------------------------------------------------

pub static kInsertSlotAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kInsertSlotAttempts() {
    Tunable::ctor(
        kInsertSlotAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Insert.slot_attempts".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"slots drawn to find one with a function in scope when preferring functions".as_ptr(),
            __size_: 74,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kInsertExtraContinueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kInsertExtraContinueChance() {
    Tunable::ctor(
        kInsertExtraContinueChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Insert.extra_continue_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of inserting one more generator output beyond the minimum (geometric)".as_ptr(),
            __size_: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kInsertMemberSlotWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kInsertMemberSlotWeight() {
    Tunable::ctor(kInsertMemberSlotWeight.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"mutators.Insert.member_slot_weight".as_ptr(), __size_: 34, _of: std::marker::PhantomData }, 1.0, 0.0, 1e02, basic_string_view::<i8, char_traits_i8> { __data_: c"weight of a member slot (class body or object literal) against a statement slot when CodeGen picks where to insert".as_ptr(), __size_: 114, _of: std::marker::PhantomData });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertMutator {
    pub base: Mutator,
    pub generator_names_: vector_string,
    pub prefer_functions_: bool,
    pub min_count_: i32,
    pub extra_count_: i32,
    pub at_top_: bool,
    pub cannot_throw_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertMutator_vtable {
    pub destroy: unsafe fn(*mut InsertMutator),
    pub delete: unsafe fn(*mut InsertMutator),
    pub description: unsafe fn(*const InsertMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut InsertMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const InsertMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut InsertMutator, i32, i32) -> bool,
}

pub static InsertMutator_VTABLE: rt::Const<(rt::VTable<InsertMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InsertMutator_vtable {
        destroy: InsertMutator::dtor,
        delete: |p0| unsafe {
            InsertMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: InsertMutator::Mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        SetInsertCounts: InsertMutator::SetInsertCounts,
    },
},));

impl InsertMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string::__Cr_dtor_617c0(&raw mut (*this).generator_names_);
        Mutator::dtor(this as *mut Mutator);
    }

    /// Inserts between min_count and min_count + extra_count generator outputs
    /// (geometrically distributed) at a random slot, or at the top of the
    /// program with `at_top` (the "fresh values" prefix every mutation chain
    /// starts with, after Fuzzilli's buildPrefix()). `max_simultaneous` slots
    /// may be filled per application (Fuzzilli's CodeGenMutator: 3).
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *mut basic_string<i8>,
        description: basic_string_view<i8, char_traits_i8>,
        weight: f64,
        generator_names: *mut vector_string,
        prefer_functions: bool,
        min_count: i32,
        extra_count: i32,
        at_top: bool,
        max_simultaneous: i32,
        cannot_throw: bool,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            Mutator::ctor(this as *mut Mutator, t_1.live(), description, weight, false, max_simultaneous);
        }
        (*this).base.base.vptr = &raw const InsertMutator_VTABLE.0.0.slots as *const rt::Table;
        (*this).generator_names_ = vector_string::__Cr_new_T_8c437(generator_names);
        (*this).prefer_functions_ = prefer_functions;
        (*this).min_count_ = min_count;
        (*this).extra_count_ = extra_count;
        (*this).at_top_ = at_top;
        (*this).cannot_throw_ = cannot_throw;
    }

    /// How many generator outputs one application inserts: min_count plus a
    /// geometrically distributed 0..extra_count.
    #[inline]
    pub unsafe fn SetInsertCounts(this: *mut Self, min_count: i32, extra_count: i32) -> bool {
        (*this).min_count_ = min_count;
        (*this).extra_count_ = extra_count;
        true
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        let mut slot = Builder_Slot::new();
        // Like Fuzzilli's CodeGenMutator, CodeGen also inserts into class bodies
        // and object literals: member slots compete with statement slots.
        if !(*this).at_top_
            && vector_string::empty(&raw const (*this).generator_names_)
            && Tunable::call(kInsertMemberSlotWeight.p()) > 0.0
        {
            rt::local!(member_slots, vector_MemberSlot);
            Builder::MemberSlots(member_slots, b);
            let _member_slots = rt::guard(member_slots);
            if !vector_MemberSlot::empty(member_slots) {
                let members = Tunable::call(kInsertMemberSlotWeight.p()) * vector_MemberSlot::size(member_slots) as f64;
                let statements: f64 = {
                    rt::temp!(t_1, __Cr_vector_Slot_60d2d);
                    Builder::InsertionSlots(t_1.p(), b);
                    __Cr_vector_Slot_60d2d::size(t_1.live()) as f64
                };
                if Random::Chance(r, members / (members + statements)) {
                    return Self::InsertMembers(this, b, ctx, Random::Pick_83::<Builder_MemberSlot>(r, member_slots));
                }
            }
        }
        if (*this).at_top_ {
            rt::local!(slots, __Cr_vector_Slot_60d2d);
            Builder::InsertionSlots(slots, b);
            let _slots = rt::guard(slots);
            for s in rt::each(__Cr_vector_Slot_60d2d::begin(slots).__i_, __Cr_vector_Slot_60d2d::end(slots).__i_) {
                if (*s).owner == Builder::root(b) as *mut Node {
                    slot = *s;
                    break;
                }
            }
            if !Builder_Slot::valid(&raw const slot) {
                return false;
            }
        }
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kInsertSlotAttempts.p()) && !(*this).at_top_ {
            {
                slot = Builder::RandomInsertionSlot(b);
                if !Builder_Slot::valid(&raw const slot) {
                    return false;
                }
                if !(*this).prefer_functions_ {
                    break;
                }
                rt::local!(visible, vector_Variable);
                Builder::VisibleAtSlot(visible, b, &raw const slot);
                let _visible = rt::guard(visible);
                if {
                    rt::temp!(t_2, vector_Variable);
                    Builder::OfType(t_2.p(), visible, js_type::kFunction);
                    !vector_Variable::empty(t_2.live())
                } {
                    break;
                }
            }
            attempt = attempt.wrapping_add(1);
        }
        rt::local!(gen_, GenContext);
        ContextForSlot(gen_, b, &raw const slot, ctx);
        let _gen = rt::guard(gen_);
        (*gen_).cannot_throw = (*this).cannot_throw_;
        let mut out = __Cr_vector_Statement_ptr_35b77::new();
        let _out = rt::guard(&raw mut out);
        (*gen_).out = &raw mut out;
        let count = (*this).min_count_.wrapping_add(Random::SmallCount(
            r,
            (*this).extra_count_,
            Tunable::call(kInsertExtraContinueChance.p()),
        ));
        rt::local!(names, basic_string<i8>);
        <basic_string<i8>>::ctor(names);
        let _names = rt::guard(names);
        for _ in 0..count {
            let g = Self::PickGenerator(this, gen_);
            if g.is_null() {
                break;
            }
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Component::stats(g as *mut Component)).invocations.base,
                0,
            );
            let before = __Cr_vector_Statement_ptr_35b77::size(&raw const out);
            if FnGenerator::Generate(g as *mut FnGenerator, gen_, &raw mut out)
                && __Cr_vector_Statement_ptr_35b77::size(&raw const out) > before
            {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Component::stats(g as *mut Component)).produced.base,
                    0,
                );
                NoteGeneratorUsed(g);
                if !<basic_string<i8>>::__Cr_empty_const_672c8(names) {
                    <basic_string<i8>>::op_add_assign(names, b'+' as i8);
                }
                <basic_string<i8>>::op_add_assign_string_ref(names, Component::name(g as *const Component));
            } else {
                __Cr_vector_Statement_ptr_35b77::__Cr_resize_usize_7584b(&raw mut out, before);
            }
        }
        if __Cr_vector_Statement_ptr_35b77::empty(&raw const out) {
            return false;
        }
        Builder::InsertAll(b, &raw const slot, &raw const out);
        {
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"inserted ".as_ptr(), names);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_3.live());
        }
        true
    }

    /// Inserts the output of one member generator at `slot`.
    #[inline]
    pub unsafe fn InsertMembers(
        this: *mut Self,
        b: *mut Builder,
        ctx: *mut MutationContext,
        slot: *const Builder_MemberSlot,
    ) -> bool {
        rt::local!(gen_, GenContext);
        ContextForNode(gen_, b, (*slot).owner, ctx);
        let _gen = rt::guard(gen_);
        let mut members = __Cr_vector_Node_ptr_bfb49::new();
        let _members = rt::guard(&raw mut members);
        let mut unused = __Cr_vector_Statement_ptr_35b77::new();
        let _unused = rt::guard(&raw mut unused);
        (*gen_).member_owner = (*slot).owner;
        (*gen_).member_out = &raw mut members;
        let g = Self::PickGenerator(this, gen_);
        if g.is_null() {
            return false;
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Component::stats(g as *mut Component)).invocations.base,
            0,
        );
        if !FnGenerator::Generate(g as *mut FnGenerator, gen_, &raw mut unused)
            || __Cr_vector_Node_ptr_bfb49::empty(&raw const members)
        {
            return false;
        }
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Component::stats(g as *mut Component)).produced.base,
            0,
        );
        NoteGeneratorUsed(g);
        let mut cursor = *slot;
        for member in rt::values(
            __Cr_vector_Node_ptr_bfb49::begin(&raw mut members).__i_,
            __Cr_vector_Node_ptr_bfb49::end(&raw mut members).__i_,
        ) {
            Builder::InsertMember(b, &raw const cursor, member);
            cursor.index = cursor.index.wrapping_add(1);
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(
                t_1.p(),
                c"inserted member ".as_ptr(),
                Component::name(g as *const Component),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_1.live());
        }
        true
    }

    /// Asks the generator strategy for one generator that is applicable here
    /// and, if this mutator has a generator list, on that list.
    #[inline]
    pub unsafe fn PickGenerator(this: *mut Self, gen_: *const GenContext) -> *mut Generator {
        let set = (*gen_).generators;
        let eligible = InsertMutator_PickGenerator_Lambda { this_: this, gen_ };
        let index: usize = {
            rt::temp!(t_2, __Cr_function_8eaa9<*const Generator>);
            let this_1 = GeneratorSet::selector(set);
            ((**(this_1 as *const *const Selector_vtable<Generator>)).Pick)(
                this_1,
                GeneratorSet::candidates(set),
                Builder::rng((*gen_).builder),
                {
                    <__Cr_function_8eaa9<*const Generator>>::__Cr_ctor_Lambda_void_Lambda_647_541a8(t_2.p(), eligible);
                    t_2.live()
                },
            )
        };
        if index == kNoChoice {
            std::ptr::null_mut::<Generator>()
        } else {
            *vector_Generator_ptr::op_index_const(GeneratorSet::candidates(set), index)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertMutator_PickGenerator_Lambda {
    pub this_: *mut InsertMutator,
    pub gen_: *const GenContext,
}

impl InsertMutator_PickGenerator_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, g: *const Generator) -> bool {
        if !vector_string::empty(&raw const (*(*this).this_).generator_names_)
            && __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
                find___wrap_iter_string_ptr_string(
                    vector_string::begin(&raw mut (*(*this).this_).generator_names_),
                    vector_string::end(&raw mut (*(*this).this_).generator_names_),
                    Component::name(g as *const Component),
                ),
                vector_string::end(&raw mut (*(*this).this_).generator_names_),
            )
        {
            return false;
        }
        Generator::Applicable(g, (*this).gen_)
    }
}

// --- Expression mutator
// -------------------------------------------------------------

pub static kExpressionMaxAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kExpressionMaxAttempts() {
    Tunable::ctor(
        kExpressionMaxAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Expression.max_attempts".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value expressions the Expression mutator tries before giving up".as_ptr(),
            __size_: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kExpressionComplexCandidateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kExpressionComplexCandidateChance() {
    Tunable::ctor(
        kExpressionComplexCandidateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Expression.complex_candidate_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a spread, template, function or class expression is kept as a candidate"
                .as_ptr(),
            __size_: 88,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kExpressionAccessorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kExpressionAccessorChance() {
    Tunable::ctor(
        kExpressionAccessorChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Expression.accessor_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.35,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that Expression converts a property or method into a getter or setter".as_ptr(),
            __size_: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kExpressionAccessorBothChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kExpressionAccessorBothChance() {
    Tunable::ctor(
        kExpressionAccessorBothChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Expression.accessor_both_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an Object.defineProperty accessor defines both get and set".as_ptr(),
            __size_: 75,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kExpressionAccessorGetterChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kExpressionAccessorGetterChance() {
    Tunable::ctor(
        kExpressionAccessorGetterChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Expression.accessor_getter_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.75,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a single accessor is a getter rather than a setter".as_ptr(),
            __size_: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kExpressionAccessorMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kExpressionAccessorMaxStatements() {
    Tunable::ctor(
        kExpressionAccessorMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Expression.accessor_max_statements".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in an accessor body before returning".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn CanMoveIntoAccessor(expr: *mut Expression) -> bool {
    if expr.is_null() {
        return true;
    }
    rt::local!(req, Requirements);
    AnalyzeRequirements(req, expr as *mut Node);
    let _req = rt::guard(req);
    !(*req).needs_function
        && !(*req).needs_async
        && !(*req).needs_generator
        && !(*req).needs_break
        && !(*req).needs_continue
        && !(*req).needs_arguments
        && !(*req).needs_super
        && !(*req).needs_new_target
        && !(*req).has_external_label
}

pub unsafe fn MethodCanBecomeReturnedFunction(fn_: *mut FunctionExpression) -> bool {
    if fn_.is_null() || (*fn_).base_FunctionData.body.is_null() {
        return false;
    }
    if {
        rt::temp!(t_1, Requirements);
        AnalyzeRequirements(t_1.p(), &raw mut (*(*fn_).base_FunctionData.body).base.base);
        (*t_1.live()).needs_super
    } {
        return false;
    }
    for param in rt::values(
        __Cr_vector_Expression_ptr_1a37f::begin(&raw mut (*fn_).base_FunctionData.params).__i_,
        __Cr_vector_Expression_ptr_1a37f::end(&raw mut (*fn_).base_FunctionData.params).__i_,
    ) {
        if {
            rt::temp!(t_2, Requirements);
            !param.is_null()
                && (*{
                    AnalyzeRequirements(t_2.p(), param as *mut Node);
                    t_2.live()
                })
                .needs_super
        } {
            return false;
        }
    }
    true
}

pub unsafe fn IsForbiddenObjectAccessorKey(key: *mut Expression) -> bool {
    if key.is_null() || (*key).base.Is::<{ PrivateIdentifier::kKind }>() {
        return true;
    }
    let id = Node::As::<Identifier, { Identifier::kKind }>(key as *mut Node);
    if !id.is_null() {
        return op_eq_i8_char_traits_i8_1(
            (*id).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"__proto__".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        );
    }
    let s = Node::As::<StringLiteral, { StringLiteral::kKind }>(key as *mut Node);
    if !s.is_null() {
        return op_eq_i8_char_traits_i8_allocator_i8(&raw const (*s).value, c"__proto__".as_ptr());
    }
    false
}

pub unsafe fn IsForbiddenClassAccessorKey(key: *mut Expression) -> bool {
    if key.is_null() || (*key).base.Is::<{ PrivateIdentifier::kKind }>() {
        return true;
    }
    let id = Node::As::<Identifier, { Identifier::kKind }>(key as *mut Node);
    if !id.is_null() {
        return op_eq_i8_char_traits_i8_1(
            (*id).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"constructor".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ) || op_eq_i8_char_traits_i8_1(
            (*id).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prototype".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) || op_eq_i8_char_traits_i8_1(
            (*id).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"__proto__".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        );
    }
    let s = Node::As::<StringLiteral, { StringLiteral::kKind }>(key as *mut Node);
    if !s.is_null() {
        return op_eq_i8_char_traits_i8_allocator_i8(&raw const (*s).value, c"constructor".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(&raw const (*s).value, c"prototype".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(&raw const (*s).value, c"__proto__".as_ptr());
    }
    !(*key).base.Is::<{ NumericLiteral::kKind }>()
}

pub unsafe fn IsInPatternOrAssignmentTarget(b: *mut Builder, node: *mut Node) -> bool {
    let mut p = node;
    let mut up = Builder::ParentOf(b, p);
    while !up.is_null() {
        if (*up).Is::<{ AssignmentPattern::kKind }>() {
            if (*Node::Cast::<AssignmentPattern>(up)).right as *mut Node == p {
                break;
            }
            return true;
        }
        if Node::IsPattern(up) {
            return true;
        }
        if (*up).Is::<{ AssignmentExpression::kKind }>()
            && (*Node::Cast::<AssignmentExpression>(up)).left as *mut Node == p
        {
            return true;
        }
        if (*up).Is::<{ ForInStatement::kKind }>() && (*Node::Cast::<ForInStatement>(up)).left == p {
            return true;
        }
        if (*up).Is::<{ ForOfStatement::kKind }>() && (*Node::Cast::<ForOfStatement>(up)).left == p {
            return true;
        }
        p = up;
        up = Builder::ParentOf(b, p);
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionMutator {
    pub base: Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionMutator_vtable {
    pub destroy: unsafe fn(*mut ExpressionMutator),
    pub delete: unsafe fn(*mut ExpressionMutator),
    pub description: unsafe fn(*const ExpressionMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut ExpressionMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ExpressionMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut ExpressionMutator, i32, i32) -> bool,
}

pub static ExpressionMutator_VTABLE: rt::Const<(rt::VTable<ExpressionMutator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExpressionMutator_vtable {
            destroy: ExpressionMutator::dtor,
            delete: |p0| unsafe {
                ExpressionMutator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
            Mutate: ExpressionMutator::Mutate,
            runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
            SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
        },
    },));

impl ExpressionMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    /// Closest Fuzzilli counterpart: PropertyAccessorMutator (weight 1, shared
    /// with Call), up to 3 simultaneous.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Expression".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::ctor(
                this as *mut Mutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"replaces or wraps an expression in value position".as_ptr(),
                    __size_: 49,
                    _of: std::marker::PhantomData,
                },
                0.5,
                false,
                3,
            );
        }
        (*this).base.base.vptr = &raw const ExpressionMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        if Random::Chance(r, Tunable::call(kExpressionAccessorChance.p())) && Self::MutateAccessor(this, b, ctx) {
            return true;
        }
        rt::local!(candidates, __Cr_vector_Expression_ptr_1a37f);
        Builder::ValueExpressions(candidates, b);
        let _candidates = rt::guard(candidates);
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kExpressionMaxAttempts.p())
            && !__Cr_vector_Expression_ptr_1a37f::empty(candidates)
        {
            'next: {
                let e = *__Cr_vector_Expression_ptr_1a37f::op_index(
                    candidates,
                    Random::Index(r, __Cr_vector_Expression_ptr_1a37f::size(candidates)),
                );
                if ((*e).base.Is::<{ SpreadElement::kKind }>()
                    || (*e).base.Is::<{ TemplateLiteral::kKind }>()
                    || (*e).base.Is::<{ FunctionExpression::kKind }>()
                    || (*e).base.Is::<{ ClassExpression::kKind }>()
                    || (*e).base.Is::<{ ArrowFunctionExpression::kKind }>())
                    && !Random::Chance(r, Tunable::call(kExpressionComplexCandidateChance.p()))
                {
                    break 'next;
                }
                let parent = Builder::ParentOf(b, e as *mut Node);
                if parent.is_null() {
                    break 'next;
                }
                if (*parent).Is::<{ ExpressionStatement::kKind }>()
                    && (*Node::Cast::<ExpressionStatement>(parent)).is_directive
                {
                    break 'next;
                }
                if (*parent).Is::<{ SpreadElement::kKind }>() && !Random::Coin(r) {
                    break 'next;
                }
                let under_delete = (*parent).Is::<{ UnaryExpression::kKind }>()
                    && (*Node::Cast::<UnaryExpression>(parent)).op == unary_op::kDelete;
                let exp_left = (*parent).Is::<{ BinaryExpression::kKind }>()
                    && (*Node::Cast::<BinaryExpression>(parent)).op == binary_op::kExp
                    && (*Node::Cast::<BinaryExpression>(parent)).left == e;
                rt::local!(gen_, GenContext);
                ContextForNode(gen_, b, e as *mut Node, ctx);
                let _gen = rt::guard(gen_);
                let mut cg = CodeGen::new(gen_);
                let type_ = Builder::GuessType_Expression_ptr(e);
                rt::local!(how, basic_string<i8>);
                <basic_string<i8>>::ctor(how);
                let _how = rt::guard(how);
                let replacement: *mut Expression;
                match Random::Index(r, 10) {
                    0 | 1 | 2 => {
                        let v = CodeGen::Variable(&raw mut cg, type_);
                        if v.is_null() || under_delete {
                            break 'next;
                        }
                        replacement = v as *mut Expression;
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"variable".as_ptr());
                    }
                    3 | 4 => {
                        replacement = CodeGen::Literal(&raw mut cg, type_);
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"literal".as_ptr());
                    }
                    5 | 6 => {
                        replacement = CodeGen::Expression(&raw mut cg, 1);
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"expression".as_ptr());
                    }
                    _ => {
                        if (*e).base.Is::<{ SpreadElement::kKind }>() {
                            // `...x + 1` is not an expression
                            break 'next;
                        }
                        replacement = Self::Wrap(this, &raw mut cg, e, gen_, exp_left);
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"wrap".as_ptr());
                    }
                }
                if replacement.is_null() {
                    break 'next;
                }
                if under_delete && (*replacement).base.Is::<{ Identifier::kKind }>() {
                    break 'next;
                }
                rt::local!(old, basic_string<i8>);
                Describe(old, e as *mut Node);
                let _old = rt::guard(old);
                if ReplaceAnchored(b, e as *mut Node, replacement as *mut Node).is_null() {
                    break 'next;
                }
                <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"expression `".as_ptr());
                <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*ctx).detail, old);
                <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut (*ctx).detail, c"` -> ".as_ptr());
                <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*ctx).detail, how);
                return true;
            }
            attempt = attempt.wrapping_add(1);
        }
        false
    }

    /// Wraps `e` in a new expression that uses it. `e` is detached from its
    /// parent by the caller's Replace; it may be reused inside the wrapper.
    #[inline]
    pub unsafe fn Wrap(
        this: *mut Self,
        cg: *mut CodeGen,
        e: *mut Expression,
        gen_: *mut GenContext,
        exp_left: bool,
    ) -> *mut Expression {
        let r = CodeGen::rng(cg);
        let t = CodeGen::tree(cg);
        match Random::Index(r, 14) {
            0 => {
                Binary(t, CodeGen::RandomArithmeticOp(r), e, CodeGen::Value(cg, js_type::kNumber, 1)) as *mut Expression
            }
            1 => Binary(t, CodeGen::RandomArithmeticOp(r), CodeGen::Value(cg, js_type::kUnknown, 1), e)
                as *mut Expression,
            2 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                Call(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin_: &[
                                    c"String".as_ptr(),
                                    c"Number".as_ptr(),
                                    c"Boolean".as_ptr(),
                                    c"Object".as_ptr(),
                                    c"BigInt".as_ptr(),
                                    c"Symbol".as_ptr(),
                                ] as *const [*const i8; 6]
                                    as *const *const i8,
                                __size_: 6,
                            },
                        )),
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [e];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression
            }
            3 => {
                let mut t_4 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                CallMethod(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Math".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin_: &[
                                c"abs".as_ptr(),
                                c"floor".as_ptr(),
                                c"round".as_ptr(),
                                c"sqrt".as_ptr(),
                                c"trunc".as_ptr(),
                                c"fround".as_ptr(),
                                c"sign".as_ptr(),
                            ] as *const [*const i8; 7] as *const *const i8,
                            __size_: 7,
                        },
                    )),
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_4 = [e];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            }
            4 => {
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_5.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_6 = [e];
                            &raw const t_6
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                Array(t, t_5.live()) as *mut Expression
            }
            5 => {
                let mut t_8 = rt::room!([*mut Node; 1]);
                rt::temp!(t_7, __Cr_vector_Node_ptr_bfb49);
                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                    t_7.p(),
                    initializer_list::<*mut Node> {
                        __begin_: {
                            t_8 = [Prop(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"x".as_ptr(),
                                    __size_: 1,
                                    _of: std::marker::PhantomData,
                                },
                                e,
                            ) as *mut Node];
                            &raw const t_8
                        } as *const *mut Node,
                        __size_: 1,
                    },
                );
                Object(t, t_7.live()) as *mut Expression
            }
            6 => {
                if exp_left {
                    return std::ptr::null_mut::<Expression>();
                }
                Unary(t, CodeGen::RandomUnaryOp(r), e) as *mut Expression
            }
            7 => Cond(t, CodeGen::Condition(cg, 1), e, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Expression,
            8 => Cond(t, CodeGen::Condition(cg, 1), CodeGen::Value(cg, js_type::kUnknown, 1), e) as *mut Expression,
            9 => {
                let mut t_10 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_9.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_10 = [CodeGen::Value(cg, js_type::kUnknown, 1), e];
                            &raw const t_10
                        } as *const *mut Expression,
                        __size_: 2,
                    },
                );
                Seq(t, t_9.live()) as *mut Expression
            }
            10 => {
                if (*gen_).syntax.in_async && !(*gen_).syntax.in_static_block && !exp_left {
                    return Await(t, e) as *mut Expression;
                }
                if !CanMoveIntoAccessor(e) {
                    return std::ptr::null_mut::<Expression>();
                }
                Call(
                    t,
                    ArrowExpr(t, &mut rt::scoped(vector_string_view::new()).0, e, false) as *mut Expression,
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                ) as *mut Expression
            }
            11 => {
                Logical(t, CodeGen::RandomLogicalOp(r), e, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Expression
            }
            12 => {
                let mut t_13 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_12, __Cr_vector_Expression_ptr_1a37f);
                let mut t_14 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_11, __Cr_vector_Expression_ptr_1a37f);
                CallMethod(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"JSON".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"parse".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_11.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_14 = [CallMethod(
                                        t,
                                        Id(
                                            t,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"JSON".as_ptr(),
                                                __size_: 4,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"stringify".as_ptr(),
                                            __size_: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        {
                                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                t_12.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin_: {
                                                        t_13 = [e];
                                                        &raw const t_13
                                                    }
                                                        as *const *mut Expression,
                                                    __size_: 1,
                                                },
                                            );
                                            t_12.live()
                                        },
                                    ) as *mut Expression];
                                    &raw const t_14
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_11.live()
                    },
                ) as *mut Expression
            }
            _ => {
                let p = Builder::FreshName(
                    (*gen_).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"x".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                {
                    let mut t_17 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
                    rt::temp!(t_15, vector_string_view);
                    let mut t_18 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_16, __Cr_vector_Expression_ptr_1a37f);
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_15.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_17 = [p];
                                &raw const t_17
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 1,
                        },
                    );
                    Call(t, ArrowExpr(t, t_15.live(), Id(t, p) as *mut Expression, false) as *mut Expression, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_16.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_18 = [e];
                                    &raw const t_18
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_16.live()
                    }) as *mut Expression
                }
            }
        }
    }

    #[inline]
    pub unsafe fn IsAccessorCandidate(b: *mut Builder, n: *mut Node) -> bool {
        if IsInPatternOrAssignmentTarget(b, n) {
            return false;
        }
        match (*n).kind {
            node_kind::kAssignmentExpression => {
                let e = Node::Cast::<AssignmentExpression>(n);
                if (*e).op != assign_op::kAssign
                    || Builder::RoleOf(b, &raw mut (*e).base.base) != expression_role::kValue
                    || !(*(*e).left).base.Is::<{ MemberExpression::kKind }>()
                {
                    return false;
                }
                let m = Node::Cast::<MemberExpression>((*e).left as *mut Node);
                if (*m).optional
                    || (*(*m).object).base.Is::<{ Super::kKind }>()
                    || (*(*m).property).base.Is::<{ PrivateIdentifier::kKind }>()
                    || (!(*m).computed && !(*(*m).property).base.Is::<{ Identifier::kKind }>())
                {
                    return false;
                }
                CanMoveIntoAccessor((*e).right)
            }
            node_kind::kProperty => {
                let prop = Node::Cast::<Property>(n);
                let parent = Builder::ParentOf(b, prop as *mut Node);
                if parent.is_null()
                    || !(*parent).Is::<{ ObjectExpression::kKind }>()
                    || Builder::RoleOf(b, parent) != expression_role::kValue
                    || (*prop).property_kind != property_kind::kInit
                    || IsForbiddenObjectAccessorKey((*prop).key)
                {
                    return false;
                }
                if (*prop).method {
                    return (*(*prop).value).base.Is::<{ FunctionExpression::kKind }>()
                        && MethodCanBecomeReturnedFunction(Node::Cast::<FunctionExpression>(
                            (*prop).value as *mut Node,
                        ));
                }
                CanMoveIntoAccessor((*prop).value)
            }
            node_kind::kMethodDefinition => {
                let m = Node::Cast::<MethodDefinition>(n);
                let parent = Builder::ParentOf(b, m as *mut Node);
                if parent.is_null()
                    || !(*parent).Is::<{ ClassBody::kKind }>()
                    || (*m).method_kind != method_kind::kMethod
                    || (*m).computed
                    || IsForbiddenClassAccessorKey((*m).key)
                {
                    return false;
                }
                MethodCanBecomeReturnedFunction((*m).value)
            }
            node_kind::kPropertyDefinition => {
                let f = Node::Cast::<PropertyDefinition>(n);
                let parent = Builder::ParentOf(b, f as *mut Node);
                if parent.is_null()
                    || !(*parent).Is::<{ ClassBody::kKind }>()
                    || (*f).is_auto_accessor
                    || (*f).computed
                    || IsForbiddenClassAccessorKey((*f).key)
                {
                    return false;
                }
                CanMoveIntoAccessor((*f).value)
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn MutateAccessor(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(candidates, __Cr_vector_Node_ptr_bfb49);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*mut Node>);
            <__Cr_function_8eaa9<*mut Node>>::__Cr_ctor_Lambda_void_Lambda_647_0882e(
                t_1.p(),
                ExpressionMutator_MutateAccessor_Lambda { b },
            );
            Builder::Collect(candidates, b, t_1.live());
        }
        let _candidates = rt::guard(candidates);
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kExpressionMaxAttempts.p()) && !__Cr_vector_Node_ptr_bfb49::empty(candidates) {
            let node = *__Cr_vector_Node_ptr_bfb49::op_index(
                candidates,
                Random::Index(r, __Cr_vector_Node_ptr_bfb49::size(candidates)),
            );
            if Self::ConvertToAccessor(this, b, node, ctx) {
                return true;
            }
            attempt = attempt.wrapping_add(1);
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionMutator_MutateAccessor_Lambda {
    pub b: *mut Builder,
}

impl ExpressionMutator_MutateAccessor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool { ExpressionMutator::IsAccessorCandidate((*this).b, n) }
}

impl ExpressionMutator {
    #[inline]
    pub unsafe fn ConvertToAccessor(
        this: *mut Self,
        b: *mut Builder,
        node: *mut Node,
        ctx: *mut MutationContext,
    ) -> bool {
        let r = Builder::rng(b);
        let t = Builder::tree(b);
        rt::local!(gen_, GenContext);
        ContextForNode(gen_, b, node, ctx);
        let _gen = rt::guard(gen_);
        let max_stmts = Tunable::AsInt(kExpressionAccessorMaxStatements.p());
        match (*node).kind {
            node_kind::kAssignmentExpression => {
                let e = Node::Cast::<AssignmentExpression>(node);
                let m = Node::Cast::<MemberExpression>((*e).left as *mut Node);
                let key_expr: *mut Expression = if (*m).computed {
                    (*m).property
                } else {
                    Str(t, (*Node::Cast::<Identifier>((*m).property as *mut Node)).name) as *mut Expression
                };
                let both = Random::Chance(r, Tunable::call(kExpressionAccessorBothChance.p()));
                let has_get = both || Random::Chance(r, Tunable::call(kExpressionAccessorGetterChance.p()));
                let has_set = both || !has_get;
                let mut desc_props = __Cr_vector_Node_ptr_bfb49::new();
                let _desc_props = rt::guard(&raw mut desc_props);
                if has_get {
                    rt::local!(g_ctx, GenContext);
                    GenContext::Nested(g_ctx, gen_, true, false, false, false);
                    let _g_ctx = rt::guard(g_ctx);
                    let n_stmts = Random::Range(r, 0, max_stmts as isize) as i32;
                    rt::local!(g_body, __Cr_vector_Statement_ptr_35b77);
                    CodeGen::Body(g_body, &mut CodeGen::new(g_ctx), g_ctx, n_stmts);
                    let _g_body = rt::guard(g_body);
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        g_body,
                        Return(t, (*e).right) as *mut Statement,
                    );
                    __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                        &raw mut desc_props,
                        Method(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"get".as_ptr(),
                                __size_: 3,
                                _of: std::marker::PhantomData,
                            },
                            Function(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: rt::EMPTY.as_ptr(),
                                    __size_: 0,
                                    _of: std::marker::PhantomData,
                                },
                                &mut rt::scoped(vector_string_view::new()).0,
                                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(g_body)).0,
                                false,
                                false,
                            ),
                        ) as *mut Node,
                    );
                }
                if has_set {
                    let param = Builder::FreshName(
                        b,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"v".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                    );
                    rt::local!(s_ctx, GenContext);
                    GenContext::Nested(s_ctx, gen_, true, false, false, false);
                    let _s_ctx = rt::guard(s_ctx);
                    GenContext::Declare(s_ctx, param, js_type::kUnknown, false);
                    let n_stmts = Random::Range(r, 0, max_stmts as isize) as i32;
                    rt::local!(s_body, __Cr_vector_Statement_ptr_35b77);
                    CodeGen::Body(s_body, &mut CodeGen::new(s_ctx), s_ctx, n_stmts);
                    let _s_body = rt::guard(s_body);
                    if !has_get {
                        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                            s_body,
                            ExprStmt(t, (*e).right) as *mut Statement,
                        );
                    }
                    {
                        let mut t_2 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
                        rt::temp!(t_1, vector_string_view);
                        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
                        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                            &raw mut desc_props,
                            Method(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"set".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                Function(
                                    t,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: rt::EMPTY.as_ptr(),
                                        __size_: 0,
                                        _of: std::marker::PhantomData,
                                    },
                                    {
                                        vector_string_view::__Cr_ctor_T_494ed(
                                            t_1.p(),
                                            initializer_list_string_view {
                                                __begin_: {
                                                    t_2 = [param];
                                                    &raw const t_2
                                                }
                                                    as *const basic_string_view<i8, char_traits_i8>,
                                                __size_: 1,
                                            },
                                        );
                                        t_1.live()
                                    },
                                    {
                                        *t_3.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(s_body);
                                        t_3.live()
                                    },
                                    false,
                                    false,
                                ),
                            ) as *mut Node,
                        );
                    }
                }
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut desc_props,
                    Prop(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"configurable".as_ptr(),
                            __size_: 12,
                            _of: std::marker::PhantomData,
                        },
                        Bool(t, true) as *mut Expression,
                    ) as *mut Node,
                );
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut desc_props,
                    Prop(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"enumerable".as_ptr(),
                            __size_: 10,
                            _of: std::marker::PhantomData,
                        },
                        Bool(t, Random::Coin(r)) as *mut Expression,
                    ) as *mut Node,
                );
                let replacement: *mut Expression = {
                    rt::temp!(t_5, __Cr_vector_Node_ptr_bfb49);
                    let mut t_6 = rt::room!([*mut Expression; 3]);
                    rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
                    CallMethod(
                        t,
                        Id(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"Object".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"defineProperty".as_ptr(),
                            __size_: 14,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_4.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_6 = [
                                            (*m).object,
                                            key_expr,
                                            Object(t, {
                                                *t_5.p() =
                                                    __Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut desc_props);
                                                t_5.live()
                                            }) as *mut Expression,
                                        ];
                                        &raw const t_6
                                    } as *const *mut Expression,
                                    __size_: 3,
                                },
                            );
                            t_4.live()
                        },
                    ) as *mut Expression
                };
                rt::local!(old, basic_string<i8>);
                Describe(old, &raw mut (*e).base.base);
                let _old = rt::guard(old);
                if ReplaceAnchored(b, &raw mut (*e).base.base, replacement as *mut Node).is_null() {
                    return false;
                }
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_7.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_8.p(), c"expression `".as_ptr(), old);
                            t_8.live()
                        },
                        c"` -> accessor defineProperty".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_7.live());
                }
                true
            }
            node_kind::kProperty => {
                let prop = Node::Cast::<Property>(node);
                rt::local!(old, basic_string<i8>);
                Describe(old, prop as *mut Node);
                let _old_2 = rt::guard(old);
                if (*prop).method {
                    let fn_ = Node::Cast::<FunctionExpression>((*prop).value as *mut Node);
                    (*fn_).base_FunctionData.name = std::ptr::null_mut::<Identifier>();
                    rt::local!(g_ctx, GenContext);
                    GenContext::Nested(g_ctx, gen_, true, false, false, false);
                    let _g_ctx_2 = rt::guard(g_ctx);
                    let n_stmts = Random::Range(r, 0, max_stmts as isize) as i32;
                    rt::local!(g_body, __Cr_vector_Statement_ptr_35b77);
                    CodeGen::Body(g_body, &mut CodeGen::new(g_ctx), g_ctx, n_stmts);
                    let _g_body_2 = rt::guard(g_body);
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        g_body,
                        Return(t, fn_ as *mut Expression) as *mut Statement,
                    );
                    let getter = Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(vector_string_view::new()).0,
                        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(g_body)).0,
                        false,
                        false,
                    );
                    if (*prop).base.start >= 0 {
                        Anchor(getter as *mut Node, (*prop).base.start);
                    }
                    (*prop).property_kind = property_kind::kGet;
                    (*prop).method = false;
                    (*prop).shorthand = false;
                    (*prop).value = getter as *mut Expression;
                    Builder::Invalidate(b);
                    {
                        rt::temp!(t_10, basic_string<i8>);
                        rt::temp!(t_9, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_9.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(t_10.p(), c"property `".as_ptr(), old);
                                t_10.live()
                            },
                            c"` -> getter".as_ptr(),
                        );
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_9.live());
                    }
                    return true;
                }
                if (*prop).key == (*prop).value && (*(*prop).key).base.Is::<{ Identifier::kKind }>() {
                    (*prop).key = Id(t, (*Node::Cast::<Identifier>((*prop).key as *mut Node)).name) as *mut Expression;
                }
                let old_val = (*prop).value;
                let is_get = Random::Chance(r, Tunable::call(kExpressionAccessorGetterChance.p()));
                let acc_fn: *mut FunctionExpression;
                if is_get {
                    rt::local!(g_ctx, GenContext);
                    GenContext::Nested(g_ctx, gen_, true, false, false, false);
                    let _g_ctx_3 = rt::guard(g_ctx);
                    let n_stmts = Random::Range(r, 0, max_stmts as isize) as i32;
                    rt::local!(g_body, __Cr_vector_Statement_ptr_35b77);
                    CodeGen::Body(g_body, &mut CodeGen::new(g_ctx), g_ctx, n_stmts);
                    let _g_body_3 = rt::guard(g_body);
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        g_body,
                        Return(t, old_val) as *mut Statement,
                    );
                    acc_fn = Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(vector_string_view::new()).0,
                        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(g_body)).0,
                        false,
                        false,
                    );
                    (*prop).property_kind = property_kind::kGet;
                } else {
                    let param = Builder::FreshName(
                        b,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"v".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                    );
                    rt::local!(s_ctx, GenContext);
                    GenContext::Nested(s_ctx, gen_, true, false, false, false);
                    let _s_ctx_2 = rt::guard(s_ctx);
                    GenContext::Declare(s_ctx, param, js_type::kUnknown, false);
                    let n_stmts = Random::Range(r, 0, max_stmts as isize) as i32;
                    rt::local!(s_body, __Cr_vector_Statement_ptr_35b77);
                    CodeGen::Body(s_body, &mut CodeGen::new(s_ctx), s_ctx, n_stmts);
                    let _s_body_2 = rt::guard(s_body);
                    if !old_val.is_null() {
                        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                            s_body,
                            ExprStmt(t, old_val) as *mut Statement,
                        );
                    }
                    {
                        let mut t_12 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
                        rt::temp!(t_11, vector_string_view);
                        rt::temp!(t_13, __Cr_vector_Statement_ptr_35b77);
                        acc_fn = Function(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: rt::EMPTY.as_ptr(),
                                __size_: 0,
                                _of: std::marker::PhantomData,
                            },
                            {
                                vector_string_view::__Cr_ctor_T_494ed(
                                    t_11.p(),
                                    initializer_list_string_view {
                                        __begin_: {
                                            t_12 = [param];
                                            &raw const t_12
                                        }
                                            as *const basic_string_view<i8, char_traits_i8>,
                                        __size_: 1,
                                    },
                                );
                                t_11.live()
                            },
                            {
                                *t_13.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(s_body);
                                t_13.live()
                            },
                            false,
                            false,
                        );
                    }
                    (*prop).property_kind = property_kind::kSet;
                }
                if (*prop).base.start >= 0 {
                    Anchor(acc_fn as *mut Node, (*prop).base.start);
                }
                (*prop).shorthand = false;
                (*prop).method = false;
                (*prop).value = acc_fn as *mut Expression;
                Builder::Invalidate(b);
                {
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_14.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_15.p(), c"property `".as_ptr(), old);
                            t_15.live()
                        },
                        if is_get {
                            c"` -> getter".as_ptr() as *const [i8; 12]
                        } else {
                            c"` -> setter".as_ptr() as *const [i8; 12]
                        } as *const i8,
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_14.live());
                }
                true
            }
            node_kind::kMethodDefinition => {
                let m = Node::Cast::<MethodDefinition>(node);
                rt::local!(old, basic_string<i8>);
                Describe(old, m as *mut Node);
                let _old_3 = rt::guard(old);
                let fn_ = (*m).value;
                (*fn_).base_FunctionData.name = std::ptr::null_mut::<Identifier>();
                rt::local!(g_ctx, GenContext);
                GenContext::Nested(g_ctx, gen_, true, false, false, false);
                let _g_ctx_4 = rt::guard(g_ctx);
                let n_stmts = Random::Range(r, 0, max_stmts as isize) as i32;
                rt::local!(g_body, __Cr_vector_Statement_ptr_35b77);
                CodeGen::Body(g_body, &mut CodeGen::new(g_ctx), g_ctx, n_stmts);
                let _g_body_4 = rt::guard(g_body);
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    g_body,
                    Return(t, fn_ as *mut Expression) as *mut Statement,
                );
                let getter = Function(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(vector_string_view::new()).0,
                    &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(g_body)).0,
                    false,
                    false,
                );
                if (*m).base.start >= 0 {
                    Anchor(getter as *mut Node, (*m).base.start);
                }
                (*m).method_kind = method_kind::kGet;
                (*m).value = getter;
                Builder::Invalidate(b);
                {
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_16.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_17.p(), c"class method `".as_ptr(), old);
                            t_17.live()
                        },
                        c"` -> getter".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_16.live());
                }
                true
            }
            node_kind::kPropertyDefinition => {
                let f = Node::Cast::<PropertyDefinition>(node);
                rt::local!(old, basic_string<i8>);
                Describe(old, f as *mut Node);
                let _old_4 = rt::guard(old);
                let is_get = Random::Chance(r, Tunable::call(kExpressionAccessorGetterChance.p()));
                let mut acc_fn: *mut FunctionExpression = if is_get {
                    rt::local!(g_ctx, GenContext);
                    GenContext::Nested(g_ctx, gen_, true, false, false, false);
                    let _g_ctx_5 = rt::guard(g_ctx);
                    let n_stmts = Random::Range(r, 0, max_stmts as isize) as i32;
                    let mut cg = CodeGen::new(g_ctx);
                    rt::local!(g_body, __Cr_vector_Statement_ptr_35b77);
                    CodeGen::Body(g_body, &raw mut cg, g_ctx, n_stmts);
                    let _g_body_5 = rt::guard(g_body);
                    let ret_val: *mut Expression = if !(*f).value.is_null() {
                        (*f).value
                    } else {
                        CodeGen::Value(&raw mut cg, js_type::kUnknown, 1)
                    };
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        g_body,
                        Return(t, ret_val) as *mut Statement,
                    );
                    Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(vector_string_view::new()).0,
                        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(g_body)).0,
                        false,
                        false,
                    )
                } else {
                    let param = Builder::FreshName(
                        b,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"v".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                    );
                    rt::local!(s_ctx, GenContext);
                    GenContext::Nested(s_ctx, gen_, true, false, false, false);
                    let _s_ctx_3 = rt::guard(s_ctx);
                    GenContext::Declare(s_ctx, param, js_type::kUnknown, false);
                    let n_stmts = Random::Range(r, 0, max_stmts as isize) as i32;
                    rt::local!(s_body, __Cr_vector_Statement_ptr_35b77);
                    CodeGen::Body(s_body, &mut CodeGen::new(s_ctx), s_ctx, n_stmts);
                    let _s_body_3 = rt::guard(s_body);
                    if !(*f).value.is_null() {
                        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                            s_body,
                            ExprStmt(t, (*f).value) as *mut Statement,
                        );
                    }
                    {
                        let mut t_19 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
                        rt::temp!(t_18, vector_string_view);
                        rt::temp!(t_20, __Cr_vector_Statement_ptr_35b77);
                        Function(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: rt::EMPTY.as_ptr(),
                                __size_: 0,
                                _of: std::marker::PhantomData,
                            },
                            {
                                vector_string_view::__Cr_ctor_T_494ed(
                                    t_18.p(),
                                    initializer_list_string_view {
                                        __begin_: {
                                            t_19 = [param];
                                            &raw const t_19
                                        }
                                            as *const basic_string_view<i8, char_traits_i8>,
                                        __size_: 1,
                                    },
                                );
                                t_18.live()
                            },
                            {
                                *t_20.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(s_body);
                                t_20.live()
                            },
                            false,
                            false,
                        )
                    }
                };
                let m = ClassMethod_Expression_ptr(
                    t,
                    (*f).key,
                    acc_fn,
                    if is_get { method_kind::kGet } else { method_kind::kSet },
                    (*f).is_static,
                );
                (*m).computed = (*f).computed;
                if ReplaceAnchored(b, f as *mut Node, m as *mut Node).is_null() {
                    return false;
                }
                {
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_21, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_21.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_22.p(), c"class field `".as_ptr(), old);
                            t_22.live()
                        },
                        if is_get {
                            c"` -> getter".as_ptr() as *const [i8; 12]
                        } else {
                            c"` -> setter".as_ptr() as *const [i8; 12]
                        } as *const i8,
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_21.live());
                }
                true
            }
            _ => false,
        }
    }
}

// --- Wrap mutator
// ---------------------------------------------------------------------

pub static kWrapMaxAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWrapMaxAttempts() {
    Tunable::ctor(
        kWrapMaxAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Wrap.max_attempts".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"statement slots the Wrap mutator tries before giving up".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWrapMaxExtraStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWrapMaxExtraStatements() {
    Tunable::ctor(
        kWrapMaxExtraStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Wrap.max_extra_statements".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements after the first that one wrapper encloses".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWrapExtraStatementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWrapExtraStatementChance() {
    Tunable::ctor(
        kWrapExtraStatementChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Wrap.extra_statement_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of extending the wrapped run by one more statement".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapMutator {
    pub base: Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapMutator_vtable {
    pub destroy: unsafe fn(*mut WrapMutator),
    pub delete: unsafe fn(*mut WrapMutator),
    pub description: unsafe fn(*const WrapMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut WrapMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const WrapMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut WrapMutator, i32, i32) -> bool,
}

pub static WrapMutator_VTABLE: rt::Const<(rt::VTable<WrapMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WrapMutator_vtable {
        destroy: WrapMutator::dtor,
        delete: |p0| unsafe {
            WrapMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: WrapMutator::Mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl WrapMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Wrap".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::ctor(
                this as *mut Mutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"wraps statements in a loop, if, try, label or IIFE".as_ptr(),
                    __size_: 50,
                    _of: std::marker::PhantomData,
                },
                0.0,
                false,
                1,
            );
        }
        (*this).base.base.vptr = &raw const WrapMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(slots, __Cr_vector_Slot_60d2d);
        Builder::StatementSlots(slots, b);
        let _slots = rt::guard(slots);
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kWrapMaxAttempts.p()) && !__Cr_vector_Slot_60d2d::empty(slots) {
            'next: {
                let slot =
                    *__Cr_vector_Slot_60d2d::op_index(slots, Random::Index(r, __Cr_vector_Slot_60d2d::size(slots)));
                let first = Builder_Slot::statement(&raw const slot);
                if first.is_null() || IsDirective(first) {
                    break 'next;
                }
                // A run of 1..4 statements.
                let mut count: usize = 1usize.wrapping_add(Random::SmallCount(
                    r,
                    Tunable::AsInt(kWrapMaxExtraStatements.p()),
                    Tunable::call(kWrapExtraStatementChance.p()),
                ) as usize);
                count = count.min(__Cr_vector_Statement_ptr_35b77::size(slot.list).wrapping_sub(slot.index));
                let mut run = __Cr_vector_Statement_ptr_35b77::new();
                let _run = rt::guard(&raw mut run);
                let mut req = Requirements::new();
                let _req = rt::guard(&raw mut req);
                for i in 0..count {
                    let s = *__Cr_vector_Statement_ptr_35b77::op_index(slot.list, slot.index.wrapping_add(i));
                    if IsDirective(s) {
                        break;
                    }
                    rt::local!(sr, Requirements);
                    AnalyzeRequirements(sr, s as *mut Node);
                    let _sr = rt::guard(sr);
                    req.needs_function |= (*sr).needs_function;
                    req.needs_async |= (*sr).needs_async;
                    req.needs_generator |= (*sr).needs_generator;
                    req.needs_break |= (*sr).needs_break;
                    req.needs_continue |= (*sr).needs_continue;
                    req.needs_sloppy |= (*sr).needs_sloppy;
                    req.needs_arguments |= (*sr).needs_arguments;
                    req.needs_super |= (*sr).needs_super;
                    req.needs_new_target |= (*sr).needs_new_target;
                    req.has_external_label |= (*sr).has_external_label;
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut run, s);
                }
                if __Cr_vector_Statement_ptr_35b77::empty(&raw const run) {
                    break 'next;
                }
                // Moving block-scoped declarations into a block hides them from the
                // code that uses them; `var`s survive every wrapper except the IIFE.
                rt::local!(run_nodes, __Cr_vector_Node_ptr_bfb49);
                __Cr_vector_Node_ptr_bfb49::ctor___wrap_iter_Statement_ptr_ptr_0(
                    run_nodes,
                    __Cr_vector_Statement_ptr_35b77::begin(&raw mut run),
                    __Cr_vector_Statement_ptr_35b77::end(&raw mut run),
                );
                let _run_nodes = rt::guard(run_nodes);
                if {
                    rt::temp!(t_1, vector_Binding_ptr);
                    Builder::EscapingBindings(t_1.p(), b, run_nodes, /* block_scoped_only= */ true);
                    !vector_Binding_ptr::empty(t_1.live())
                } {
                    break 'next;
                }
                let vars_escape: bool = {
                    rt::temp!(t_2, vector_Binding_ptr);
                    Builder::EscapingBindings(t_2.p(), b, run_nodes, /* block_scoped_only= */ false);
                    !vector_Binding_ptr::empty(t_2.live())
                };
                let t = Builder::tree(b);
                rt::local!(gen_, GenContext);
                ContextForSlot(gen_, b, &raw const slot, ctx);
                let _gen = rt::guard(gen_);
                let mut cg = CodeGen::new(gen_);
                rt::local!(how, basic_string<i8>);
                <basic_string<i8>>::ctor(how);
                let _how = rt::guard(how);
                let wrapper: *mut Statement;
                match Random::Index(r, 8) {
                    0 | 1 => {
                        let counter = Builder::FreshName(
                            b,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"i".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        {
                            rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
                            wrapper = CountedLoop(
                                t,
                                counter,
                                Num(t, *(WrapMutator_Mutate_kCounts.p() as *const f64).add(Random::Index(r, 7)))
                                    as *mut Expression,
                                Block(t, {
                                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(t_3.p(), &raw const run);
                                    t_3.live()
                                }) as *mut Statement,
                            ) as *mut Statement;
                        }
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"loop".as_ptr());
                    }
                    2 => {
                        {
                            rt::temp!(t_4, __Cr_vector_Statement_ptr_35b77);
                            wrapper = If(
                                t,
                                CodeGen::Condition(&raw mut cg, 1),
                                Block(t, {
                                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(t_4.p(), &raw const run);
                                    t_4.live()
                                }) as *mut Statement,
                                std::ptr::null_mut::<Statement>(),
                            ) as *mut Statement;
                        }
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"if".as_ptr());
                    }
                    3 => {
                        {
                            rt::temp!(t_5, __Cr_vector_Statement_ptr_35b77);
                            rt::temp!(t_6, __Cr_vector_Statement_ptr_35b77);
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(t_5.p(), &raw const run);
                            wrapper = Try(
                                t,
                                t_5.live(),
                                Builder::FreshName(
                                    b,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"e".as_ptr(),
                                        __size_: 1,
                                        _of: std::marker::PhantomData,
                                    },
                                ),
                                {
                                    *t_6.p() = __Cr_vector_Statement_ptr_35b77::new();
                                    t_6.live()
                                },
                                std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
                            ) as *mut Statement;
                        }
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"try".as_ptr());
                    }
                    4 => {
                        let mut finalizer = __Cr_vector_Statement_ptr_35b77::new();
                        let _finalizer = rt::guard(&raw mut finalizer);
                        {
                            rt::temp!(t_7, __Cr_vector_Statement_ptr_35b77);
                            rt::temp!(t_8, __Cr_vector_Statement_ptr_35b77);
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(t_7.p(), &raw const run);
                            wrapper = Try(
                                t,
                                t_7.live(),
                                basic_string_view::<i8, char_traits_i8>::new(),
                                {
                                    *t_8.p() = __Cr_vector_Statement_ptr_35b77::new();
                                    t_8.live()
                                },
                                &raw mut finalizer,
                            ) as *mut Statement;
                        }
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"try-finally".as_ptr());
                    }
                    5 => {
                        let label = Builder::FreshName(
                            b,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"L".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        {
                            rt::temp!(t_9, __Cr_vector_Statement_ptr_35b77);
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(t_9.p(), &raw const run);
                            wrapper = Labeled(t, label, Block(t, t_9.live()) as *mut Statement) as *mut Statement;
                        }
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"label".as_ptr());
                    }
                    6 => {
                        if req.needs_generator
                            || req.needs_break
                            || req.needs_continue
                            || req.has_external_label
                            || vars_escape
                        {
                            break 'next;
                        }
                        let fn_: *mut Expression = {
                            rt::temp!(t_11, vector_string_view);
                            rt::temp!(t_10, __Cr_vector_Statement_ptr_35b77);
                            *t_11.p() = vector_string_view::new();
                            Arrow(
                                t,
                                t_11.live(),
                                {
                                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(t_10.p(), &raw const run);
                                    t_10.live()
                                },
                                req.needs_async,
                            ) as *mut Expression
                        };
                        wrapper = ExprStmt(
                            t,
                            Call(t, fn_, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0) as *mut Expression,
                        ) as *mut Statement;
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"iife".as_ptr());
                    }
                    _ => {
                        let e = Builder::FreshName(
                            b,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"e".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        {
                            rt::temp!(t_12, __Cr_vector_Statement_ptr_35b77);
                            wrapper = ForOf(
                                t,
                                variable_kind::kConst,
                                e,
                                CodeGen::ArrayLiteral(&raw mut cg, 1),
                                Block(t, {
                                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(t_12.p(), &raw const run);
                                    t_12.live()
                                }) as *mut Statement,
                                false,
                            ) as *mut Statement;
                        }
                        <basic_string<i8>>::op_assign_i8_ptr(how, c"for-of".as_ptr());
                    }
                }
                // Replace the run by the wrapper.
                __Cr_vector_Statement_ptr_35b77::__Cr_erase_T_T_dadc1(
                    slot.list,
                    __wrap_iter::<*const *mut Statement>::new_T_56(
                        __Cr_vector_Statement_ptr_35b77::begin(slot.list)
                            .__Cr_op_add_isize_const_972f5(slot.index as isize),
                    ),
                    __wrap_iter::<*const *mut Statement>::new_T_56(
                        __Cr_vector_Statement_ptr_35b77::begin(slot.list).__Cr_op_add_isize_const_972f5(
                            slot.index.wrapping_add(__Cr_vector_Statement_ptr_35b77::size(&raw const run)) as isize,
                        ),
                    ),
                );
                Builder::Invalidate(b);
                Builder::Insert(b, &raw const slot, wrapper);
                {
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_13.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_14.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_15.p(), c"wrapped ".as_ptr(), {
                                        to_string_usize(
                                            t_16.p(),
                                            __Cr_vector_Statement_ptr_35b77::size(&raw const run),
                                        );
                                        t_16.live()
                                    });
                                    t_15.live()
                                },
                                c" statement(s) in ".as_ptr(),
                            );
                            t_14.live()
                        },
                        how,
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_13.live());
                }
                return true;
            }
            attempt = attempt.wrapping_add(1);
        }
        false
    }
}

pub static WrapMutator_Mutate_kCounts: rt::Const<[f64; 7]> = rt::Const::new([2.0, 3.0, 5.0, 1e01, 1e02, 1e03, 1e04]);

// --- Duplicate / Reorder
// ------------------------------------------------------------------

pub static kDuplicateMaxAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDuplicateMaxAttempts() {
    Tunable::ctor(
        kDuplicateMaxAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Duplicate.max_attempts".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"statement slots the Duplicate mutator tries before giving up".as_ptr(),
            __size_: 60,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicateMutator {
    pub base: Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicateMutator_vtable {
    pub destroy: unsafe fn(*mut DuplicateMutator),
    pub delete: unsafe fn(*mut DuplicateMutator),
    pub description: unsafe fn(*const DuplicateMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut DuplicateMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const DuplicateMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut DuplicateMutator, i32, i32) -> bool,
}

pub static DuplicateMutator_VTABLE: rt::Const<(rt::VTable<DuplicateMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicateMutator_vtable {
        destroy: DuplicateMutator::dtor,
        delete: |p0| unsafe {
            DuplicateMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: DuplicateMutator::Mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl DuplicateMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Duplicate".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::ctor(
                this as *mut Mutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"duplicates a statement".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                },
                0.0,
                false,
                1,
            );
        }
        (*this).base.base.vptr = &raw const DuplicateMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(slots, __Cr_vector_Slot_60d2d);
        Builder::StatementSlots(slots, b);
        let _slots = rt::guard(slots);
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kDuplicateMaxAttempts.p()) && !__Cr_vector_Slot_60d2d::empty(slots) {
            'next: {
                let slot =
                    *__Cr_vector_Slot_60d2d::op_index(slots, Random::Index(r, __Cr_vector_Slot_60d2d::size(slots)));
                let s = Builder_Slot::statement(&raw const slot);
                if s.is_null() || IsDirective(s) || IsLexicalDeclaration(s) {
                    break 'next;
                }
                if (*s).base.Is::<{ FunctionDeclaration::kKind }>() {
                    // Duplicate function declarations are only fine in sloppy
                    // function/script scope.
                    rt::local!(c, Builder_Context);
                    Builder::ContextAtSlot(c, b, &raw const slot);
                    let _c = rt::guard(c);
                    let function_body = (*slot.owner).Is::<{ BlockStatement::kKind }>()
                        && !Builder::ParentOf(b, slot.owner).is_null()
                        && Node::IsFunction(Builder::ParentOf(b, slot.owner));
                    if (*c).strict || !((*slot.owner).Is::<{ Program::kKind }>() || function_body) {
                        break 'next;
                    }
                }
                let copy = Tree::Clone__T::<Statement>(Builder::tree(b), s);
                let mut where_ = slot;
                where_.index = if Random::Coin(r) {
                    slot.index.wrapping_add(1)
                } else {
                    Random::Range(
                        r,
                        (slot.index as isize).wrapping_add(1),
                        __Cr_vector_Statement_ptr_35b77::size(slot.list) as isize,
                    ) as usize
                };
                Builder::Insert(b, &raw const where_, copy);
                {
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_4.p(),
                                                {
                                                    <basic_string<i8>>::ctor_0(
                                                        t_5.p(),
                                                        c"duplicated ".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_5.live()
                                                },
                                                (*s).base.kind_name(),
                                            );
                                            t_4.live()
                                        },
                                        c" `".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    Describe(t_6.p(), s as *mut Node);
                                    t_6.live()
                                },
                            );
                            t_2.live()
                        },
                        c"`".as_ptr(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_1.live());
                }
                return true;
            }
            attempt = attempt.wrapping_add(1);
        }
        false
    }
}

pub static kReorderMaxAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kReorderMaxAttempts() {
    Tunable::ctor(
        kReorderMaxAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Reorder.max_attempts".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"statement slots the Reorder mutator tries before giving up".as_ptr(),
            __size_: 58,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReorderMutator {
    pub base: Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReorderMutator_vtable {
    pub destroy: unsafe fn(*mut ReorderMutator),
    pub delete: unsafe fn(*mut ReorderMutator),
    pub description: unsafe fn(*const ReorderMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut ReorderMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ReorderMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut ReorderMutator, i32, i32) -> bool,
}

pub static ReorderMutator_VTABLE: rt::Const<(rt::VTable<ReorderMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReorderMutator_vtable {
        destroy: ReorderMutator::dtor,
        delete: |p0| unsafe {
            ReorderMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: ReorderMutator::Mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl ReorderMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Reorder".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::ctor(
                this as *mut Mutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"swaps two adjacent statements".as_ptr(),
                    __size_: 29,
                    _of: std::marker::PhantomData,
                },
                0.0,
                false,
                1,
            );
        }
        (*this).base.base.vptr = &raw const ReorderMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(slots, __Cr_vector_Slot_60d2d);
        Builder::StatementSlots(slots, b);
        let _slots = rt::guard(slots);
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kReorderMaxAttempts.p()) && !__Cr_vector_Slot_60d2d::empty(slots) {
            'next: {
                let slot =
                    *__Cr_vector_Slot_60d2d::op_index(slots, Random::Index(r, __Cr_vector_Slot_60d2d::size(slots)));
                if slot.index.wrapping_add(1) >= __Cr_vector_Statement_ptr_35b77::size(slot.list) {
                    break 'next;
                }
                let a = *__Cr_vector_Statement_ptr_35b77::op_index(slot.list, slot.index);
                let c = *__Cr_vector_Statement_ptr_35b77::op_index(slot.list, slot.index.wrapping_add(1));
                if IsDirective(a) || IsDirective(c) {
                    break 'next;
                }
                // Do not move a declaration past a use of it (TDZ, undefined values).
                if {
                    let mut t_5 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_2, __Cr_vector_Node_ptr_bfb49);
                    rt::temp!(t_1, vector_Binding_ptr);
                    let mut t_6 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_4, __Cr_vector_Node_ptr_bfb49);
                    rt::temp!(t_3, vector_Binding_ptr);
                    Builder::EscapingBindings(
                        t_1.p(),
                        b,
                        {
                            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                t_2.p(),
                                initializer_list::<*mut Node> {
                                    __begin_: {
                                        t_5 = [a as *mut Node];
                                        &raw const t_5
                                    } as *const *mut Node,
                                    __size_: 1,
                                },
                            );
                            t_2.live()
                        },
                        false,
                    );
                    Uses(b, c as *mut Node, t_1.live())
                        || Uses(b, a as *mut Node, {
                            Builder::EscapingBindings(
                                t_3.p(),
                                b,
                                {
                                    __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                        t_4.p(),
                                        initializer_list::<*mut Node> {
                                            __begin_: {
                                                t_6 = [c as *mut Node];
                                                &raw const t_6
                                            } as *const *mut Node,
                                            __size_: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                false,
                            );
                            t_3.live()
                        })
                } {
                    break 'next;
                }
                __Cr_swap_T_T_41_4e003::<*mut Statement>(
                    __Cr_vector_Statement_ptr_35b77::op_index(slot.list, slot.index),
                    __Cr_vector_Statement_ptr_35b77::op_index(slot.list, slot.index.wrapping_add(1)),
                );
                Builder::Invalidate(b);
                {
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_7.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_8.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_9.p(),
                                        {
                                            <basic_string<i8>>::ctor_0(
                                                t_10.p(),
                                                c"swapped ".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_10.live()
                                        },
                                        (*a).base.kind_name(),
                                    );
                                    t_9.live()
                                },
                                c" and ".as_ptr(),
                            );
                            t_8.live()
                        },
                        (*c).base.kind_name(),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_7.live());
                }
                return true;
            }
            attempt = attempt.wrapping_add(1);
        }
        false
    }
}

// --- Call mutator
// ------------------------------------------------------------------------

pub static kCallMaxAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCallMaxAttempts() {
    Tunable::ctor(
        kCallMaxAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Call.max_attempts".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"call/new expressions the Call mutator tries before giving up".as_ptr(),
            __size_: 60,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMutator {
    pub base: Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMutator_vtable {
    pub destroy: unsafe fn(*mut CallMutator),
    pub delete: unsafe fn(*mut CallMutator),
    pub description: unsafe fn(*const CallMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut CallMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const CallMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut CallMutator, i32, i32) -> bool,
}

pub static CallMutator_VTABLE: rt::Const<(rt::VTable<CallMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallMutator_vtable {
        destroy: CallMutator::dtor,
        delete: |p0| unsafe {
            CallMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: CallMutator::Mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl CallMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    /// Closest Fuzzilli counterpart: PropertyAccessorMutator (weight 1, shared
    /// with Expression), up to 3 simultaneous.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Call".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::ctor(
                this as *mut Mutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"adds/removes/spreads arguments, swaps callees, call <-> new".as_ptr(),
                    __size_: 59,
                    _of: std::marker::PhantomData,
                },
                0.5,
                false,
                3,
            );
        }
        (*this).base.base.vptr = &raw const CallMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(candidates, __Cr_vector_Node_ptr_bfb49);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*mut Node>);
            <__Cr_function_8eaa9<*mut Node>>::__Cr_ctor_Lambda_void_Lambda_647_f57c9(
                t_1.p(),
                CallMutator_Mutate_Lambda { _empty: 0 },
            );
            Builder::Collect(candidates, b, t_1.live());
        }
        let _candidates = rt::guard(candidates);
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kCallMaxAttempts.p()) && !__Cr_vector_Node_ptr_bfb49::empty(candidates) {
            'next: {
                let node = *__Cr_vector_Node_ptr_bfb49::op_index(
                    candidates,
                    Random::Index(r, __Cr_vector_Node_ptr_bfb49::size(candidates)),
                );
                let parent = Builder::ParentOf(b, node);
                if parent.is_null() {
                    break 'next;
                }
                if (*parent).Is::<{ ChainExpression::kKind }>() {
                    break 'next;
                }
                rt::local!(gen_, GenContext);
                ContextForNode(gen_, b, node, ctx);
                let _gen = rt::guard(gen_);
                let mut cg = CodeGen::new(gen_);
                let t = Builder::tree(b);
                let args: *mut __Cr_vector_Expression_ptr_1a37f = if (*node).Is::<{ CallExpression::kKind }>() {
                    &raw mut (*Node::Cast::<CallExpression>(node)).arguments
                } else {
                    &raw mut (*Node::Cast::<NewExpression>(node)).arguments
                };
                let callee: *mut *mut Expression = if (*node).Is::<{ CallExpression::kKind }>() {
                    &raw mut (*Node::Cast::<CallExpression>(node)).callee
                } else {
                    &raw mut (*Node::Cast::<NewExpression>(node)).callee
                };
                match Random::Index(r, 6) {
                    0 | 1 => {
                        let at = Random::Index(r, __Cr_vector_Expression_ptr_1a37f::size(args).wrapping_add(1));
                        __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_500a3(
                            args,
                            __wrap_iter::<*const *mut Expression>::new_T_56(
                                __Cr_vector_Expression_ptr_1a37f::begin(args)
                                    .__Cr_op_add_isize_const_972f5(at as isize),
                            ),
                            &mut CodeGen::Value(&raw mut cg, js_type::kUnknown, 1),
                        );
                        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"added argument".as_ptr());
                    }
                    2 => {
                        if __Cr_vector_Expression_ptr_1a37f::empty(args) {
                            break 'next;
                        }
                        let at = Random::Index(r, __Cr_vector_Expression_ptr_1a37f::size(args));
                        let old = *__Cr_vector_Expression_ptr_1a37f::op_index(args, at);
                        if (*old).base.Is::<{ SpreadElement::kKind }>() {
                            break 'next;
                        }
                        {
                            let mut t_3 = rt::room!([*mut Expression; 1]);
                            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                            *__Cr_vector_Expression_ptr_1a37f::op_index(args, at) = if Random::Coin(r) {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_2.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_3 = [old];
                                            &raw const t_3
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                Spread(t, Array(t, t_2.live()) as *mut Expression) as *mut Expression
                            } else {
                                CodeGen::Value(&raw mut cg, js_type::kUnknown, 1)
                            };
                        }
                        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"replaced argument".as_ptr());
                    }
                    3 => {
                        let mut f = CodeGen::Variable(&raw mut cg, js_type::kFunction);
                        if f.is_null() {
                            f = CodeGen::Variable(&raw mut cg, js_type::kClass);
                        }
                        if f.is_null() {
                            break 'next;
                        }
                        if (**callee).base.Is::<{ Identifier::kKind }>()
                            && op_eq_i8_char_traits_i8_1(
                                (*Node::Cast::<Identifier>(*callee as *mut Node)).name,
                                (*f).name,
                            )
                        {
                            break 'next;
                        }
                        {
                            rt::temp!(t_5, basic_string<i8>);
                            rt::temp!(t_4, basic_string<i8>);
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_4.p(), c"callee -> ".as_ptr(), {
                                <basic_string<i8>>::ctor_string_view_0(t_5.p(), (*f).name, rt::zeroed!(allocator<i8>));
                                t_5.live()
                            });
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_4.live());
                        }
                        *callee = f as *mut Expression;
                    }
                    4 => {
                        // call <-> new
                        if (*node).Is::<{ CallExpression::kKind }>() {
                            if (**callee).base.Is::<{ MemberExpression::kKind }>()
                                && (*Node::Cast::<MemberExpression>(*callee as *mut Node)).optional
                            {
                                break 'next;
                            }
                            if (**callee).base.Is::<{ ChainExpression::kKind }>()
                                || (**callee).base.Is::<{ ArrowFunctionExpression::kKind }>()
                            {
                                break 'next;
                            }
                            let n: *mut NewExpression = {
                                rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
                                New(t, *callee, {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(t_6.p(), args);
                                    t_6.live()
                                })
                            };
                            if ReplaceAnchored(b, node, &raw mut (*n).base.base).is_null() {
                                break 'next;
                            }
                            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"call -> new".as_ptr());
                        } else {
                            let c: *mut CallExpression = {
                                rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                                Call(t, *callee, {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(t_7.p(), args);
                                    t_7.live()
                                })
                            };
                            if ReplaceAnchored(b, node, &raw mut (*c).base.base).is_null() {
                                break 'next;
                            }
                            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"new -> call".as_ptr());
                        }
                        return true;
                    }
                    _ => {
                        if !(*node).Is::<{ CallExpression::kKind }>() {
                            break 'next;
                        }
                        // f(args) -> f.call(thisArg, args) / Reflect.apply
                        rt::local!(new_args, __Cr_vector_Expression_ptr_1a37f);
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            new_args,
                            initializer_list::<*mut Expression> {
                                __begin_: &[CodeGen::ObjectLike(&raw mut cg)] as *const [*mut Expression; 1]
                                    as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        let _new_args = rt::guard(new_args);
                        __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_T_542_c4e87(
                            new_args,
                            __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::end(
                                new_args,
                            )),
                            __Cr_vector_Expression_ptr_1a37f::begin(args),
                            __Cr_vector_Expression_ptr_1a37f::end(args),
                        );
                        let c = CallMethod(
                            t,
                            *callee,
                            if Random::Coin(r) {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"call".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"bind".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                }
                            },
                            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(new_args)).0,
                        );
                        if ReplaceAnchored(b, node, &raw mut (*c).base.base).is_null() {
                            break 'next;
                        }
                        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ctx).detail, c"call -> .call/.bind".as_ptr());
                        return true;
                    }
                }
                Builder::Invalidate(b);
                return true;
            }
            attempt = attempt.wrapping_add(1);
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMutator_Mutate_Lambda {
    pub _empty: u8,
}

impl CallMutator_Mutate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let c = Node::As::<CallExpression, { CallExpression::kKind }>(n);
        if !c.is_null() {
            return !(*(*c).callee).base.Is::<{ Super::kKind }>() && !(*c).optional;
        }
        (*n).Is::<{ NewExpression::kKind }>()
    }
}

// --- Splice mutator
// ---------------------------------------------------------------------

pub static kSpliceMinDonorNodes: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpliceMinDonorNodes() {
    Tunable::ctor(
        kSpliceMinDonorNodes.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Splice.min_donor_nodes".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        1024.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest AST nodes a donor statement must have to be spliced".as_ptr(),
            __size_: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSpliceMaxDonorNodes: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpliceMaxDonorNodes() {
    Tunable::ctor(
        kSpliceMaxDonorNodes.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Splice.max_donor_nodes".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        4e02,
        1.0,
        4096.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most AST nodes a donor statement may have to be spliced".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSpliceMaxAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpliceMaxAttempts() {
    Tunable::ctor(
        kSpliceMaxAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Splice.max_attempts".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"donor statements the Splice mutator tries before giving up".as_ptr(),
            __size_: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSpliceSlotAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpliceSlotAttempts() {
    Tunable::ctor(
        kSpliceSlotAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Splice.slot_attempts".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"insertion slots drawn to find one compatible with the donor statement".as_ptr(),
            __size_: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSpliceAnyTypeRewireChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpliceAnyTypeRewireChance() {
    Tunable::ctor(
        kSpliceAnyTypeRewireChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Splice.any_type_rewire_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability of rewiring an external input to a variable of any type when none of its type is visible"
                    .as_ptr(),
            __size_: 100,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSpliceSliceChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpliceSliceChance() {
    Tunable::ctor(
        kSpliceSliceChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Splice.slice_chance".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of splicing earlier statements from the donor block that feed the spliced statement"
                .as_ptr(),
            __size_: 95,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSpliceMaxSliceStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpliceMaxSliceStatements() {
    Tunable::ctor(
        kSpliceMaxSliceStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Splice.max_slice_statements".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most preceding statements from the donor block included in a slice".as_ptr(),
            __size_: 66,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSpliceMutatingStatementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpliceMutatingStatementChance() {
    Tunable::ctor(
        kSpliceMutatingStatementChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Splice.mutating_statement_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of including an earlier statement that uses or mutates a needed variable".as_ptr(),
            __size_: 84,
            _of: std::marker::PhantomData,
        },
    );
}

/// Clones a statement from a donor tree into the destination, renaming the
/// donor's own bindings to avoid clashes and rewiring references to
/// variables declared outside the donor statement to variables visible at
/// the destination (or fresh declarations).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutator {
    pub base: Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutator_vtable {
    pub destroy: unsafe fn(*mut SpliceMutator),
    pub delete: unsafe fn(*mut SpliceMutator),
    pub description: unsafe fn(*const SpliceMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut SpliceMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const SpliceMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut SpliceMutator, i32, i32) -> bool,
}

pub static SpliceMutator_VTABLE: rt::Const<(rt::VTable<SpliceMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpliceMutator_vtable {
        destroy: SpliceMutator::dtor,
        delete: |p0| unsafe {
            SpliceMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: SpliceMutator::Mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl SpliceMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    /// Fuzzilli: SpliceMutator, weight 2, up to 7 simultaneous.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Splice".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::ctor(
                this as *mut Mutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"copies a statement from another program and rewires its inputs".as_ptr(),
                    __size_: 62,
                    _of: std::marker::PhantomData,
                },
                2.0,
                true,
                7,
            );
        }
        (*this).base.base.vptr = &raw const SpliceMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<crate::experimental::redline::core_::program::Program>(
            (*ctx).partner,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return false;
        }
        let r = Builder::rng(b);
        let mut donor_tree = crate::experimental::redline::core_::program::Program::CopyTree((*ctx).partner.op_arrow());
        let _donor_tree = rt::guard(&raw mut donor_tree);
        let mut donor_rng = Random::Fork(r);
        rt::local!(donor, Builder);
        Builder::ctor(donor, donor_tree.get(), &raw mut donor_rng);
        let _donor = rt::guard(donor);
        rt::local!(candidates, __Cr_vector_Node_ptr_bfb49);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<*mut Node>);
            <__Cr_function_8eaa9<*mut Node>>::__Cr_ctor_Lambda_void_Lambda_647_49ce9(
                t_1.p(),
                SpliceMutator_Mutate_Lambda { donor },
            );
            Builder::Collect(candidates, donor, t_1.live());
        }
        let _candidates = rt::guard(candidates);
        if __Cr_vector_Node_ptr_bfb49::empty(candidates) {
            return false;
        }
        let mut attempt: i32 = 0;
        while attempt < Tunable::AsInt(kSpliceMaxAttempts.p()) {
            'next: {
                let donor_node = *__Cr_vector_Node_ptr_bfb49::op_index(
                    candidates,
                    Random::Index(r, __Cr_vector_Node_ptr_bfb49::size(candidates)),
                );
                rt::local!(req, Requirements);
                AnalyzeRequirements(req, donor_node);
                let _req = rt::guard(req);
                // Find a compatible insertion slot.
                let mut slot = Builder_Slot::new();
                let mut found = false;
                let mut i: i32 = 0;
                while i < Tunable::AsInt(kSpliceSlotAttempts.p()) {
                    slot = Builder::RandomInsertionSlot(b);
                    if !Builder_Slot::valid(&raw const slot) {
                        return false;
                    }
                    if {
                        rt::temp!(t_2, Builder_Context);
                        Builder::ContextAtSlot(t_2.p(), b, &raw const slot);
                        Compatible(req, t_2.live())
                    } {
                        found = true;
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if !found {
                    break 'next;
                }
                if Self::Splice(this, b, donor, Node::Cast::<Statement>(donor_node), &raw const slot, ctx) {
                    return true;
                }
            }
            attempt = attempt.wrapping_add(1);
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutator_Mutate_Lambda {
    pub donor: *mut Builder,
}

impl SpliceMutator_Mutate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        if !(*n).IsStatement() {
            return false;
        }
        let s = Node::Cast::<Statement>(n);
        if IsDirective(s)
            || (*s).base.Is::<{ EmptyStatement::kKind }>()
            || (*s).base.Is::<{ BreakStatement::kKind }>()
            || (*s).base.Is::<{ ContinueStatement::kKind }>()
            || (*s).base.Is::<{ ReturnStatement::kKind }>()
            || (*s).base.Is::<{ DebuggerStatement::kKind }>()
        {
            return false;
        }
        // Loop heads (`for (const e of ...)`) are declarations without
        // initializers: not statements on their own.
        if (*s).base.Is::<{ VariableDeclaration::kKind }>() {
            let parent = Builder::ParentOf((*this).donor, n);
            if !parent.is_null()
                && ((*parent).Is::<{ ForStatement::kKind }>()
                    || (*parent).Is::<{ ForInStatement::kKind }>()
                    || (*parent).Is::<{ ForOfStatement::kKind }>())
            {
                return false;
            }
        }
        // Code using a private name of its class cannot leave it.
        if UsesPrivateNameOfEnclosingClass(n) {
            return false;
        }
        let size = CountNodes(n);
        let min_nodes = Tunable::AsInt(kSpliceMinDonorNodes.p()) as usize;
        let max_nodes = Tunable::AsInt(kSpliceMaxDonorNodes.p()) as usize;
        size >= min_nodes && size <= max_nodes
    }
}

impl SpliceMutator {
    #[inline]
    pub unsafe fn Splice(
        this: *mut Self,
        b: *mut Builder,
        donor: *mut Builder,
        donor_stmt: *mut Statement,
        slot: *const Builder_Slot,
        ctx: *mut MutationContext,
    ) -> bool {
        let r = Builder::rng(b);
        let mut t = Builder::tree(b);
        let donor_scopes = Builder::scopes(donor);
        rt::local!(slice, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            slice,
            initializer_list::<*mut Statement> {
                __begin_: &[donor_stmt] as *const [*mut Statement; 1] as *const *mut Statement,
                __size_: 1,
            },
        );
        let _slice = rt::guard(slice);
        let max_extra = Tunable::AsInt(kSpliceMaxSliceStatements.p());
        if max_extra > 0 && Random::Chance(r, Tunable::call(kSpliceSliceChance.p())) {
            let donor_slot = Builder::SlotOf(donor, donor_stmt);
            if Builder_Slot::valid(&raw const donor_slot) && donor_slot.index > 0 {
                rt::local!(dest_ctx, Builder_Context);
                Builder::ContextAtSlot(dest_ctx, b, slot);
                let _dest_ctx = rt::guard(dest_ctx);
                let max_nodes = Tunable::AsInt(kSpliceMaxDonorNodes.p()) as usize;
                let mut idx = donor_slot.index;
                while idx > 0 && (__Cr_vector_Statement_ptr_35b77::size(slice) as i32).wrapping_sub(1) < max_extra {
                    let mut slice_nodes = flat_hash_set_const_Node_ptr_d57b::absl_new_5aaa5();
                    let _slice_nodes = rt::guard(&raw mut slice_nodes);
                    for s in rt::values(
                        __Cr_vector_Statement_ptr_35b77::begin(slice).__i_,
                        __Cr_vector_Statement_ptr_35b77::end(slice).__i_,
                    ) {
                        fast_Walk_Node_ptr_Lambda_ref_752_76d79::<SpliceMutator_Splice_Lambda_2151>(
                            s as *mut Node,
                            &mut SpliceMutator_Splice_Lambda_2151 { slice_nodes: &raw mut slice_nodes },
                        );
                    }
                    let mut needed = flat_hash_set_Binding_ptr_Hash_6e52::absl_new_5aaa5();
                    let _needed = rt::guard(&raw mut needed);
                    for s in rt::values(
                        __Cr_vector_Statement_ptr_35b77::begin(slice).__i_,
                        __Cr_vector_Statement_ptr_35b77::end(slice).__i_,
                    ) {
                        fast_Walk_Node_ptr_Lambda_ref_752_24c51::<SpliceMutator_Splice_Lambda_2158>(
                            s as *mut Node,
                            &mut SpliceMutator_Splice_Lambda_2158 {
                                donor_scopes,
                                slice_nodes: &raw mut slice_nodes,
                                needed: &raw mut needed,
                            },
                        );
                    }
                    if container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Binding>>::empty(
                        &raw const needed.base,
                    ) {
                        break;
                    }
                    idx = idx.wrapping_sub(1);
                    let prev = *__Cr_vector_Statement_ptr_35b77::op_index(donor_slot.list, idx);
                    if IsDirective(prev)
                        || (*prev).base.Is::<{ EmptyStatement::kKind }>()
                        || (*prev).base.Is::<{ BreakStatement::kKind }>()
                        || (*prev).base.Is::<{ ContinueStatement::kKind }>()
                        || (*prev).base.Is::<{ ReturnStatement::kKind }>()
                        || (*prev).base.Is::<{ DebuggerStatement::kKind }>()
                    {
                        continue;
                    }
                    let vd = Node::As::<VariableDeclaration, { VariableDeclaration::kKind }>(prev as *mut Node);
                    if !vd.is_null() {
                        if (*vd).declaration_kind == variable_kind::kUsing
                            || (*vd).declaration_kind == variable_kind::kAwaitUsing
                        {
                            continue;
                        }
                    }
                    if {
                        rt::temp!(t_1, Requirements);
                        UsesPrivateNameOfEnclosingClass(prev as *mut Node)
                            || CountNodes(prev as *const Node) > max_nodes
                            || !Compatible(
                                {
                                    AnalyzeRequirements(t_1.p(), prev as *mut Node);
                                    t_1.live()
                                },
                                dest_ctx,
                            )
                    } {
                        continue;
                    }
                    let mut declares_needed = false;
                    let mut uses_needed = false;
                    fast_Walk_Node_ptr_Lambda_ref_752_51453::<SpliceMutator_Splice_Lambda_2199>(
                        prev as *mut Node,
                        &mut SpliceMutator_Splice_Lambda_2199 {
                            donor_scopes,
                            needed: &raw mut needed,
                            declares_needed: &raw mut declares_needed,
                            uses_needed: &raw mut uses_needed,
                        },
                    );
                    if declares_needed
                        || (uses_needed && Random::Chance(r, Tunable::call(kSpliceMutatingStatementChance.p())))
                    {
                        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_d1c23(
                            slice,
                            __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::begin(
                                slice,
                            )),
                            &raw const prev,
                        );
                    }
                }
            }
        }
        // Nodes inside the donor slice.
        let mut inside = flat_hash_set_const_Node_ptr_d57b::absl_new_5aaa5();
        let _inside = rt::guard(&raw mut inside);
        for s in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin(slice).__i_,
            __Cr_vector_Statement_ptr_35b77::end(slice).__i_,
        ) {
            fast_Walk_Node_ptr_Lambda_ref_752_2a0e5::<SpliceMutator_Splice_Lambda_2224>(
                s as *mut Node,
                &mut SpliceMutator_Splice_Lambda_2224 { inside: &raw mut inside },
            );
        }
        // Clone and map donor nodes to clone nodes.
        let mut clones = __Cr_vector_Statement_ptr_35b77::new();
        let _clones = rt::guard(&raw mut clones);
        __Cr_vector_Statement_ptr_35b77::__Cr_reserve_usize_4df19(
            &raw mut clones,
            __Cr_vector_Statement_ptr_35b77::size(slice),
        );
        let mut to_clone = flat_hash_map_const_Node_ptr_6420::absl_new_62f29();
        let _to_clone = rt::guard(&raw mut to_clone);
        let mut total_nodes: usize = 0;
        for s in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin(slice).__i_,
            __Cr_vector_Statement_ptr_35b77::end(slice).__i_,
        ) {
            let clone = Tree::Clone__T::<Statement>(t, s);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut clones, clone);
            ParallelWalk::<SpliceMutator_Splice_Lambda_2237>(
                s as *mut Node,
                clone as *mut Node,
                &mut SpliceMutator_Splice_Lambda_2237 { to_clone: &raw mut to_clone },
            );
            total_nodes = total_nodes.wrapping_add(CountNodes(s as *const Node));
        }
        // Classify bindings touched by the donor. They are collected in the
        // order of their first occurrence in the (source-ordered) walk so that
        // the renaming below is deterministic for a given seed.
        let mut internal = vector_Binding_ptr::new();
        let _internal = rt::guard(&raw mut internal);
        let mut external = vector_Binding_ptr::new();
        let _external = rt::guard(&raw mut external);
        let mut seen = flat_hash_set_Binding_ptr_Hash_6e52::absl_new_5aaa5();
        let _seen = rt::guard(&raw mut seen);
        for s in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin(slice).__i_,
            __Cr_vector_Statement_ptr_35b77::end(slice).__i_,
        ) {
            fast_Walk_Node_ptr_Lambda_ref_752_fefed::<SpliceMutator_Splice_Lambda_2246>(
                s as *mut Node,
                &mut SpliceMutator_Splice_Lambda_2246 {
                    donor_scopes,
                    seen: &raw mut seen,
                    inside: &raw mut inside,
                    internal: &raw mut internal,
                    external: &raw mut external,
                },
            );
        }
        // Names in the destination and in the donor must not collide with fresh
        // names.
        Builder::ReserveNames(b, ScopeAnalysis::all_names(donor_scopes));
        let dest_names = ScopeAnalysis::all_names(Builder::scopes(b));
        rt::local!(used_names, flat_hash_set_string_view_8258);
        flat_hash_set_string_view_8258::ctor_const_iterator(
            used_names,
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::begin_const::<
                basic_string_view<i8, char_traits_i8>,
            >(dest_names as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>),
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::end_const::<
                basic_string_view<i8, char_traits_i8>,
            >(dest_names as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>),
            0,
            &rt::zeroed!(StringHash),
            &rt::zeroed!(StringEq),
            &rt::zeroed!(allocator_string_view),
        );
        let _used_names = rt::guard(used_names);
        rt::local!(visible, vector_Variable);
        Builder::VisibleAtSlot(visible, b, slot);
        let _visible = rt::guard(visible);
        let rename = SpliceMutator_Splice_Lambda_2271 { t: &raw mut t, to_clone: &raw mut to_clone };
        let mut renamed: i32 = 0;
        let mut rewired: i32 = 0;
        let mut declared: i32 = 0;
        for binding in rt::values(
            vector_Binding_ptr::begin(&raw mut internal).__i_,
            vector_Binding_ptr::end(&raw mut internal).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1(
                (*binding).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arguments".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                continue;
            }
            if container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::count_string_view(
                used_names as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
                &raw const (*binding).name,
            ) != 0
            {
                let fresh = Builder::FreshName(b, (*binding).name);
                SpliceMutator_Splice_Lambda_2271::call(&raw const rename, binding, fresh);
                container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_string_view(
                    used_names as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
                    fresh,
                );
                renamed = renamed.wrapping_add(1);
            } else {
                container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_string_view(
                    used_names as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
                    (*binding).name,
                );
            }
        }
        let mut prologue = __Cr_vector_Statement_ptr_35b77::new();
        let _prologue = rt::guard(&raw mut prologue);
        for binding in rt::values(
            vector_Binding_ptr::begin(&raw mut external).__i_,
            vector_Binding_ptr::end(&raw mut external).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1(
                (*binding).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arguments".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                continue;
            }
            let type_ = Builder::GuessType(donor, binding);
            let mut options = vector_const_Variable_ptr::new();
            let _options = rt::guard(&raw mut options);
            for v in rt::each(vector_Variable::begin(visible).__i_, vector_Variable::end(visible).__i_) {
                if op_eq_i8_char_traits_i8_1(
                    (*v).name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"arguments".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    continue;
                }
                if (*binding).assigned && (*v).is_constant {
                    continue;
                }
                if type_ == js_type::kUnknown || (*v).type_ == type_ {
                    vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut options, v);
                }
            }
            if vector_const_Variable_ptr::empty(&raw const options)
                && Random::Chance(r, Tunable::call(kSpliceAnyTypeRewireChance.p()))
            {
                for v in rt::each(vector_Variable::begin(visible).__i_, vector_Variable::end(visible).__i_) {
                    if op_eq_i8_char_traits_i8_1(
                        (*v).name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"arguments".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) || ((*binding).assigned && (*v).is_constant)
                    {
                        continue;
                    }
                    vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut options, v);
                }
            }
            if !vector_const_Variable_ptr::empty(&raw const options) {
                let choice = *vector_const_Variable_ptr::op_index(
                    &raw mut options,
                    Random::Index(r, vector_const_Variable_ptr::size(&raw const options)),
                );
                SpliceMutator_Splice_Lambda_2271::call(&raw const rename, binding, (*choice).name);
                rewired = rewired.wrapping_add(1);
            } else {
                // Declare a stand-in before the spliced statement.
                let name: basic_string_view<i8, char_traits_i8> =
                    if container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::count_string_view(
                        used_names as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
                        &raw const (*binding).name,
                    ) != 0
                    {
                        Builder::FreshName(b, (*binding).name)
                    } else {
                        Tree::Intern(t, (*binding).name)
                    };
                container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_string_view(
                    used_names as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
                    name,
                );
                if !op_eq_i8_char_traits_i8_1(name, (*binding).name) {
                    SpliceMutator_Splice_Lambda_2271::call(&raw const rename, binding, name);
                }
                rt::local!(gen_, GenContext);
                ContextForSlot(gen_, b, slot, ctx);
                let _gen = rt::guard(gen_);
                let mut cg = CodeGen::new(gen_);
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    &raw mut prologue,
                    Let(t, name, CodeGen::Literal(&raw mut cg, type_)) as *mut Statement,
                );
                declared = declared.wrapping_add(1);
            }
        }
        for c in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin(&raw mut clones).__i_,
            __Cr_vector_Statement_ptr_35b77::end(&raw mut clones).__i_,
        ) {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut prologue, c);
        }
        Builder::InsertAll(b, slot, &raw const prologue);
        {
            rt::temp!(t_2, basic_string<i8>);
            StringPrintf(
                t_2.p(),
                c"spliced %s (%zu stmts, %zu nodes; %d renamed, %d rewired, %d declared)".as_ptr(),
                rt::va!(
                    (*donor_stmt).base.kind_name(),
                    __Cr_vector_Statement_ptr_35b77::size(slice),
                    total_nodes,
                    renamed,
                    rewired,
                    declared
                ),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_2.live());
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutator_Splice_Lambda_2151 {
    pub slice_nodes: *mut flat_hash_set_const_Node_ptr_d57b,
}

impl SpliceMutator_Splice_Lambda_2151 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Node>>::insert_Node_ptr_0(
            (*this).slice_nodes as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const Node>>,
            &raw const n,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutator_Splice_Lambda_2158 {
    pub donor_scopes: *mut ScopeAnalysis,
    pub slice_nodes: *mut flat_hash_set_const_Node_ptr_d57b,
    pub needed: *mut flat_hash_set_Binding_ptr_Hash_6e52,
}

impl SpliceMutator_Splice_Lambda_2158 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::As::<Identifier, { Identifier::kKind }>(n);
        if !id.is_null() {
            let binding = ScopeAnalysis::BindingOf((*this).donor_scopes, id);
            if !binding.is_null()
                && !op_eq_i8_char_traits_i8_1(
                    (*binding).name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"arguments".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                let mut declared_in_slice = false;
                for d in rt::values(
                    __Cr_vector_Identifier_ptr_0287e::begin(&raw mut (*binding).declarations).__i_,
                    __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*binding).declarations).__i_,
                ) {
                    if container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Node>>::count_Identifier_ptr(
                        (*this).slice_nodes
                            as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const Node>>,
                        &raw const d,
                    ) != 0
                    {
                        declared_in_slice = true;
                        break;
                    }
                }
                if !declared_in_slice {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Binding>>::insert_Binding_ptr(
                        (*this).needed as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut Binding>>,
                        binding,
                    );
                }
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutator_Splice_Lambda_2199 {
    pub donor_scopes: *mut ScopeAnalysis,
    pub needed: *mut flat_hash_set_Binding_ptr_Hash_6e52,
    pub declares_needed: *mut bool,
    pub uses_needed: *mut bool,
}

impl SpliceMutator_Splice_Lambda_2199 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::As::<Identifier, { Identifier::kKind }>(n);
        if !id.is_null() {
            let binding = ScopeAnalysis::BindingOf((*this).donor_scopes, id);
            if !binding.is_null() && container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Binding>>::container_internal_count_Binding_ptr_Binding_ptr_ref_const_3478_c621b((*this).needed as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut Binding>>, &raw const binding) != 0 {
                if !__Cr_op_eq_T_T_bc68b::<*mut Identifier>(__Cr_find_T_T_T_232_a6d55::<Identifier>(__Cr_vector_Identifier_ptr_0287e::begin(&raw mut (*binding).declarations), __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*binding).declarations), &raw const id), __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*binding).declarations)) {
                    *(*this).declares_needed = true;
                } else {
                    *(*this).uses_needed = true;
                }
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutator_Splice_Lambda_2224 {
    pub inside: *mut flat_hash_set_const_Node_ptr_d57b,
}

impl SpliceMutator_Splice_Lambda_2224 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Node>>::insert_Node_ptr_0(
            (*this).inside as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const Node>>,
            &raw const n,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutator_Splice_Lambda_2237 {
    pub to_clone: *mut flat_hash_map_const_Node_ptr_6420,
}

impl SpliceMutator_Splice_Lambda_2237 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *mut Node, c: *mut Node) {
        *raw_hash_map_62c9::op_index_Node_ptr_fc96((*this).to_clone as *mut raw_hash_map_62c9, &raw const a) = c;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutator_Splice_Lambda_2246 {
    pub donor_scopes: *mut ScopeAnalysis,
    pub seen: *mut flat_hash_set_Binding_ptr_Hash_6e52,
    pub inside: *mut flat_hash_set_const_Node_ptr_d57b,
    pub internal: *mut vector_Binding_ptr,
    pub external: *mut vector_Binding_ptr,
}

impl SpliceMutator_Splice_Lambda_2246 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::As::<Identifier, { Identifier::kKind }>(n);
        if !id.is_null() {
            let binding = ScopeAnalysis::BindingOf((*this).donor_scopes, id);
            if binding.is_null()
                || !container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Binding>>::insert_Binding_ptr(
                    (*this).seen as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut Binding>>,
                    binding,
                )
                .second
            {
                return true;
            }
            let mut declared_inside = false;
            for d in rt::values(
                __Cr_vector_Identifier_ptr_0287e::begin(&raw mut (*binding).declarations).__i_,
                __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*binding).declarations).__i_,
            ) {
                if container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const Node>>::count_Identifier_ptr(
                    (*this).inside as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy<*const Node>>,
                    &raw const d,
                ) != 0
                {
                    declared_inside = true;
                }
            }
            vector_Binding_ptr::__Cr_push_back_T_7444b(
                if declared_inside { (*this).internal } else { (*this).external },
                binding,
            );
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutator_Splice_Lambda_2271 {
    pub t: *mut *mut Tree,
    pub to_clone: *mut flat_hash_map_const_Node_ptr_6420,
}

impl SpliceMutator_Splice_Lambda_2271 {
    #[inline]
    pub unsafe fn call(this: *const Self, binding: *mut Binding, new_name: basic_string_view<i8, char_traits_i8>) {
        let interned = Tree::Intern(*(*this).t, new_name);
        for d in rt::values(
            __Cr_vector_Identifier_ptr_0287e::begin(&raw mut (*binding).declarations).__i_,
            __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*binding).declarations).__i_,
        ) {
            let it = raw_hash_set_3ce2::container_internal_find_Identifier_ptr_Identifier_ptr_ref_3509_2a729(
                &raw mut (*(*this).to_clone).base.base,
                &raw const d,
            );
            if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
                FlatHashMapPolicy<*const Node, *mut Node>,
                map_slot_type<*const Node, *mut Node>,
            >(
                &raw const it,
                &raw_hash_set_3ce2::end::<map_slot_type<*const Node, *mut Node>>(
                    &raw mut (*(*this).to_clone).base.base,
                ),
            ) {
                (*Node::Cast::<Identifier>((*raw_hash_set_3ce2_iterator::op_arrow(&raw const it)).second)).name =
                    interned;
            }
        }
        for ref_ in rt::values(
            __Cr_vector_Identifier_ptr_0287e::begin(&raw mut (*binding).references).__i_,
            __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*binding).references).__i_,
        ) {
            let it = raw_hash_set_3ce2::container_internal_find_Identifier_ptr_Identifier_ptr_ref_3509_2a729(
                &raw mut (*(*this).to_clone).base.base,
                &raw const ref_,
            );
            if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
                FlatHashMapPolicy<*const Node, *mut Node>,
                map_slot_type<*const Node, *mut Node>,
            >(
                &raw const it,
                &raw_hash_set_3ce2::end::<map_slot_type<*const Node, *mut Node>>(
                    &raw mut (*(*this).to_clone).base.base,
                ),
            ) {
                (*Node::Cast::<Identifier>((*raw_hash_set_3ce2_iterator::op_arrow(&raw const it)).second)).name =
                    interned;
            }
        }
    }
}

// --- Combine mutator
// -----------------------------------------------------------------------

pub static kCombineIifeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCombineIifeChance() {
    Tunable::ctor(
        kCombineIifeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Combine.iife_chance".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of merging the partner program as an IIFE rather than flat at the top level"
                .as_ptr(),
            __size_: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kCombineSlotAttempts: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCombineSlotAttempts() {
    Tunable::ctor(
        kCombineSlotAttempts.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Combine.slot_attempts".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"insertion slots drawn to find one whose strictness suits the partner program".as_ptr(),
            __size_: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kCombineIifeAtEndChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCombineIifeAtEndChance() {
    Tunable::ctor(
        kCombineIifeAtEndChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Combine.iife_at_end_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the IIFE goes at the end of the program rather than at a random slot".as_ptr(),
            __size_: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kCombineFlatAtEndChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCombineFlatAtEndChance() {
    Tunable::ctor(
        kCombineFlatAtEndChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"mutators.Combine.flat_at_end_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the flat merge is appended at the end rather than at a random top-level index"
                .as_ptr(),
            __size_: 94,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineMutator {
    pub base: Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineMutator_vtable {
    pub destroy: unsafe fn(*mut CombineMutator),
    pub delete: unsafe fn(*mut CombineMutator),
    pub description: unsafe fn(*const CombineMutator) -> basic_string_view<i8, char_traits_i8>,
    pub Mutate: unsafe fn(*mut CombineMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const CombineMutator) -> bool,
    pub SetInsertCounts: unsafe fn(*mut CombineMutator, i32, i32) -> bool,
}

pub static CombineMutator_VTABLE: rt::Const<(rt::VTable<CombineMutator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CombineMutator_vtable {
        destroy: CombineMutator::dtor,
        delete: |p0| unsafe {
            CombineMutator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        Mutate: CombineMutator::Mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        SetInsertCounts: |p0, p1, p2| unsafe { Mutator::SetInsertCounts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl CombineMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutator::dtor(this as *mut Mutator); }

    /// Fuzzilli: CombineMutator, weight 1, one program per application.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Combine".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::ctor(
                this as *mut Mutator,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"merges another whole program in (as an IIFE or flat with renaming)".as_ptr(),
                    __size_: 66,
                    _of: std::marker::PhantomData,
                },
                1.0,
                true,
                1,
            );
        }
        (*this).base.base.vptr = &raw const CombineMutator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        if __Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<crate::experimental::redline::core_::program::Program>(
            (*ctx).partner,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return false;
        }
        let r = Builder::rng(b);
        let mut donor_tree = crate::experimental::redline::core_::program::Program::CopyTree((*ctx).partner.op_arrow());
        let _donor_tree = rt::guard(&raw mut donor_tree);
        let mut donor_rng = Random::Fork(r);
        rt::local!(donor, Builder);
        Builder::ctor(donor, donor_tree.get(), &raw mut donor_rng);
        let _donor = rt::guard(donor);
        let donor_root = Builder::root(donor);
        if __Cr_vector_Statement_ptr_35b77::empty(&raw const (*donor_root).body) {
            return false;
        }
        rt::local!(req, Requirements);
        AnalyzeRequirements(req, donor_root as *mut Node);
        let _req = rt::guard(req);
        let t = Builder::tree(b);
        if Random::Chance(r, Tunable::call(kCombineIifeChance.p())) {
            // IIFE: `(function() { <donor> })();` at a random insertion slot.
            let mut slot = Builder_Slot::new();
            let mut found = false;
            let mut i: i32 = 0;
            while i < Tunable::AsInt(kCombineSlotAttempts.p()) {
                {
                    slot = if Random::Chance(r, Tunable::call(kCombineIifeAtEndChance.p())) {
                        Builder_Slot {
                            list: &raw mut (*Builder::root(b)).body,
                            index: __Cr_vector_Statement_ptr_35b77::size(&raw const (*Builder::root(b)).body),
                            owner: Builder::root(b) as *mut Node,
                        }
                    } else {
                        Builder::RandomInsertionSlot(b)
                    };
                    if !Builder_Slot::valid(&raw const slot) {
                        return false;
                    }
                    rt::local!(c, Builder_Context);
                    Builder::ContextAtSlot(c, b, &raw const slot);
                    let _c = rt::guard(c);
                    if !(*req).needs_sloppy || !(*c).strict {
                        found = true;
                        break;
                    }
                }
                i = i.wrapping_add(1);
            }
            if !found {
                return false;
            }
            let mut body = __Cr_vector_Statement_ptr_35b77::new();
            let _body = rt::guard(&raw mut body);
            __Cr_vector_Statement_ptr_35b77::__Cr_reserve_usize_4df19(
                &raw mut body,
                __Cr_vector_Statement_ptr_35b77::size(&raw const (*donor_root).body),
            );
            for s in rt::values(
                __Cr_vector_Statement_ptr_35b77::begin(&raw mut (*donor_root).body).__i_,
                __Cr_vector_Statement_ptr_35b77::end(&raw mut (*donor_root).body).__i_,
            ) {
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    &raw mut body,
                    Tree::Clone__T::<Statement>(t, s),
                );
            }
            let fn_ = Function(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(vector_string_view::new()).0,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
                false,
                false,
            ) as *mut Expression;
            Builder::Insert(
                b,
                &raw const slot,
                ExprStmt(t, Call(t, fn_, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0) as *mut Expression)
                    as *mut Statement,
            );
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c"combined as IIFE (%zu statements)".as_ptr(),
                    rt::va!(__Cr_vector_Statement_ptr_35b77::size(&raw const (*donor_root).body)),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_1.live());
            }
            return true;
        }
        // Flat merge into the top level, renaming clashing top-level bindings.
        if (*req).needs_sloppy && (*Builder::root(b)).strict {
            return false;
        }
        let donor_scopes = Builder::scopes(donor);
        Builder::ReserveNames(b, ScopeAnalysis::all_names(donor_scopes));
        let dest_names = ScopeAnalysis::all_names(Builder::scopes(b));
        let mut renamed: i32 = 0;
        let mut clashing = vector_Binding_ptr::new();
        let _clashing = rt::guard(&raw mut clashing);
        let range_2 = &raw mut (*ScopeAnalysis::root(donor_scopes)).bindings;
        for binding in rt::values(vector_Binding_ptr::begin(range_2).__i_, vector_Binding_ptr::end(range_2).__i_) {
            if container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::count_string_view(
                dest_names as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>,
                &raw const (*binding).name,
            ) != 0
            {
                vector_Binding_ptr::__Cr_push_back_T_7444b(&raw mut clashing, binding);
            }
        }
        for binding in rt::values(
            vector_Binding_ptr::begin(&raw mut clashing).__i_,
            vector_Binding_ptr::end(&raw mut clashing).__i_,
        ) {
            RenameBinding(donor_tree.get(), binding, Builder::FreshName(b, (*binding).name));
            renamed = renamed.wrapping_add(1);
        }
        let mut statements = __Cr_vector_Statement_ptr_35b77::new();
        let _statements = rt::guard(&raw mut statements);
        for s in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin(&raw mut (*donor_root).body).__i_,
            __Cr_vector_Statement_ptr_35b77::end(&raw mut (*donor_root).body).__i_,
        ) {
            if IsDirective(s) {
                continue;
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut statements,
                Tree::Clone__T::<Statement>(t, s),
            );
        }
        if __Cr_vector_Statement_ptr_35b77::empty(&raw const statements) {
            return false;
        }
        let dest = &raw mut (*Builder::root(b)).body;
        let mut first: usize = 0;
        while first < __Cr_vector_Statement_ptr_35b77::size(dest)
            && IsDirective(*__Cr_vector_Statement_ptr_35b77::op_index(dest, first))
        {
            first = first.wrapping_add(1);
        }
        let index: usize = if Random::Chance(r, Tunable::call(kCombineFlatAtEndChance.p())) {
            __Cr_vector_Statement_ptr_35b77::size(dest)
        } else {
            Random::Range(r, first as isize, __Cr_vector_Statement_ptr_35b77::size(dest) as isize) as usize
        };
        let mut slot = Builder_Slot { list: dest, index, owner: Builder::root(b) as *mut Node };
        Builder::InsertAll(b, &raw const slot, &raw const statements);
        {
            rt::temp!(t_2, basic_string<i8>);
            StringPrintf(
                t_2.p(),
                c"combined flat (%zu statements, %d renamed)".as_ptr(),
                rt::va!(__Cr_vector_Statement_ptr_35b77::size(&raw const statements), renamed),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ctx).detail, t_2.live());
        }
        true
    }
}

impl MutatorSet {
    // --- MutatorSet
    // ------------------------------------------------------------------------------

    pub unsafe fn CreateDefault() -> unique_ptr_MutatorSet {
        let mut set = make_unique_T_712::<Self>(Self::new());
        let _set = rt::guard(&raw mut set);
        let add = MutatorSet_CreateDefault_Lambda { set: &raw mut set };
        // Fuzzilli: CodeGenMutator, weight 2, 1-3 insertion points per
        // application, each with about five instructions' worth of new code
        // (defaultCodeGenerationAmount) = 1-3 generator outputs here.
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<InsertMutator>(
                &mut rt::scoped(make_unique_InsertMutator_3872(
                    c"CodeGen".as_ptr() as *const [i8; 8],
                    c"inserts freshly generated statements".as_ptr() as *const [i8; 37],
                    &mut 2,
                    &mut rt::scoped(vector_string::new()).0,
                    &mut false,
                    /* min_count= */ &mut 1,
                    /* extra_count= */ &mut 2,
                    /* at_top= */ &mut false,
                    /* max_simultaneous= */ &mut 3,
                ))
                .0,
            ),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<ExploreMutator>(
                &mut rt::scoped(make_unique_ExploreMutator_0()).0,
            ),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<ProbingMutator>(
                &mut rt::scoped(make_unique_ProbingMutator_0()).0,
            ),
        );
        // Weight 0: never picked at random; the worker applies it to the parent of
        // every mutation chain so that the mutators have fresh values to work with
        // (10-15 values, like Fuzzilli's buildPrefix()). Only generators that
        // cannot throw, in a context that makes CodeGen produce values that cannot
        // throw: an exception in the prefix would fail every mutant of the chain.
        rt::local!(prefix_generators, vector_string);
        {
            rt::temp!(t_1, [basic_string<i8>; 12]);
            let a_2 = t_1.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_2, c"IntegerDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(1), c"FloatDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(2), c"StringDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(3), c"BooleanDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(4), c"BigIntDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(5), c"RegExpDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(6), c"SymbolDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(7), c"ArrayDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(8), c"ObjectDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(9), c"TypedArrayDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(10), c"ArrowDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(11), c"TemplateDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                prefix_generators,
                initializer_list::<basic_string<i8>> { __begin_: t_1.live() as *const basic_string<i8>, __size_: 12 },
            );
        }
        let _prefix_generators = rt::guard(prefix_generators);
        let range_1 = CannotThrowValueGenerators();
        for name in rt::each(vector_string::begin_const(range_1).__i_, vector_string::end_const(range_1).__i_) {
            vector_string::__Cr_push_back_string_ref_ccded(prefix_generators, name);
        }
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<InsertMutator>(
                &mut rt::scoped(make_unique_InsertMutator_514c(
                    c"Prefix".as_ptr() as *const [i8; 7],
                    c"fresh value declarations at the top of a mutation chain's parent".as_ptr() as *const [i8; 65],
                    &mut 0,
                    prefix_generators,
                    &mut false,
                    /* min_count= */ &mut 10,
                    /* extra_count= */ &mut 5,
                    /* at_top= */ &mut true,
                    /* max_simultaneous= */ &mut 1,
                    /* cannot_throw= */ &mut true,
                ))
                .0,
            ),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<SpliceMutator>(&mut rt::scoped(make_unique_SpliceMutator_0()).0),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<CombineMutator>(
                &mut rt::scoped(make_unique_CombineMutator_0()).0,
            ),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<InputMutator>(&mut rt::scoped(make_unique_InputMutator_0()).0),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<OperationMutator>(
                &mut rt::scoped(make_unique_OperationMutator_0()).0,
            ),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<ExpressionMutator>(
                &mut rt::scoped(make_unique_ExpressionMutator_0()).0,
            ),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<CallMutator>(&mut rt::scoped(make_unique_CallMutator_0()).0),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<RemoveMutator>(&mut rt::scoped(make_unique_RemoveMutator_0()).0),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<WrapMutator>(&mut rt::scoped(make_unique_WrapMutator_0()).0),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<DuplicateMutator>(
                &mut rt::scoped(make_unique_DuplicateMutator_0()).0,
            ),
        );
        MutatorSet_CreateDefault_Lambda::call(
            &raw const add,
            unique_ptr_Mutator::__Cr_new_T_192_5224d::<ReorderMutator>(
                &mut rt::scoped(make_unique_ReorderMutator_0()).0,
            ),
        );
        // No Fuzzilli counterpart as a mutator (Fuzzilli reaches the JIT through
        // its code generators, which CodeGen also has): weight 0 by default.
        {
            rt::temp!(t_4, [basic_string<i8>; 8]);
            rt::temp!(t_3, vector_string);
            rt::temp!(t_6, unique_ptr_InsertMutator);
            *t_6.p() = make_unique_InsertMutator_06ce(
                c"JitStress".as_ptr() as *const [i8; 10],
                c"inserts JIT tiering/deopt/GC idioms around existing functions".as_ptr() as *const [i8; 62],
                &mut 0,
                {
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_3.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_5 = t_4.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_5, c"JitOptimize".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(
                                    a_5.add(1),
                                    c"JitBaseline".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(a_5.add(2), c"Deopt".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(a_5.add(3), c"OsrLoop".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(
                                    a_5.add(4),
                                    c"NativeCall".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(a_5.add(5), c"Gc".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(
                                    a_5.add(6),
                                    c"ElementsKind".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::ctor_0(
                                    a_5.add(7),
                                    c"ShapeChange".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_4.live()
                            } as *const basic_string<i8>,
                            __size_: 8,
                        },
                    );
                    t_3.live()
                },
                &mut true,
            );
            MutatorSet_CreateDefault_Lambda::call(
                &raw const add,
                unique_ptr_Mutator::__Cr_new_T_192_5224d::<InsertMutator>(t_6.live()),
            );
        }
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !Self::SetSelector(
            set.op_arrow(),
            unique_ptr_Selector_Mutator::__Cr_new_T_192_5224d::<WeightedSelector<Mutator>>(
                &mut rt::scoped(make_unique_e76b(
                    c"mutator".as_ptr() as *const [i8; 8],
                    &mut rt::scoped(vector_pair_string_f64::new()).0,
                ))
                .0,
            ),
            error,
        ) {
            Log(
                log_level::kError,
                c"mutators".as_ptr(),
                c"default mutator strategy: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return unique_ptr_MutatorSet::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_MutatorSet::new(&raw mut set)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorSet_CreateDefault_Lambda {
    pub set: *mut unique_ptr_MutatorSet,
}

impl MutatorSet_CreateDefault_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut m: unique_ptr_Mutator) {
        let _m = rt::guard(&raw mut m);
        vector_Mutator_ptr::__Cr_push_back_T_780bf(&raw mut (*(*(*this).set).op_arrow()).candidates_, m.get());
        vector_unique_ptr_Mutator::__Cr_push_back_T_73067(&raw mut (*(*(*this).set).op_arrow()).mutators_, &raw mut m);
    }
}

impl MutatorSet {
    /// Number of fresh values the Prefix mutator declares: min_values plus
    /// 0..extra_values (FuzzConfig::prefix_min_values/prefix_extra_values).
    pub unsafe fn ConfigurePrefix(this: *mut Self, min_values: i32, extra_values: i32) -> bool {
        let prefix = Self::Find(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Prefix".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        );
        !prefix.is_null()
            && ((**(prefix as *const *const Mutator_vtable)).SetInsertCounts)(prefix, min_values, extra_values)
    }

    /// Installs a selection strategy and initializes it with the mutators
    /// (weight names are validated here). Returns false with *error set.
    pub unsafe fn SetSelector(
        this: *mut Self,
        mut selector: unique_ptr_Selector_Mutator,
        error: *mut basic_string<i8>,
    ) -> bool {
        let _selector = rt::guard(&raw mut selector);
        let this_1 = selector.op_arrow();
        if !((**(this_1 as *const *const Selector_vtable<Mutator>)).Initialize)(
            this_1,
            &raw const (*this).candidates_,
            error,
        ) {
            return false;
        }
        unique_ptr_Selector_Mutator::__Cr_op_assign_T_19d95::<*mut Mutator>(
            &raw mut (*this).selector_,
            &raw mut selector,
        );
        true
    }

    pub unsafe fn Find(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> *mut Mutator {
        for m in rt::each(
            vector_unique_ptr_Mutator::begin_const(&raw const (*this).mutators_).__i_,
            vector_unique_ptr_Mutator::end_const(&raw const (*this).mutators_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1(
                name,
                <basic_string<i8>>::to_string_view(Component::name((*m).op_arrow() as *const Component)),
            ) {
                return (*m).get();
            }
        }
        std::ptr::null_mut::<Mutator>()
    }

    pub unsafe fn Names(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::new();
        let _names = rt::guard(ret);
        vector_string::__Cr_reserve_usize_4df19(ret, vector_unique_ptr_Mutator::size(&raw const (*this).mutators_));
        for m in rt::each(
            vector_unique_ptr_Mutator::begin_const(&raw const (*this).mutators_).__i_,
            vector_unique_ptr_Mutator::end_const(&raw const (*this).mutators_).__i_,
        ) {
            vector_string::__Cr_push_back_string_ref_ccded(ret, Component::name((*m).op_arrow() as *const Component));
        }
        core::mem::forget(_names);
    }

    /// Picks a mutator with the strategy. Mutators needing a partner are only
    /// eligible when `has_partner`.
    pub unsafe fn Pick(this: *const Self, rng: *mut Random, has_partner: bool) -> *mut Mutator {
        let index: usize = {
            rt::temp!(t_2, __Cr_function_8eaa9<*const Mutator>);
            let this_1 = (*this).selector_.op_arrow();
            ((**(this_1 as *const *const Selector_vtable<Mutator>)).Pick)(
                this_1,
                &raw const (*this).candidates_,
                rng,
                {
                    <__Cr_function_8eaa9<*const Mutator>>::__Cr_ctor_Lambda_void_Lambda_647_70cee(
                        t_2.p(),
                        MutatorSet_Pick_Lambda { has_partner },
                    );
                    t_2.live()
                },
            )
        };
        if index == kNoChoice {
            std::ptr::null_mut::<Mutator>()
        } else {
            *vector_Mutator_ptr::op_index_const(&raw const (*this).candidates_, index)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorSet_Pick_Lambda {
    pub has_partner: bool,
}

impl MutatorSet_Pick_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *const Mutator) -> bool {
        (*this).has_partner || !Mutator::needs_partner(m)
    }
}

// --- selection strategies for mutators -------------------------------------
//
// To add one: derive from Selector<Mutator>, then add a Register() line
// below. Parameters are declared in the Entry so that the configuration is
// validated before the fuzzer starts.

pub unsafe fn RegisterBuiltinSelectors_Mutator(registry: *mut SelectorRegistry<Mutator>) {
    {
        rt::temp!(t_1, SelectorRegistry_Entry<Mutator>);
        let v_2 = t_1.p();
        <basic_string<i8>>::ctor_string_view_0(
            &raw mut (*v_2).name,
            *WeightedSelector_kName.p(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_2).doc,
            c"one weighted random draw among the eligible mutators".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        WeightedSelector::<Mutator>::Specs(&raw mut (*v_2).params);
        let t_3 = RegisterBuiltinSelectors_Mutator_Lambda_2605 { _empty: 0 };
        (*v_2).factory = RegisterBuiltinSelectors_Mutator_Lambda_2605::to_fn(&raw const t_3);
        SelectorRegistry::<Mutator>::Register(registry, t_1.live());
    }
    SelectorRegistry::<Mutator>::SetDefault(registry, *WeightedSelector_kName.p());
    {
        rt::temp!(t_4, SelectorRegistry_Entry<Mutator>);
        let v_5 = t_4.p();
        <basic_string<i8>>::ctor_string_view_0(
            &raw mut (*v_5).name,
            *AdaptiveSelector_kName.p(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_5).doc,
            c"weighted draw whose weights follow each mutator's recent yield (new corpus programs per execution)"
                .as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        AdaptiveSelector::<Mutator>::Specs(&raw mut (*v_5).params);
        let t_6 = RegisterBuiltinSelectors_Mutator_Lambda_2621 { _empty: 0 };
        (*v_5).factory = RegisterBuiltinSelectors_Mutator_Lambda_2621::to_fn(&raw const t_6);
        SelectorRegistry::<Mutator>::Register(registry, t_4.live());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_Mutator_Lambda_2605 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_Mutator_Lambda_2605 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, error: *mut basic_string<i8>) -> unique_ptr_Selector_Mutator {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_Mutator> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_Mutator {
        let mut overrides = vector_pair_string_f64::new();
        let _overrides = rt::guard(&raw mut overrides);
        if !ReadWeightOverrides(params, &raw mut overrides, error) {
            return unique_ptr_Selector_Mutator::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // Names are checked against the mutators in
        // Initialize().
        unique_ptr_Selector_Mutator::__Cr_new_T_192_5224d::<WeightedSelector<Mutator>>(
            &mut rt::scoped(make_unique_e76b(c"mutator".as_ptr() as *const [i8; 8], &raw mut overrides)).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_Mutator_Lambda_2621 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_Mutator_Lambda_2621 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, error: *mut basic_string<i8>) -> unique_ptr_Selector_Mutator {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_Mutator> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_Mutator {
        let mut overrides = vector_pair_string_f64::new();
        let _overrides = rt::guard(&raw mut overrides);
        if !ReadWeightOverrides(params, &raw mut overrides, error) {
            return unique_ptr_Selector_Mutator::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut p = AdaptiveSelector::<Mutator>::ReadParams(params);
        if !AdaptiveSelector::<Mutator>::Validate(&raw const p, error) {
            return unique_ptr_Selector_Mutator::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_Selector_Mutator::__Cr_new_T_192_5224d::<AdaptiveSelector<Mutator>>(
            &mut rt::scoped(make_unique_46b6(c"mutator".as_ptr() as *const [i8; 8], &raw mut overrides, &raw mut p)).0,
        )
    }
}

impl MutatorSet {
    pub unsafe fn Components(ret: *mut vector_const_Component_ptr, this: *const Self) {
        *ret = vector_const_Component_ptr::new();
        let _components = rt::guard(ret);
        vector_const_Component_ptr::__Cr_reserve_usize_4df19(
            ret,
            vector_unique_ptr_Mutator::size(&raw const (*this).mutators_),
        );
        for m in rt::each(
            vector_unique_ptr_Mutator::begin_const(&raw const (*this).mutators_).__i_,
            vector_unique_ptr_Mutator::end_const(&raw const (*this).mutators_).__i_,
        ) {
            vector_const_Component_ptr::__Cr_push_back_T_780bf(ret, (*m).get() as *const Component);
        }
        core::mem::forget(_components);
    }
}

impl MutationContext {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).parent = shared_ptr::<
            crate::experimental::redline::core_::program::Program,
            *const crate::experimental::redline::core_::program::Program,
        >::__Cr_new_f978d();
        (*this).partner = shared_ptr::<
            crate::experimental::redline::core_::program::Program,
            *const crate::experimental::redline::core_::program::Program,
        >::__Cr_new_f978d();
        (*this).env = std::ptr::null::<Environment>();
        (*this).generators = std::ptr::null::<GeneratorSet>();
        <basic_string<i8>>::ctor(&raw mut (*this).detail);
        (*this).probes = vector_ExploreProbe::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        vector_ExploreProbe::__Cr_dtor_8e73c(&raw mut (*this).probes);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).detail);
        shared_ptr::<
            crate::experimental::redline::core_::program::Program,
            *const crate::experimental::redline::core_::program::Program,
        >::dtor(&raw mut (*this).partner);
        shared_ptr::<
            crate::experimental::redline::core_::program::Program,
            *const crate::experimental::redline::core_::program::Program,
        >::dtor(&raw mut (*this).parent);
    }
}

/// Applies `mutator` to a copy of `parent`'s tree. On success returns the
/// mutated tree; on failure returns nullptr. `rounds` sub-mutations are
/// attempted (at least one must succeed).
/// Applies `mutator` `rounds` times to a copy of `parent`'s tree. Returns the
/// mutated tree, or nullptr if no round changed anything. For runtime-assisted
/// mutators `probes` (if given) receives the inserted probes.
pub unsafe fn ApplyMutation(
    mutator: *mut Mutator,
    parent: *const crate::experimental::redline::core_::program::Program,
    partner: *const shared_ptr<
        crate::experimental::redline::core_::program::Program,
        *const crate::experimental::redline::core_::program::Program,
    >,
    rng: *mut Random,
    env: *const Environment,
    generators: *const GeneratorSet,
    mut rounds: i32,
    detail: *mut basic_string<i8>,
    probes: *mut vector_ExploreProbe,
) -> unique_ptr_Tree {
    let mut tree = crate::experimental::redline::core_::program::Program::CopyTree(parent);
    let _tree = rt::guard(&raw mut tree);
    rt::local!(builder, Builder);
    Builder::ctor(builder, tree.get(), rng);
    let _builder = rt::guard(builder);
    rt::local!(ctx, MutationContext);
    MutationContext::ctor(ctx);
    let _ctx = rt::guard(ctx);
    shared_ptr::<
        crate::experimental::redline::core_::program::Program,
        *const crate::experimental::redline::core_::program::Program,
    >::__Cr_op_assign_T_ad9e7(&raw mut (*ctx).partner, *partner);
    (*ctx).env = env;
    (*ctx).generators = generators;
    let mut applied: i32 = 0;
    rt::local!(all, basic_string<i8>);
    <basic_string<i8>>::ctor(all);
    let _all = rt::guard(all);
    // Runtime-assisted mutators instrument once; their probes are completed
    // by the worker.
    if ((**(mutator as *const *const Mutator_vtable)).runtime_assisted)(mutator) {
        rounds = 1;
    }
    for _ in 0..rounds {
        <basic_string<i8>>::clear(&raw mut (*ctx).detail);
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
            &raw mut (*Component::stats(mutator as *mut Component)).invocations.base,
            0,
        );
        if ((**(mutator as *const *const Mutator_vtable)).Mutate)(mutator, builder, ctx) {
            applied = applied.wrapping_add(1);
            if !<basic_string<i8>>::__Cr_empty_const_672c8(all) {
                <basic_string<i8>>::op_add_assign_i8_ptr(all, c"; ".as_ptr());
            }
            <basic_string<i8>>::op_add_assign_string_ref(all, &raw const (*ctx).detail);
        }
    }
    if applied == 0 {
        return unique_ptr_Tree::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
        &raw mut (*Component::stats(mutator as *mut Component)).produced.base,
        0,
    );
    if !detail.is_null() {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(detail, all);
    }
    if !probes.is_null() {
        vector_ExploreProbe::op_assign_vector_ExploreProbe_ref(probes, &raw mut (*ctx).probes);
    }
    unique_ptr_Tree::new(&raw mut tree)
}

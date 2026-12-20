// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/mutators.cc

use crate::experimental::redline::base::json_parser::{Construct, JsonValue};
use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::commands::selftest_selection::Call_2;
use crate::experimental::redline::commands::shell_command::Call;
use crate::experimental::redline::copies::lib::memory::{make_unique_0, make_unique_bool, make_unique_string};
use crate::experimental::redline::core_::{ast_builder, program};
use crate::experimental::redline::core_::adaptive_selector::{ADAPTIVE_SELECTOR_NAME, AdaptiveSelectorVtable};
use crate::experimental::redline::core_::ast_builder::{
    anchor, array, arrow, arrow_expr, await_, binary, block, bool_, call, call_method, class_method_expression, cond,
    counted_loop, expr_stmt, for_of, function, id, if_, labeled, let_, logical, make, method, num, object, prop,
    return_, seq, spread, str_, try_, unary,
};
use crate::experimental::redline::core_::builder::{
    Builder, BuilderContext, BuilderSlot, ExpressionRole, JsType, MemberSlot,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{BuiltinFunction, Environment};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    NO_CHOICE, SelectorRegistry, SelectorRegistryEntry, Selector_2, read_weight_overrides,
};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::core_::weighted_selector::{WEIGHTED_SELECTOR_NAME, WeightedSelectorVtable};
use crate::experimental::redline::corpus::corpus::RegisterBuiltinSelectors;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrowFunctionExpression, AssignOp, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BinaryExpression, BinaryOp, BlockStatement, BooleanLiteral, BreakStatement, CallExpression, ChainExpression,
    ClassBody, ClassDeclaration, ClassExpression, ContinueStatement, DebuggerStatement, EmptyStatement, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionData, FunctionDeclaration,
    FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement, LogicalExpression,
    MemberExpression, MetaProperty, MetaPropertyKind, MethodDefinition, MethodKind, NewExpression, Node, NodeKind,
    NumericLiteral, ObjectExpression, PrivateIdentifier, Program, Property, PropertyDefinition, PropertyKind,
    RegExpLiteral, ReturnStatement, SpreadElement, Statement, StringLiteral, Super, TemplateLiteral, UnaryExpression,
    UnaryOp, UpdateExpression, UpdateOp, VariableDeclaration, VariableKind, as_function_data, count_nodes,
    for_each_child, operator_text, operator_text_assign_op, operator_text_binary_op, operator_text_logical_op, walk,
};
use crate::experimental::redline::fast::printer::{PrintOptions, print_with_spans};
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis, rename_binding};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, note_generator_used};
use crate::experimental::redline::generators::values_generators::cannot_throw_value_generators;
use crate::experimental::redline::mutators::explore::ExploreMutator;
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator, MutatorSet, MutatorVtable};
use crate::experimental::redline::mutators::probing::ProbingMutator;
use crate::lib::string;
use crate::lib::algorithm::{find_ptr___wrap_iter_2, find_ptr___wrap_iter_4};
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::{abs_f64, isinf_f64};
use crate::lib::memory::{
    AllocatorStringViewBasicStringView, UniquePtrCallMutator, UniquePtrCombineMutator, UniquePtrDuplicateMutator,
    UniquePtrExploreMutator, UniquePtrExpressionMutator, UniquePtrInputMutator, UniquePtrInsertMutator,
    UniquePtrMutator, UniquePtrMutatorAdaptiveSelector, UniquePtrMutatorSelector, UniquePtrMutatorSet,
    UniquePtrMutatorWeightedSelector, UniquePtrOperationMutator, UniquePtrProbingMutator, UniquePtrRemoveMutator,
    UniquePtrReorderMutator, UniquePtrSpliceMutator, UniquePtrTree, UniquePtrWrapMutator, allocator, eq_x_const,
    make_unique, make_unique_2, make_unique_with_args_i8, make_unique_with_args_string_pair_vector_move, shared_ptr,
};
use crate::lib::string::{
    CharTraitsI8, add, add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string, basic_string,
    eq_str,
};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::swap_ref;
use crate::lib::vector::{
    VectorBinding, VectorBuilderSlotAllocator, VectorBuiltinFunction, VectorComponent, VectorExploreProbe,
    VectorExpressionPtrAllocator, VectorGeneratorPtrAllocator, VectorIdentifier, VectorMemberSlot,
    VectorMutatorPtrAllocator, VectorMutatorUniquePtrAllocator, VectorNodePtrAllocator, VectorNodeSpan,
    VectorStatementPtrAllocator, VectorStringAllocator, VectorStringPairAllocatorF64, VectorStringViewAllocator,
    VectorVariableAllocator, VectorVariablePtrAllocator,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapNode, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetBinding, FlatHashSetBinding_2, FlatHashSetNode, FlatHashSetPolicy, FlatHashSetPolicyStringView,
    FlatHashSetStringView,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapNode;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetConstIteratorStringView, RawHashSetIteratorNodePtrFlatHashMapPolicy, RawHashSetNode, ne, raw_hash_set,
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
    pub declared_labels: VectorStringViewAllocator,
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
            declared_labels: VectorStringViewAllocator::new(),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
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
        VectorStringViewAllocator::construct_copy(&raw mut (*this).declared_labels, &raw const (*p1).declared_labels);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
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
        VectorStringViewAllocator::assign_move(&raw mut (*this).declared_labels, &raw mut (*p1).declared_labels);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStringViewAllocator::destroy(&raw mut (*this).declared_labels); }
}

impl rt::Destroy for Requirements {
    #[inline(always)]
    unsafe fn destroy(this: *mut Requirements) { Requirements::destroy(this) }
}

pub unsafe fn is_legacy_octal(raw: basic_string_view<i8, CharTraitsI8>) -> bool {
    if raw.size() < 2 || *raw.index(0) as u8 != b'0' {
        return false;
    }
    *raw.index(1) >= b'0' as i8 && *raw.index(1) <= b'9' as i8
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequirementsAnalyzer {
    pub req: Requirements,
    pub labels: VectorStringViewAllocator,
}

impl RequirementsAnalyzer {
    #[inline]
    pub unsafe fn new() -> Self { Self { req: Requirements::new(), labels: VectorStringViewAllocator::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringViewAllocator::destroy(&raw mut (*this).labels);
        Requirements::destroy(&raw mut (*this).req);
    }

    #[inline]
    pub unsafe fn analyze(ret: *mut Requirements, this: *mut Self, root: *mut Node) {
        Requirements::assign_move(&raw mut (*this).req, &mut rt::scoped(Requirements::new()).0);
        if (*root).is::<{ VariableDeclaration::KIND as u8 }>() {
            let k = (*Node::cast::<VariableDeclaration>(root)).declaration_kind;
            (*this).req.has_lexical_declaration = !matches!(k, VariableKind::Var);
        } else if (*root).is::<{ ClassDeclaration::KIND as u8 }>() {
            (*this).req.has_lexical_declaration = true;
        }
        Self::visit(this, root, 0, 0, 0, 0);
        Requirements::construct_copy(ret, &raw const (*this).req);
    }

    #[inline]
    pub unsafe fn visit(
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
            NodeKind::ReturnStatement => {
                if fn_depth == 0 {
                    (*this).req.needs_function = true;
                }
            }
            NodeKind::AwaitExpression => {
                if fn_depth == 0 {
                    (*this).req.needs_async = true;
                }
            }
            NodeKind::YieldExpression => {
                if fn_depth == 0 {
                    (*this).req.needs_generator = true;
                }
            }
            NodeKind::ForOfStatement => {
                if (*Node::cast::<ForOfStatement>(node)).is_await && fn_depth == 0 {
                    (*this).req.needs_async = true;
                }
            }
            NodeKind::BreakStatement => {
                let label = (*Node::cast::<BreakStatement>(node)).label;
                if !label.is_null() {
                    if !Self::has_label(this, (*label).name) {
                        (*this).req.has_external_label = true;
                    }
                } else if loop_depth == 0 && switch_depth == 0 {
                    (*this).req.needs_break = true;
                }
                return;
            }
            NodeKind::ContinueStatement => {
                let label = (*Node::cast::<ContinueStatement>(node)).label;
                if !label.is_null() {
                    if !Self::has_label(this, (*label).name) {
                        (*this).req.has_external_label = true;
                    }
                } else if loop_depth == 0 {
                    (*this).req.needs_continue = true;
                }
                return;
            }
            NodeKind::WithStatement => {
                (*this).req.needs_sloppy = true;
            }
            NodeKind::UnaryExpression => {
                let u = Node::cast::<UnaryExpression>(node);
                if matches!((*u).op, UnaryOp::Delete) && (*(*u).argument).base.is::<{ Identifier::KIND as u8 }>() {
                    (*this).req.needs_sloppy = true;
                }
            }
            NodeKind::NumericLiteral => {
                if is_legacy_octal((*Node::cast::<NumericLiteral>(node)).raw) {
                    (*this).req.needs_sloppy = true;
                }
                return;
            }
            NodeKind::Identifier => {
                if eq(
                    (*Node::cast::<Identifier>(node)).name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"arguments".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                ) && this_fn_depth == 0
                {
                    (*this).req.needs_arguments = true;
                }
                return;
            }
            NodeKind::Super => {
                if this_fn_depth == 0 {
                    (*this).req.needs_super = true;
                }
                return;
            }
            NodeKind::MetaProperty => {
                if matches!((*Node::cast::<MetaProperty>(node)).meta_kind, MetaPropertyKind::NewTarget)
                    && this_fn_depth == 0
                {
                    (*this).req.needs_new_target = true;
                }
                return;
            }
            NodeKind::FunctionDeclaration | NodeKind::FunctionExpression | NodeKind::ArrowFunctionExpression => {
                let fn_ = as_function_data(node) as *const FunctionData;
                let mut next_this = this_fn_depth.wrapping_add(if (*fn_).is_arrow { 0 } else { 1 });
                rt::scoped!(
                    VectorStringViewAllocator,
                    saved = VectorStringViewAllocator::new_move(&raw mut (*this).labels)
                );
                VectorStringViewAllocator::clear(&raw mut (*this).labels);
                for_each_child::<RequirementsAnalyzerVisitClosure>(
                    node,
                    &mut RequirementsAnalyzerVisitClosure {
                        this_: this,
                        fn_depth: &raw mut fn_depth,
                        next_this: &raw mut next_this,
                    },
                );
                VectorStringViewAllocator::assign_move(&raw mut (*this).labels, &raw mut saved);
                return;
            }
            NodeKind::PropertyDefinition | NodeKind::StaticBlock => {
                rt::scoped!(
                    VectorStringViewAllocator,
                    saved = VectorStringViewAllocator::new_move(&raw mut (*this).labels)
                );
                VectorStringViewAllocator::clear(&raw mut (*this).labels);
                for_each_child::<RequirementsAnalyzerVisitClosure_2>(
                    node,
                    &mut RequirementsAnalyzerVisitClosure_2 {
                        this_: this,
                        fn_depth: &raw mut fn_depth,
                        this_fn_depth: &raw mut this_fn_depth,
                    },
                );
                VectorStringViewAllocator::assign_move(&raw mut (*this).labels, &raw mut saved);
                return;
            }
            NodeKind::LabeledStatement => {
                let l = Node::cast::<LabeledStatement>(node);
                if fn_depth == 0 {
                    VectorStringViewAllocator::push_back(&raw mut (*this).req.declared_labels, (*(*l).label).name);
                }
                VectorStringViewAllocator::push_back(&raw mut (*this).labels, (*(*l).label).name);
                Self::visit(this, (*l).body as *mut Node, fn_depth, this_fn_depth, loop_depth, switch_depth);
                VectorStringViewAllocator::pop_back(&raw mut (*this).labels);
                return;
            }
            NodeKind::WhileStatement
            | NodeKind::DoWhileStatement
            | NodeKind::ForStatement
            | NodeKind::ForInStatement => {
                for_each_child::<RequirementsAnalyzerVisitClosure_3>(
                    node,
                    &mut RequirementsAnalyzerVisitClosure_3 {
                        this_: this,
                        fn_depth: &raw mut fn_depth,
                        this_fn_depth: &raw mut this_fn_depth,
                        loop_depth: &raw mut loop_depth,
                        switch_depth: &raw mut switch_depth,
                    },
                );
                return;
            }
            NodeKind::SwitchStatement => {
                for_each_child::<RequirementsAnalyzerVisitClosure_4>(
                    node,
                    &mut RequirementsAnalyzerVisitClosure_4 {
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
        if (*node).is::<{ ForOfStatement::KIND as u8 }>() {
            for_each_child::<RequirementsAnalyzerVisitClosure_5>(
                node,
                &mut RequirementsAnalyzerVisitClosure_5 {
                    this_: this,
                    fn_depth: &raw mut fn_depth,
                    this_fn_depth: &raw mut this_fn_depth,
                    loop_depth: &raw mut loop_depth,
                    switch_depth: &raw mut switch_depth,
                },
            );
            return;
        }
        for_each_child::<RequirementsAnalyzerVisitClosure_6>(
            node,
            &mut RequirementsAnalyzerVisitClosure_6 {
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
pub struct RequirementsAnalyzerVisitClosure {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub next_this: *mut i32,
}

impl RequirementsAnalyzerVisitClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::visit(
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
pub struct RequirementsAnalyzerVisitClosure_2 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub this_fn_depth: *mut i32,
}

impl RequirementsAnalyzerVisitClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::visit(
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
pub struct RequirementsAnalyzerVisitClosure_3 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub this_fn_depth: *mut i32,
    pub loop_depth: *mut i32,
    pub switch_depth: *mut i32,
}

impl RequirementsAnalyzerVisitClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::visit(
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
pub struct RequirementsAnalyzerVisitClosure_4 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub this_fn_depth: *mut i32,
    pub loop_depth: *mut i32,
    pub switch_depth: *mut i32,
}

impl RequirementsAnalyzerVisitClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::visit(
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
pub struct RequirementsAnalyzerVisitClosure_5 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub this_fn_depth: *mut i32,
    pub loop_depth: *mut i32,
    pub switch_depth: *mut i32,
}

impl RequirementsAnalyzerVisitClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::visit(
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
pub struct RequirementsAnalyzerVisitClosure_6 {
    pub this_: *mut RequirementsAnalyzer,
    pub fn_depth: *mut i32,
    pub this_fn_depth: *mut i32,
    pub loop_depth: *mut i32,
    pub switch_depth: *mut i32,
}

impl RequirementsAnalyzerVisitClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        RequirementsAnalyzer::visit(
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
    pub unsafe fn has_label(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> bool {
        !eq_wrap_iter_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
            find_ptr___wrap_iter_4::<*const basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                VectorStringViewAllocator::begin_const(&raw const (*this).labels),
                VectorStringViewAllocator::end_const(&raw const (*this).labels),
                &raw const name,
            ),
            VectorStringViewAllocator::end_const(&raw const (*this).labels),
        )
    }
}

impl rt::Destroy for RequirementsAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut RequirementsAnalyzer) { RequirementsAnalyzer::destroy(this) }
}

impl Call for RequirementsAnalyzerVisitClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { RequirementsAnalyzerVisitClosure::call(this, child) }
}

impl Call for RequirementsAnalyzerVisitClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { RequirementsAnalyzerVisitClosure_2::call(this, child) }
}

impl Call for RequirementsAnalyzerVisitClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { RequirementsAnalyzerVisitClosure_3::call(this, child) }
}

impl Call for RequirementsAnalyzerVisitClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { RequirementsAnalyzerVisitClosure_4::call(this, child) }
}

impl Call for RequirementsAnalyzerVisitClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { RequirementsAnalyzerVisitClosure_5::call(this, child) }
}

impl Call for RequirementsAnalyzerVisitClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { RequirementsAnalyzerVisitClosure_6::call(this, child) }
}

pub unsafe fn analyze_requirements(ret: *mut Requirements, node: *mut Node) {
    rt::scoped!(RequirementsAnalyzer, analyzer = RequirementsAnalyzer::new());
    RequirementsAnalyzer::analyze(ret, &raw mut analyzer, node);
}

pub unsafe fn compatible(req: *const Requirements, ctx: *const BuilderContext) -> bool {
    if (*req).has_external_label {
        return false;
    }
    for label in rt::values(
        VectorStringViewAllocator::begin_const(&raw const (*req).declared_labels).__i,
        VectorStringViewAllocator::end_const(&raw const (*req).declared_labels).__i,
    ) {
        if !eq_wrap_iter_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
            find_ptr___wrap_iter_4::<*const basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                VectorStringViewAllocator::begin_const(&raw const (*ctx).labels),
                VectorStringViewAllocator::end_const(&raw const (*ctx).labels),
                &raw const label,
            ),
            VectorStringViewAllocator::end_const(&raw const (*ctx).labels),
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
    if (*req).needs_break && !BuilderContext::break_allowed(ctx) {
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
pub unsafe fn parallel_walk<F: Copy>(a: *mut Node, b: *mut Node, f: *mut SpliceMutatorSpliceClosure_6) {
    if a.is_null() || b.is_null() {
        return;
    }
    SpliceMutatorSpliceClosure_6::call(f, a, b);
    rt::scoped!(VectorNodePtrAllocator, ca = VectorNodePtrAllocator::new());
    rt::scoped!(VectorNodePtrAllocator, cb = VectorNodePtrAllocator::new());
    for_each_child::<ParallelWalkClosure<F>>(
        a,
        &mut ParallelWalkClosure::<F> { ca: &raw mut ca, _of: std::marker::PhantomData },
    );
    for_each_child::<ParallelWalkClosure_2<F>>(
        b,
        &mut ParallelWalkClosure_2::<F> { cb: &raw mut cb, _of: std::marker::PhantomData },
    );
    let mut i: usize = 0;
    while i < VectorNodePtrAllocator::size(&raw const ca) && i < VectorNodePtrAllocator::size(&raw const cb) {
        parallel_walk::<*mut SpliceMutatorSpliceClosure_6>(
            *VectorNodePtrAllocator::index(&raw mut ca, i),
            *VectorNodePtrAllocator::index(&raw mut cb, i),
            f,
        );
        i += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWalkClosure<F> {
    pub ca: *mut VectorNodePtrAllocator,
    pub _of: std::marker::PhantomData<F>,
}

impl<F: Copy> ParallelWalkClosure<F> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *mut Node) { VectorNodePtrAllocator::push_back((*this).ca, c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWalkClosure_2<F> {
    pub cb: *mut VectorNodePtrAllocator,
    pub _of: std::marker::PhantomData<F>,
}

impl<F: Copy> ParallelWalkClosure_2<F> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: *mut Node) { VectorNodePtrAllocator::push_back((*this).cb, c); }
}

impl<F: Copy> Call for ParallelWalkClosure<F> {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: *mut Node) { ParallelWalkClosure::<F>::call(this, c) }
}

impl<F: Copy> Call for ParallelWalkClosure_2<F> {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: *mut Node) { ParallelWalkClosure_2::<F>::call(this, c) }
}

pub unsafe fn is_lexical_declaration(s: *const Statement) -> bool {
    let v = Node::as_const::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(s as *const Node);
    if !v.is_null() {
        return !matches!((*v).declaration_kind, VariableKind::Var);
    }
    (*s).base.is::<{ ClassDeclaration::KIND as u8 }>()
}

pub unsafe fn is_directive(s: *const Statement) -> bool {
    let e = Node::as_const::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(s as *const Node);
    !e.is_null() && (*e).is_directive
}

/// True if `root` mentions a private name (`o.#p`, `#p in o`) without being
/// the class that declares it: moved anywhere else, such code is an early
/// error ("Private field must be declared in an enclosing class").
pub unsafe fn uses_private_name_of_enclosing_class(root: *mut Node) -> bool {
    if Node::is_class(root) {
        return false;
    }
    let mut found = false;
    walk::<UsesPrivateNameOfEnclosingClassClosure, UsesPrivateNameOfEnclosingClassClosure>(
        root,
        &mut UsesPrivateNameOfEnclosingClassClosure { found: &raw mut found },
    );
    found
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsesPrivateNameOfEnclosingClassClosure {
    pub found: *mut bool,
}

impl UsesPrivateNameOfEnclosingClassClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        if *(*this).found || Node::is_class(n) {
            // a nested class declares its own names
            return false;
        }
        if (*n).is::<{ PrivateIdentifier::KIND as u8 }>() {
            *(*this).found = true;
        }
        true
    }
}

impl Call_2 for UsesPrivateNameOfEnclosingClassClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { UsesPrivateNameOfEnclosingClassClosure::call(this, n) }
}

/// True if `root` contains a reference to one of `bindings`.
pub unsafe fn uses(b: *mut Builder, root: *mut Node, bindings: *const VectorBinding) -> bool {
    if VectorBinding::empty(bindings) {
        return false;
    }
    rt::object!(
        FlatHashSetBinding,
        set = FlatHashSetBinding::construct_2::<
            __wrap_iter<*const *mut Binding>,
            HashEqHash<*const Binding>,
            HashEqEq<*const Binding>,
            allocator<*const Binding>,
            true,
        >(
            VectorBinding::begin_const(bindings),
            VectorBinding::end_const(bindings),
            0,
            rt::zeroed!(HashEqHash<*const Binding>),
            rt::zeroed!(HashEqEq<*const Binding>),
            rt::zeroed!(allocator<*const Binding>)
        )
    );
    let mut found = false;
    walk::<UsesClosure, UsesClosure>(root, &mut UsesClosure { found: &raw mut found, b, set });
    found
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsesClosure {
    pub found: *mut bool,
    pub b: *mut Builder,
    pub set: *mut FlatHashSetBinding,
}

impl UsesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        if *(*this).found {
            return false;
        }
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(n);
        if !id.is_null()
            && ScopeAnalysis::is_reference(Builder::scopes((*this).b), id)
            && raw_hash_set::<FlatHashSetPolicy<*const Binding>>::count::<
                *mut Binding,
                (),
                (),
                HashEqHash<*const Binding>,
            >(
                (*this).set as *const raw_hash_set<FlatHashSetPolicy<*const Binding>>,
                &ScopeAnalysis::binding_of(Builder::scopes((*this).b), id),
            ) != 0
        {
            *(*this).found = true;
        }
        !*(*this).found
    }
}

impl Call_2 for UsesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { UsesClosure::call(this, n) }
}

/// Builds a generation context at a statement slot.
pub unsafe fn context_for_slot(
    ret: *mut GenContext,
    b: *mut Builder,
    slot: *const BuilderSlot,
    ctx: *mut MutationContext,
) {
    GenContext::construct(ret, b, (*ctx).generators, (*ctx).env);
    let _gen = rt::guard(ret);
    (*ret).slot = *slot;
    {
        rt::temp!(t, BuilderContext);
        Builder::context_at_slot(t.p(), b, slot);
        BuilderContext::assign_move(&raw mut (*ret).syntax, t.live());
    }
    {
        rt::temp!(t, VectorVariableAllocator);
        Builder::visible_at_slot(t.p(), b, slot);
        VectorVariableAllocator::assign_move(&raw mut (*ret).visible, t.live());
    }
    core::mem::forget(_gen);
}

/// Builds a generation context at an arbitrary node.
pub unsafe fn context_for_node(ret: *mut GenContext, b: *mut Builder, node: *mut Node, ctx: *mut MutationContext) {
    GenContext::construct(ret, b, (*ctx).generators, (*ctx).env);
    let _gen = rt::guard(ret);
    let enclosing = Builder::enclosing_statement(b, node);
    if !enclosing.is_null() {
        (*ret).slot = Builder::slot_of(b, enclosing);
    }
    {
        rt::temp!(t, BuilderContext);
        Builder::context_at(t.p(), b, node);
        BuilderContext::assign_move(&raw mut (*ret).syntax, t.live());
    }
    {
        rt::temp!(t, VectorVariableAllocator);
        Builder::visible_at(t.p(), b, node);
        VectorVariableAllocator::assign_move(&raw mut (*ret).visible, t.live());
    }
    core::mem::forget(_gen);
}

pub unsafe fn replace_anchored(b: *mut Builder, old_node: *mut Node, new_node: *mut Node) -> *mut Node {
    if (*old_node).start >= 0 {
        anchor(new_node, (*old_node).start);
    }
    if Builder::replace(b, old_node, new_node) { new_node } else { std::ptr::null_mut::<Node>() }
}

pub unsafe fn describe(ret: *mut basic_string<i8>, node: *mut Node) {
    print_with_spans(
        ret,
        node,
        &PrintOptions { pretty: true, node_ids: false },
        std::ptr::null_mut::<VectorNodeSpan>(),
    );
    let _s = rt::guard(ret);
    if <basic_string<i8>>::size(ret) > 60 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    <basic_string<i8>>::substr(t.p(), ret, 0, 57);
                    t.live()
                },
                c"...".as_ptr(),
            );
            <basic_string<i8>>::assign_move(ret, t_2.live());
        }
    }
    for c in rt::each(<basic_string<i8>>::begin(ret).__i, <basic_string<i8>>::end(ret).__i) {
        if *c as u8 == b'\n' {
            *c = b' ' as i8;
        }
    }
    core::mem::forget(_s);
}

// --- Operation mutator
// --------------------------------------------------------------

pub static OPERATION_EMPTY_STRING_CANDIDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_empty_string_candidate_chance() {
    Tunable::construct(
        OPERATION_EMPTY_STRING_CANDIDATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Operation.empty_string_candidate_chance".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an empty string literal is kept as an Operation candidate".as_ptr(),
            __size: 74,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OPERATION_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_max_attempts() {
    Tunable::construct(
        OPERATION_MAX_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Operation.max_attempts".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"candidate nodes the Operation mutator tries before giving up".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OPERATION_BINARY_OP_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_binary_op_attempts() {
    Tunable::construct(
        OPERATION_BINARY_OP_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Operation.binary_op_attempts".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"draws to find a binary operator different from the current one".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OPERATION_PLAIN_ASSIGN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_plain_assign_chance() {
    Tunable::construct(
        OPERATION_PLAIN_ASSIGN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Operation.plain_assign_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a mutated assignment operator becomes plain `=` rather than a compound one"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OPERATION_RANDOM_NUMBER_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_random_number_max() {
    Tunable::construct(
        OPERATION_RANDOM_NUMBER_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Operation.random_number_max".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        1e02,
        1.0,
        1024.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"upper bound of the uniform random replacement for a numeric literal (0..max)".as_ptr(),
            __size: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OPERATION_PROPERTY_NAME_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_property_name_attempts() {
    Tunable::construct(
        OPERATION_PROPERTY_NAME_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Operation.property_name_attempts".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"draws to find a property name different from the current one".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OPERATION_CHAR_EDIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_char_edit_chance() {
    Tunable::construct(OPERATION_CHAR_EDIT_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"mutators.Operation.char_edit_chance".as_ptr(), __size: 35, _of: std::marker::PhantomData }, 0.4, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a string literal gets a one-character edit (add, remove or replace) rather than a new value".as_ptr(), __size: 108, _of: std::marker::PhantomData });
}

/// The regular expression flags that do not change the syntax of the
/// pattern. The `u` and `v` flags do, so the mutator never toggles them.
pub static SYNTAX_NEUTRAL_REGEXP_FLAGS: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"dgimsy".as_ptr(),
        __size: 6,
        _of: std::marker::PhantomData,
    });

/// A printable ASCII character for a one-character string edit.
pub unsafe fn random_string_char(r: *mut Random) -> i8 { *(*RANDOM_STRING_CHAR_CHARS.p()).index(Random::index(r, 48)) }

pub static RANDOM_STRING_CHAR_CHARS: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"abcxyzABCXYZ0189 _-.,:/\\'\"`$#@!?%&*+=<>()[]{}|~^".as_ptr(),
        __size: 48,
        _of: std::marker::PhantomData,
    });

/// True if `pos` is not inside a multi-byte WTF-8 sequence of `s`.
pub unsafe fn is_char_boundary(s: *const basic_string<i8>, pos: usize) -> bool {
    pos >= <basic_string<i8>>::size(s) || (*<basic_string<i8>>::index(s, pos) as u8 & 0xC0) != 0x80
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationMutator {
    pub base: Mutator,
}

impl OperationMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    /// Fuzzilli: OperationMutator, weight 1, up to 7 simultaneous.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Operation".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::construct(
                this as *mut Mutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"changes an operator, literal value or property name in place".as_ptr(),
                    __size: 60,
                    _of: std::marker::PhantomData,
                },
                1.0,
                false,
                7,
            );
        }
        (*this).base.base.vptr = &raw const OPERATION_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(candidates, VectorNodePtrAllocator);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<OperationMutatorMutateClosure>(
                t.p(),
                OperationMutatorMutateClosure { r },
            );
            Builder::collect(candidates, b, t.live());
        }
        let _candidates = rt::guard(candidates);
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(OPERATION_MAX_ATTEMPTS.p()) && !VectorNodePtrAllocator::empty(candidates) {
            let node =
                *VectorNodePtrAllocator::index(candidates, Random::index(r, VectorNodePtrAllocator::size(candidates)));
            if Self::mutate_node(this, b, node, ctx) {
                return true;
            }
            attempt += 1;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationMutatorMutateClosure {
    pub r: *mut Random,
}

impl OperationMutatorMutateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        match (*n).kind {
            NodeKind::BinaryExpression
            | NodeKind::LogicalExpression
            | NodeKind::UnaryExpression
            | NodeKind::UpdateExpression
            | NodeKind::AssignmentExpression
            | NodeKind::NumericLiteral
            | NodeKind::BooleanLiteral
            | NodeKind::MemberExpression
            | NodeKind::RegExpLiteral
            | NodeKind::IfStatement => true,
            NodeKind::StringLiteral => {
                !<basic_string<i8>>::empty(&raw const (*Node::cast::<StringLiteral>(n)).value)
                    || Random::chance((*this).r, Tunable::call(OPERATION_EMPTY_STRING_CANDIDATE_CHANCE.p()))
            }
            _ => false,
        }
    }
}

impl OperationMutator {
    #[inline]
    pub unsafe fn mutate_node(this: *mut Self, b: *mut Builder, node: *mut Node, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        let t = Builder::tree(b);
        match (*node).kind {
            NodeKind::BinaryExpression => {
                let e = Node::cast::<BinaryExpression>(node);
                if (*(*e).left).base.is::<{ PrivateIdentifier::KIND as u8 }>() {
                    return false;
                }
                let mut op = (*e).op;
                let mut i: i32 = 0;
                while i < Tunable::as_int(OPERATION_BINARY_OP_ATTEMPTS.p()) && op == (*e).op {
                    op = CodeGen::random_binary_op(r);
                    i += 1;
                }
                if matches!(op, BinaryOp::Exp)
                    && ((*(*e).left).base.is::<{ UnaryExpression::KIND as u8 }>()
                        || (*(*e).left).base.is::<{ AwaitExpression::KIND as u8 }>())
                {
                    return false;
                }
                {
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    add_move_str(
                        t_5.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t_4.p(),
                                                c"binary ".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_4.live()
                                        },
                                        operator_text_binary_op((*e).op),
                                    );
                                    t_3.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_2.live()
                        },
                        operator_text_binary_op(op),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*e).op = op;
                true
            }
            NodeKind::LogicalExpression => {
                let e = Node::cast::<LogicalExpression>(node);
                let mut op = (*e).op;
                while op == (*e).op {
                    op = CodeGen::random_logical_op(r);
                }
                // `a ?? b || c` without parentheses is an error; the printer adds
                // them when precedences mix, so this is safe.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    add_move_str(
                        t_5.p(),
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t_2.p(),
                                                c"logical ".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        },
                                        operator_text_logical_op((*e).op),
                                    );
                                    t_3.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_4.live()
                        },
                        operator_text_logical_op(op),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*e).op = op;
                true
            }
            NodeKind::UnaryExpression => {
                let e = Node::cast::<UnaryExpression>(node);
                if matches!((*e).op, UnaryOp::Delete) {
                    return false;
                }
                let mut op = (*e).op;
                while op == (*e).op {
                    op = CodeGen::random_unary_op(r);
                }
                let parent = Builder::parent_of(b, node);
                if !parent.is_null()
                    && (*parent).is::<{ BinaryExpression::KIND as u8 }>()
                    && matches!((*Node::cast::<BinaryExpression>(parent)).op, BinaryOp::Exp)
                    && (*Node::cast::<BinaryExpression>(parent)).left as *mut Node == node
                {
                    // `-x ** 2`
                    return false;
                }
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    add_move_str(
                        t_5.p(),
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t_2.p(),
                                                c"unary ".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        },
                                        operator_text((*e).op),
                                    );
                                    t_3.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_4.live()
                        },
                        operator_text(op),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*e).op = op;
                true
            }
            NodeKind::UpdateExpression => {
                let e = Node::cast::<UpdateExpression>(node);
                if Random::coin(r) {
                    (*e).op =
                        if matches!((*e).op, UpdateOp::Increment) { UpdateOp::Decrement } else { UpdateOp::Increment };
                    <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"update operator flipped".as_ptr());
                } else {
                    (*e).prefix = !(*e).prefix;
                    <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"update prefix flipped".as_ptr());
                }
                true
            }
            NodeKind::AssignmentExpression => {
                let e = Node::cast::<AssignmentExpression>(node);
                if !(*(*e).left).base.is::<{ Identifier::KIND as u8 }>()
                    && !(*(*e).left).base.is::<{ MemberExpression::KIND as u8 }>()
                {
                    return false;
                }
                let mut op: AssignOp = if Random::chance(r, Tunable::call(OPERATION_PLAIN_ASSIGN_CHANCE.p())) {
                    AssignOp::Assign
                } else {
                    CodeGen::random_compound_assign_op(r)
                };
                if op == (*e).op {
                    return false;
                }
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    add_move_str(
                        t_5.p(),
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t_2.p(),
                                                c"assignment ".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        },
                                        operator_text_assign_op((*e).op),
                                    );
                                    t_3.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_4.live()
                        },
                        operator_text_assign_op(op),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*e).op = op;
                true
            }
            NodeKind::NumericLiteral => {
                let n = Node::cast::<NumericLiteral>(node);
                let old = (*n).value;
                let mut v: f64 = match Random::index(r, 8) {
                    0 => old + 1.0,
                    1 => old - 1.0,
                    2 => -old,
                    3 => old * 2.0,
                    4 => *Random::pick::<f64>(r, Environment::numbers((*ctx).env)),
                    5 => Random::range(r, 0, Tunable::as_int(OPERATION_RANDOM_NUMBER_MAX.p()) as isize) as f64,
                    6 => old / 2.0,
                    _ => (Random::next(r) >> 32) as f64,
                }; // Assigned on every path of the switch below.
                if v == old {
                    return false;
                }
                // Negative numbers as object keys or member names are not literals.
                let parent = Builder::parent_of(b, node);
                let is_key = !parent.is_null()
                    && (((*parent).is::<{ Property::KIND as u8 }>()
                        && (*Node::cast::<Property>(parent)).key as *mut Node == node
                        && !(*Node::cast::<Property>(parent)).computed)
                        || ((*parent).is::<{ MethodDefinition::KIND as u8 }>()
                            && (*Node::cast::<MethodDefinition>(parent)).key as *mut Node == node
                            && !(*Node::cast::<MethodDefinition>(parent)).computed)
                        || ((*parent).is::<{ PropertyDefinition::KIND as u8 }>()
                            && (*Node::cast::<PropertyDefinition>(parent)).key as *mut Node == node
                            && !(*Node::cast::<PropertyDefinition>(parent)).computed));
                if is_key && (v < 0.0 || v != v || isinf_f64(v)) {
                    v = abs_f64(if v == v { v } else { 1.0 });
                }
                if is_key && isinf_f64(v) {
                    v = 1.0;
                }
                (*n).value = v;
                (*n).raw = basic_string_view::<i8, CharTraitsI8>::new();
                {
                    rt::temp!(t_2, basic_string<i8>);
                    string_printf(t_2.p(), c"number %g -> %g".as_ptr(), rt::va!(old, v));
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_2.live());
                }
                true
            }
            NodeKind::BooleanLiteral => {
                let lit = Node::cast::<BooleanLiteral>(node);
                (*lit).value = !(*lit).value;
                <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"boolean flipped".as_ptr());
                true
            }
            NodeKind::StringLiteral => {
                let s = Node::cast::<StringLiteral>(node);
                let parent = Builder::parent_of(b, node);
                if !parent.is_null()
                    && (*parent).is::<{ ExpressionStatement::KIND as u8 }>()
                    && (*Node::cast::<ExpressionStatement>(parent)).is_directive
                {
                    return false;
                }
                if !parent.is_null() && (*parent).is::<{ ImportExpression::KIND as u8 }>() {
                    return false;
                }
                rt::object!(basic_string<i8>, old = <basic_string<i8>>::construct_copy(&raw const (*s).value));
                rt::object!(basic_string<i8>, v = <basic_string<i8>>::construct());
                if Random::chance(r, Tunable::call(OPERATION_CHAR_EDIT_CHANCE.p())) {
                    // One character added, removed or replaced (Fuzzilli's
                    // OperationMutator edits strings the same way).
                    <basic_string<i8>>::assign_str_str_2(v, old);
                    let pos = Random::index(r, <basic_string<i8>>::size(old).wrapping_add(1));
                    let action: usize = if <basic_string<i8>>::empty(old) { 0 } else { Random::index(r, 3) };
                    if !is_char_boundary(old, pos) {
                        return false;
                    }
                    if action == 0 {
                        <basic_string<i8>>::insert_usize(v, pos, 1, random_string_char(r));
                    } else if pos >= <basic_string<i8>>::size(old)
                        || *<basic_string<i8>>::index_mut(old, pos) as u8 >= 0x80
                    {
                        // Only ASCII characters are removed or replaced.
                        return false;
                    } else if action == 1 {
                        <basic_string<i8>>::erase_usize(v, pos, 1);
                    } else {
                        *<basic_string<i8>>::index_mut(v, pos) = random_string_char(r);
                    }
                } else {
                    match Random::index(r, 5) {
                        0 => {
                            let t_2: allocator<i8> = rt::zeroed!(allocator<i8>);
                            rt::temp!(t_3, basic_string<i8>);
                            <basic_string<i8>>::assign_move(v, {
                                let p = Random::pick::<basic_string_view<i8, CharTraitsI8>>(
                                    r,
                                    Environment::strings((*ctx).env),
                                );
                                <basic_string<i8>>::construct_with_t(t_3.p(), *p, t_2);
                                t_3.live()
                            });
                        }
                        1 => {
                            let t_2: allocator<i8> = rt::zeroed!(allocator<i8>);
                            rt::temp!(t_3, basic_string<i8>);
                            <basic_string<i8>>::assign_move(v, {
                                let p = Random::pick::<basic_string_view<i8, CharTraitsI8>>(
                                    r,
                                    Environment::property_names((*ctx).env),
                                );
                                <basic_string<i8>>::construct_with_t(t_3.p(), *p, t_2);
                                t_3.live()
                            });
                        }
                        2 => {
                            rt::temp!(t_2, basic_string<i8>);
                            <basic_string<i8>>::assign_move(v, {
                                add(t_2.p(), old, old);
                                t_2.live()
                            });
                        }
                        3 => {
                            rt::temp!(t_2, basic_string<i8>);
                            <basic_string<i8>>::assign_move(v, {
                                <basic_string<i8>>::substr(t_2.p(), old, 0, <basic_string<i8>>::size(old) / 2);
                                t_2.live()
                            });
                        }
                        _ => {
                            rt::temp!(t_2, basic_string<i8>);
                            <basic_string<i8>>::assign_move(v, {
                                add_str_string(t_2.p(), old, c"x".as_ptr());
                                t_2.live()
                            });
                        }
                    }
                }
                if string::eq(v, old) {
                    return false;
                }
                <basic_string<i8>>::assign_str_str_2(&raw mut (*s).value, v);
                (*s).raw = basic_string_view::<i8, CharTraitsI8>::new();
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    add_move_str(
                        t_9.p(),
                        {
                            add_move_move(
                                t_8.p(),
                                {
                                    add_move_str(
                                        t_5.p(),
                                        {
                                            add_str_move(t_4.p(), c"string \"".as_ptr(), {
                                                if <basic_string<i8>>::size(old) > 20 {
                                                    add_move_str(
                                                        t_3.p(),
                                                        {
                                                            <basic_string<i8>>::substr(t_2.p(), old, 0, 20);
                                                            t_2.live()
                                                        },
                                                        c"...".as_ptr(),
                                                    );
                                                } else {
                                                    <basic_string<i8>>::construct_copy(t_3.p(), old);
                                                }
                                                t_3.live()
                                            });
                                            t_4.live()
                                        },
                                        c"\" -> \"".as_ptr(),
                                    );
                                    t_5.live()
                                },
                                {
                                    if <basic_string<i8>>::size(v) > 20 {
                                        add_move_str(
                                            t_7.p(),
                                            {
                                                <basic_string<i8>>::substr(t_6.p(), v, 0, 20);
                                                t_6.live()
                                            },
                                            c"...".as_ptr(),
                                        );
                                    } else {
                                        <basic_string<i8>>::construct_copy(t_7.p(), v);
                                    }
                                    t_7.live()
                                },
                            );
                            t_8.live()
                        },
                        c"\"".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_9.live());
                }
                true
            }
            NodeKind::MemberExpression => {
                let m = Node::cast::<MemberExpression>(node);
                if (*m).computed
                    || !(*(*m).property).base.is::<{ Identifier::KIND as u8 }>()
                    || (*(*m).object).base.is::<{ Super::KIND as u8 }>()
                {
                    return false;
                }
                let old = (*Node::cast::<Identifier>((*m).property as *mut Node)).name;
                let mut name = old;
                // Type-directed names when the object is a known variable.
                let type_ = Builder::guess_type((*m).object);
                let bt = Environment::for_type((*ctx).env, type_);
                let mut i: i32 = 0;
                while i < Tunable::as_int(OPERATION_PROPERTY_NAME_ATTEMPTS.p()) && eq(name, old) {
                    if !bt.is_null() && Random::coin(r) {
                        if !VectorBuiltinFunction::empty(&raw const (*bt).methods) && Random::coin(r) {
                            name = (*Random::pick::<BuiltinFunction>(r, &raw const (*bt).methods)).name;
                        } else if !VectorStringViewAllocator::empty(&raw const (*bt).properties) {
                            name = *Random::pick::<basic_string_view<i8, CharTraitsI8>>(r, &raw const (*bt).properties);
                        }
                    } else {
                        name = *Random::pick::<basic_string_view<i8, CharTraitsI8>>(
                            r,
                            Environment::property_names((*ctx).env),
                        );
                    }
                    if !is_identifier_name(name) {
                        name = old;
                    }
                    i += 1;
                }
                if eq(name, old) {
                    return false;
                }
                (*m).property = id(t, name) as *mut Expression;
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    add_move_move(
                        t_6.p(),
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_str_move(t_3.p(), c"property .".as_ptr(), {
                                        <basic_string<i8>>::construct_with_t(t_2.p(), old, rt::zeroed!(allocator<i8>));
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                c" -> .".as_ptr(),
                            );
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_t(t_5.p(), name, rt::zeroed!(allocator<i8>));
                            t_5.live()
                        },
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_6.live());
                }
                true
            }
            NodeKind::RegExpLiteral => {
                // Toggles one flag that does not change the pattern syntax.
                let re = Node::cast::<RegExpLiteral>(node);
                let flag = *(*SYNTAX_NEUTRAL_REGEXP_FLAGS.p()).index(Random::index(r, 6));
                rt::object!(
                    basic_string<i8>,
                    flags = <basic_string<i8>>::construct_with_t((*re).regexp_flags, rt::zeroed!(allocator<i8>))
                );
                let at = <basic_string<i8>>::find_2(flags, flag, 0);
                if at == usize::MAX {
                    <basic_string<i8>>::push_back(flags, flag);
                } else {
                    <basic_string<i8>>::erase_usize(flags, at, 1);
                }
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    add_move(
                        t_5.p(),
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_str_move(t_3.p(), c"regexp flags /".as_ptr(), {
                                        <basic_string<i8>>::construct_with_t(
                                            t_2.p(),
                                            (*re).regexp_flags,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                c" -> /".as_ptr(),
                            );
                            t_4.live()
                        },
                        flags,
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*re).regexp_flags = Tree::intern(t, <basic_string<i8>>::to_string_view(flags));
                true
            }
            NodeKind::IfStatement => {
                // Inverts the condition (Fuzzilli: BeginIf.inverted), or removes an
                // inversion.
                let s = Node::cast::<IfStatement>(node);
                if (*(*s).test).base.is::<{ UnaryExpression::KIND as u8 }>()
                    && matches!((*Node::cast::<UnaryExpression>((*s).test as *mut Node)).op, UnaryOp::Not)
                {
                    (*s).test = (*Node::cast::<UnaryExpression>((*s).test as *mut Node)).argument;
                    <basic_string<i8>>::assign_str_2(
                        &raw mut (*ctx).detail,
                        c"if condition: inversion removed".as_ptr(),
                    );
                } else {
                    (*s).test = unary(t, UnaryOp::Not, (*s).test) as *mut Expression;
                    <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"if condition inverted".as_ptr());
                }
                Builder::invalidate(b);
                true
            }
            _ => false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationMutatorVtable {
    pub destroy: unsafe fn(*mut OperationMutator),
    pub delete: unsafe fn(*mut OperationMutator),
    pub description: unsafe fn(*const OperationMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut OperationMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const OperationMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut OperationMutator, i32, i32) -> bool,
}

pub static OPERATION_MUTATOR_VTABLE: rt::Const<(rt::VTable<OperationMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OperationMutatorVtable {
        destroy: OperationMutator::destroy,
        delete: |p0| unsafe {
            OperationMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: OperationMutator::mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl Construct for OperationMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { OperationMutator::construct(this) }
}

impl minimize_command::Call<*mut Node, bool, 0, (), 0> for OperationMutatorMutateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { OperationMutatorMutateClosure::call(this, n) }
}

// --- Input mutator
// -------------------------------------------------------------------

pub static INPUT_SKIP_UNDEFINED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_skip_undefined_chance() {
    Tunable::construct(
        INPUT_SKIP_UNDEFINED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Input.skip_undefined_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a reference to `undefined` is skipped as an Input candidate".as_ptr(),
            __size: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static INPUT_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_max_attempts() {
    Tunable::construct(
        INPUT_MAX_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Input.max_attempts".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"identifier references the Input mutator tries before giving up".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static INPUT_TYPE_MISMATCH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_type_mismatch_chance() {
    Tunable::construct(
        INPUT_TYPE_MISMATCH_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Input.type_mismatch_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a visible variable of a different type is an acceptable replacement".as_ptr(),
            __size: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub static INPUT_LITERAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_literal_chance() {
    Tunable::construct(
        INPUT_LITERAL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Input.literal_chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a value reference is replaced by a literal rather than another variable"
                .as_ptr(),
            __size: 88,
            _of: std::marker::PhantomData,
        },
    );
}

pub static INPUT_SUBTYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_subtype_chance() {
    Tunable::construct(INPUT_SUBTYPE_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"mutators.Input.subtype_chance".as_ptr(), __size: 29, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a visible variable of an object subtype (an array, a map, a function and others) is an acceptable replacement for an object".as_ptr(), __size: 140, _of: std::marker::PhantomData });
}

/// Types whose values are objects with a more specific behavior. A variable
/// of such a type can replace a plain object. Fuzzilli's InputMutator
/// (aware) uses subtypes the same way.
pub unsafe fn is_object_subtype(type_: JsType) -> bool {
    match type_ {
        JsType::Array
        | JsType::Function
        | JsType::Class
        | JsType::RegExp
        | JsType::Map
        | JsType::Set
        | JsType::Promise
        | JsType::TypedArray
        | JsType::ArrayBuffer
        | JsType::Date
        | JsType::Error
        | JsType::DataView
        | JsType::SharedArrayBuffer
        | JsType::WeakMap
        | JsType::WeakSet
        | JsType::WeakRef
        | JsType::FinalizationRegistry
        | JsType::Iterator
        | JsType::DisposableStack
        | JsType::AsyncDisposableStack
        | JsType::TemporalInstant
        | JsType::TemporalDuration
        | JsType::TemporalPlainDate
        | JsType::TemporalPlainTime
        | JsType::TemporalPlainDateTime
        | JsType::TemporalPlainYearMonth
        | JsType::TemporalPlainMonthDay
        | JsType::TemporalZonedDateTime
        | JsType::IntlLocale => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputMutator {
    pub base: Mutator,
}

impl InputMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    /// Fuzzilli: InputMutator (loose 2 + aware 1), up to 7 simultaneous.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Input".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::construct(
                this as *mut Mutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"replaces a variable reference by another visible variable".as_ptr(),
                    __size: 57,
                    _of: std::marker::PhantomData,
                },
                3.0,
                false,
                7,
            );
        }
        (*this).base.base.vptr = &raw const INPUT_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        let scopes = Builder::scopes(b);
        rt::local!(candidates, VectorNodePtrAllocator);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<InputMutatorMutateClosure>(
                t.p(),
                InputMutatorMutateClosure { scopes, r, b },
            );
            Builder::collect(candidates, b, t.live());
        }
        let _candidates = rt::guard(candidates);
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(INPUT_MAX_ATTEMPTS.p()) && !VectorNodePtrAllocator::empty(candidates) {
            'next: {
                let id = Node::cast::<Identifier>(*VectorNodePtrAllocator::index(
                    candidates,
                    Random::index(r, VectorNodePtrAllocator::size(candidates)),
                ));
                let role = Builder::role_of(b, &raw mut (*id).base.base);
                rt::object!(VectorVariableAllocator, visible = Builder::visible_at(b, &raw mut (*id).base.base));
                let binding = ScopeAnalysis::binding_of(scopes, id);
                let type_: JsType =
                    if !binding.is_null() { Builder::guess_type_binding(b, binding) } else { JsType::Unknown };
                rt::scoped!(VectorVariablePtrAllocator, options = VectorVariablePtrAllocator::new());
                for v in
                    rt::each(VectorVariableAllocator::begin(visible).__i, VectorVariableAllocator::end(visible).__i)
                {
                    if eq((*v).name, (*id).name) {
                        continue;
                    }
                    if {
                        rt::temp!(t, BuilderContext);
                        eq(
                            (*v).name,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"arguments".as_ptr(),
                                __size: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) && !(*{
                            Builder::context_at(t.p(), b, &raw mut (*id).base.base);
                            t.live()
                        })
                        .has_arguments
                    } {
                        continue;
                    }
                    if matches!(role, ExpressionRole::Target)
                        && ((*v).is_constant
                            || eq(
                                (*v).name,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"arguments".as_ptr(),
                                    __size: 9,
                                    _of: std::marker::PhantomData,
                                },
                            ))
                    {
                        continue;
                    }
                    if matches!(type_, JsType::Unknown)
                        || (*v).type_ == type_
                        || matches!((*v).type_, JsType::Unknown)
                        || (matches!(type_, JsType::Object)
                            && is_object_subtype((*v).type_)
                            && Random::chance(r, Tunable::call(INPUT_SUBTYPE_CHANCE.p())))
                        || Random::chance(r, Tunable::call(INPUT_TYPE_MISMATCH_CHANCE.p()))
                    {
                        VectorVariablePtrAllocator::push_back_move_move(&raw mut options, v);
                    }
                }
                if matches!(role, ExpressionRole::Value) && Random::chance(r, Tunable::call(INPUT_LITERAL_CHANCE.p())) {
                    // Replace by a literal of the same type instead.
                    rt::object!(GenContext, gen_ = context_for_node(b, &raw mut (*id).base.base, ctx));
                    let mut cg = CodeGen::new(gen_);
                    rt::object!(
                        basic_string<i8>,
                        old = <basic_string<i8>>::construct_with_t((*id).name, rt::zeroed!(allocator<i8>))
                    );
                    if !replace_anchored(b, &raw mut (*id).base.base, CodeGen::literal(&raw mut cg, type_) as *mut Node)
                        .is_null()
                    {
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, basic_string<i8>);
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str(t.p(), c"input ".as_ptr(), old);
                                    t.live()
                                },
                                c" -> literal".as_ptr(),
                            );
                            <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_2.live());
                        }
                        return true;
                    }
                    break 'next;
                }
                if VectorVariablePtrAllocator::empty(&raw const options) {
                    break 'next;
                }
                let choice = *VectorVariablePtrAllocator::index(
                    &raw mut options,
                    Random::index(r, VectorVariablePtrAllocator::size(&raw const options)),
                );
                // Don't create `delete name` in strict code.
                let parent = Builder::parent_of(b, &raw mut (*id).base.base);
                if !parent.is_null()
                    && (*parent).is::<{ UnaryExpression::KIND as u8 }>()
                    && matches!((*Node::cast::<UnaryExpression>(parent)).op, UnaryOp::Delete)
                {
                    break 'next;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    add_move_move(
                        t_5.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str_move(t_2.p(), c"input ".as_ptr(), {
                                        <basic_string<i8>>::construct_with_t(
                                            t.p(),
                                            (*id).name,
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_t(t_4.p(), (*choice).name, rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*id).name = Tree::intern(Builder::tree(b), (*choice).name);
                Builder::invalidate(b);
                return true;
            }
            attempt += 1;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputMutatorMutateClosure {
    pub scopes: *mut ScopeAnalysis,
    pub r: *mut Random,
    pub b: *mut Builder,
}

impl InputMutatorMutateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        if !(*n).is::<{ Identifier::KIND as u8 }>() {
            return false;
        }
        let id = Node::cast::<Identifier>(n);
        if !ScopeAnalysis::is_reference((*this).scopes, id) {
            return false;
        }
        if eq(
            (*id).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"undefined".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) && Random::chance((*this).r, Tunable::call(INPUT_SKIP_UNDEFINED_CHANCE.p()))
        {
            return false;
        }
        !matches!(Builder::role_of((*this).b, n), ExpressionRole::NotReplaceable)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputMutatorVtable {
    pub destroy: unsafe fn(*mut InputMutator),
    pub delete: unsafe fn(*mut InputMutator),
    pub description: unsafe fn(*const InputMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut InputMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const InputMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut InputMutator, i32, i32) -> bool,
}

pub static INPUT_MUTATOR_VTABLE: rt::Const<(rt::VTable<InputMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InputMutatorVtable {
        destroy: InputMutator::destroy,
        delete: |p0| unsafe {
            InputMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: InputMutator::mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl Construct for InputMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { InputMutator::construct(this) }
}

impl minimize_command::Call<*mut Node, bool, 0, (), 0> for InputMutatorMutateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { InputMutatorMutateClosure::call(this, n) }
}

// --- Remove mutator
// -----------------------------------------------------------------

pub static REMOVE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_remove_element_chance() {
    Tunable::construct(
        REMOVE_ELEMENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Remove.element_chance".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of removing an argument, element or property instead of a statement".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static REMOVE_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_remove_max_attempts() {
    Tunable::construct(
        REMOVE_MAX_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Remove.max_attempts".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"statement slots the Remove mutator tries before giving up".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveMutator {
    pub base: Mutator,
}

impl RemoveMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    /// No Fuzzilli counterpart: weight 0 by default (enable with
    /// --mutator-weights).
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Remove".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::construct(
                this as *mut Mutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"removes a statement, argument, element or property".as_ptr(),
                    __size: 50,
                    _of: std::marker::PhantomData,
                },
                0.0,
                false,
                1,
            );
        }
        (*this).base.base.vptr = &raw const REMOVE_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        if Random::chance(r, Tunable::call(REMOVE_ELEMENT_CHANCE.p())) && Self::remove_element(this, b, ctx) {
            return true;
        }
        rt::object!(VectorBuilderSlotAllocator, slots = Builder::statement_slots(b));
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(REMOVE_MAX_ATTEMPTS.p()) && !VectorBuilderSlotAllocator::empty(slots) {
            'next: {
                let slot =
                    VectorBuilderSlotAllocator::index(slots, Random::index(r, VectorBuilderSlotAllocator::size(slots)))
                        as *const BuilderSlot;
                let s = BuilderSlot::statement(slot);
                if s.is_null() || is_directive(s) {
                    break 'next;
                }
                // Removing a declaration that later code still uses only produces a
                // reference_error: never do that.
                if {
                    let mut t = rt::room!([*mut Node; 1]);
                    rt::temp!(t_2, VectorNodePtrAllocator);
                    rt::temp!(t_3, VectorBinding);
                    Builder::escaping_bindings(
                        t_3.p(),
                        b,
                        {
                            VectorNodePtrAllocator::construct_from_initializer_list(
                                t_2.p(),
                                initializer_list::<*mut Node> {
                                    __begin: {
                                        t = [s as *mut Node];
                                        &raw const t
                                    } as *const *mut Node,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                        /* block_scoped_only= */ false,
                    );
                    !VectorBinding::empty(t_3.live())
                } {
                    break 'next;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    add_move_str(
                        t_4.p(),
                        {
                            add_move_move(
                                t_5.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_move_str(
                                                t_2.p(),
                                                {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"removed ".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                },
                                                (*s).base.kind_name(),
                                            );
                                            t_2.live()
                                        },
                                        c" `".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    describe(t_6.p(), s as *mut Node);
                                    t_6.live()
                                },
                            );
                            t_5.live()
                        },
                        c"`".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_4.live());
                }
                Builder::remove(b, slot);
                return true;
            }
            attempt += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn remove_element(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(candidates, VectorNodePtrAllocator);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<RemoveElementClosure>(t.p(), RemoveElementClosure { _empty: 0 });
            Builder::collect(candidates, b, t.live());
        }
        let _candidates = rt::guard(candidates);
        if VectorNodePtrAllocator::empty(candidates) {
            return false;
        }
        let node =
            *VectorNodePtrAllocator::index(candidates, Random::index(r, VectorNodePtrAllocator::size(candidates)));
        match (*node).kind {
            NodeKind::CallExpression => {
                let args = &raw mut (*Node::cast::<CallExpression>(node)).arguments;
                VectorExpressionPtrAllocator::erase_ptr___wrap_iter(
                    args,
                    __wrap_iter::<*const *mut Expression>::from_ptr(
                        VectorExpressionPtrAllocator::begin(args)
                            .add(Random::index(r, VectorExpressionPtrAllocator::size(args)) as isize),
                    ),
                );
                <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"removed call argument".as_ptr());
            }
            NodeKind::NewExpression => {
                let args = &raw mut (*Node::cast::<NewExpression>(node)).arguments;
                VectorExpressionPtrAllocator::erase_ptr___wrap_iter(
                    args,
                    __wrap_iter::<*const *mut Expression>::from_ptr(
                        VectorExpressionPtrAllocator::begin(args)
                            .add(Random::index(r, VectorExpressionPtrAllocator::size(args)) as isize),
                    ),
                );
                <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"removed constructor argument".as_ptr());
            }
            NodeKind::ArrayExpression => {
                let elements = &raw mut (*Node::cast::<ArrayExpression>(node)).elements;
                VectorExpressionPtrAllocator::erase_ptr___wrap_iter(
                    elements,
                    __wrap_iter::<*const *mut Expression>::from_ptr(
                        VectorExpressionPtrAllocator::begin(elements)
                            .add(Random::index(r, VectorExpressionPtrAllocator::size(elements)) as isize),
                    ),
                );
                <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"removed array element".as_ptr());
            }
            NodeKind::ObjectExpression => {
                let props = &raw mut (*Node::cast::<ObjectExpression>(node)).properties;
                VectorNodePtrAllocator::erase_ptr___wrap_iter(
                    props,
                    __wrap_iter::<*const *mut Node>::from_ptr(VectorNodePtrAllocator::begin(props).add(Random::index(
                        r,
                        VectorNodePtrAllocator::size(props),
                    )
                        as isize)),
                );
                <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"removed object property".as_ptr());
            }
            _ => return false,
        }
        Builder::invalidate(b);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveElementClosure {
    pub _empty: u8,
}

impl RemoveElementClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        match (*n).kind {
            NodeKind::CallExpression => {
                !VectorExpressionPtrAllocator::empty(&raw const (*Node::cast::<CallExpression>(n)).arguments)
            }
            NodeKind::NewExpression => {
                !VectorExpressionPtrAllocator::empty(&raw const (*Node::cast::<NewExpression>(n)).arguments)
            }
            NodeKind::ArrayExpression => {
                !VectorExpressionPtrAllocator::empty(&raw const (*Node::cast::<ArrayExpression>(n)).elements)
            }
            NodeKind::ObjectExpression => {
                !VectorNodePtrAllocator::empty(&raw const (*Node::cast::<ObjectExpression>(n)).properties)
            }
            _ => false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveMutatorVtable {
    pub destroy: unsafe fn(*mut RemoveMutator),
    pub delete: unsafe fn(*mut RemoveMutator),
    pub description: unsafe fn(*const RemoveMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut RemoveMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const RemoveMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut RemoveMutator, i32, i32) -> bool,
}

pub static REMOVE_MUTATOR_VTABLE: rt::Const<(rt::VTable<RemoveMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RemoveMutatorVtable {
        destroy: RemoveMutator::destroy,
        delete: |p0| unsafe {
            RemoveMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: RemoveMutator::mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl Construct for RemoveMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { RemoveMutator::construct(this) }
}

impl minimize_command::Call<*mut Node, bool, 0, (), 0> for RemoveElementClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { RemoveElementClosure::call(this, n) }
}

// --- Insert (code generation) mutator
// --------------------------------------------------

pub static INSERT_SLOT_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_insert_slot_attempts() {
    Tunable::construct(
        INSERT_SLOT_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Insert.slot_attempts".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"slots drawn to find one with a function in scope when preferring functions".as_ptr(),
            __size: 74,
            _of: std::marker::PhantomData,
        },
    );
}

pub static INSERT_EXTRA_CONTINUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_insert_extra_continue_chance() {
    Tunable::construct(
        INSERT_EXTRA_CONTINUE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Insert.extra_continue_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of inserting one more generator output beyond the minimum (geometric)".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static INSERT_MEMBER_SLOT_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_insert_member_slot_weight() {
    Tunable::construct(INSERT_MEMBER_SLOT_WEIGHT.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"mutators.Insert.member_slot_weight".as_ptr(), __size: 34, _of: std::marker::PhantomData }, 1.0, 0.0, 1e02, basic_string_view::<i8, CharTraitsI8> { __data: c"weight of a member slot (class body or object literal) against a statement slot when CodeGen picks where to insert".as_ptr(), __size: 114, _of: std::marker::PhantomData });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertMutator {
    pub base: Mutator,
    pub generator_names: VectorStringAllocator,
    pub prefer_functions: bool,
    pub min_count: i32,
    pub extra_count: i32,
    pub at_top: bool,
    pub cannot_throw: bool,
}

impl InsertMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringAllocator::destroy_2(&raw mut (*this).generator_names);
        Mutator::destroy(this as *mut Mutator);
    }

    /// Inserts between min_count and min_count + extra_count generator outputs
    /// (geometrically distributed) at a random slot, or at the top of the
    /// program with `at_top` (the "fresh values" prefix every mutation chain
    /// starts with, after Fuzzilli's buildPrefix()). `max_simultaneous` slots
    /// may be filled per application (Fuzzilli's CodeGenMutator: 3).
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut basic_string<i8>,
        description: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
        generator_names: *mut VectorStringAllocator,
        prefer_functions: bool,
        min_count: i32,
        extra_count: i32,
        at_top: bool,
        max_simultaneous: i32,
        cannot_throw: bool,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_move(t.p(), name);
            Mutator::construct(this as *mut Mutator, t.live(), description, weight, false, max_simultaneous);
        }
        (*this).base.base.vptr = &raw const INSERT_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).generator_names = VectorStringAllocator::new_move(generator_names);
        (*this).prefer_functions = prefer_functions;
        (*this).min_count = min_count;
        (*this).extra_count = extra_count;
        (*this).at_top = at_top;
        (*this).cannot_throw = cannot_throw;
    }

    /// How many generator outputs one application inserts: min_count plus a
    /// geometrically distributed 0..extra_count.
    #[inline]
    pub unsafe fn set_insert_counts(this: *mut Self, min_count: i32, extra_count: i32) -> bool {
        (*this).min_count = min_count;
        (*this).extra_count = extra_count;
        true
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        let mut slot = BuilderSlot::new();
        // Like Fuzzilli's CodeGenMutator, CodeGen also inserts into class bodies
        // and object literals: member slots compete with statement slots.
        if !(*this).at_top
            && VectorStringAllocator::empty(&raw const (*this).generator_names)
            && Tunable::call(INSERT_MEMBER_SLOT_WEIGHT.p()) > 0.0
        {
            rt::object!(VectorMemberSlot, member_slots = Builder::member_slots(b));
            if !VectorMemberSlot::empty(member_slots) {
                let members =
                    Tunable::call(INSERT_MEMBER_SLOT_WEIGHT.p()) * VectorMemberSlot::size(member_slots) as f64;
                let statements: f64 = {
                    rt::temp!(t, VectorBuilderSlotAllocator);
                    Builder::insertion_slots(t.p(), b);
                    VectorBuilderSlotAllocator::size(t.live()) as f64
                };
                if Random::chance(r, members / (members + statements)) {
                    return Self::insert_members(this, b, ctx, Random::pick_ref::<MemberSlot>(r, member_slots));
                }
            }
        }
        if (*this).at_top {
            rt::object!(VectorBuilderSlotAllocator, slots = Builder::insertion_slots(b));
            for s in rt::each(VectorBuilderSlotAllocator::begin(slots).__i, VectorBuilderSlotAllocator::end(slots).__i)
            {
                if (*s).owner == Builder::root(b) as *mut Node {
                    slot = *s;
                    break;
                }
            }
            if !BuilderSlot::valid(&raw const slot) {
                return false;
            }
        }
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(INSERT_SLOT_ATTEMPTS.p()) && !(*this).at_top {
            {
                slot = Builder::random_insertion_slot(b);
                if !BuilderSlot::valid(&raw const slot) {
                    return false;
                }
                if !(*this).prefer_functions {
                    break;
                }
                rt::object!(VectorVariableAllocator, visible = Builder::visible_at_slot(b, &raw const slot));
                if {
                    rt::temp!(t, VectorVariableAllocator);
                    Builder::of_type(t.p(), visible, JsType::Function);
                    !VectorVariableAllocator::empty(t.live())
                } {
                    break;
                }
            }
            attempt += 1;
        }
        rt::object!(GenContext, gen_ = context_for_slot(b, &raw const slot, ctx));
        (*gen_).cannot_throw = (*this).cannot_throw;
        rt::scoped!(VectorStatementPtrAllocator, out = VectorStatementPtrAllocator::new());
        (*gen_).out = &raw mut out;
        let count = (*this).min_count.wrapping_add(Random::small_count(
            r,
            (*this).extra_count,
            Tunable::call(INSERT_EXTRA_CONTINUE_CHANCE.p()),
        ));
        rt::object!(basic_string<i8>, names = <basic_string<i8>>::construct());
        for _ in 0..count {
            let g = Self::pick_generator(this, gen_);
            if g.is_null() {
                break;
            }
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(g as *mut Component)).invocations.base, 0);
            let before = VectorStatementPtrAllocator::size(&raw const out);
            if FnGenerator::generate(g as *mut FnGenerator, gen_, &raw mut out)
                && VectorStatementPtrAllocator::size(&raw const out) > before
            {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(g as *mut Component)).produced.base, 0);
                note_generator_used(g);
                if !<basic_string<i8>>::empty(names) {
                    <basic_string<i8>>::add_assign_i8(names, b'+' as i8);
                }
                <basic_string<i8>>::add_assign(names, Component::name(g as *const Component));
            } else {
                VectorStatementPtrAllocator::resize(&raw mut out, before);
            }
        }
        if VectorStatementPtrAllocator::empty(&raw const out) {
            return false;
        }
        Builder::insert_all(b, &raw const slot, &raw const out);
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"inserted ".as_ptr(), names);
            <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t.live());
        }
        true
    }

    /// Inserts the output of one member generator at `slot`.
    #[inline]
    pub unsafe fn insert_members(
        this: *mut Self,
        b: *mut Builder,
        ctx: *mut MutationContext,
        slot: *const MemberSlot,
    ) -> bool {
        rt::object!(GenContext, gen_ = context_for_node(b, (*slot).owner, ctx));
        rt::scoped!(VectorNodePtrAllocator, members = VectorNodePtrAllocator::new());
        rt::scoped!(VectorStatementPtrAllocator, unused = VectorStatementPtrAllocator::new());
        (*gen_).member_owner = (*slot).owner;
        (*gen_).member_out = &raw mut members;
        let g = Self::pick_generator(this, gen_);
        if g.is_null() {
            return false;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(g as *mut Component)).invocations.base, 0);
        if !FnGenerator::generate(g as *mut FnGenerator, gen_, &raw mut unused)
            || VectorNodePtrAllocator::empty(&raw const members)
        {
            return false;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(g as *mut Component)).produced.base, 0);
        note_generator_used(g);
        let mut cursor = *slot;
        for member in rt::values(
            VectorNodePtrAllocator::begin(&raw mut members).__i,
            VectorNodePtrAllocator::end(&raw mut members).__i,
        ) {
            Builder::insert_member(b, &raw const cursor, member);
            cursor.index = cursor.index.wrapping_add(1);
        }
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"inserted member ".as_ptr(), Component::name(g as *const Component));
            <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t.live());
        }
        true
    }

    /// Asks the generator strategy for one generator that is applicable here
    /// and, if this mutator has a generator list, on that list.
    #[inline]
    pub unsafe fn pick_generator(this: *mut Self, gen_: *const GenContext) -> *mut Generator {
        let set = (*gen_).generators;
        let eligible = PickGeneratorClosure { this_: this, gen_ };
        let index: usize = {
            rt::temp!(t, function_3<*const Generator>);
            let object = GeneratorSet::selector(set);
            ((**(object as *const *const Selector_2<Generator>)).pick)(
                object,
                GeneratorSet::candidates(set),
                Builder::rng((*gen_).builder),
                {
                    <function_3<*const Generator>>::construct_2::<PickGeneratorClosure>(t.p(), eligible);
                    t.live()
                },
            )
        };
        if index == NO_CHOICE {
            std::ptr::null_mut::<Generator>()
        } else {
            *VectorGeneratorPtrAllocator::index_const(GeneratorSet::candidates(set), index)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PickGeneratorClosure {
    pub this_: *mut InsertMutator,
    pub gen_: *const GenContext,
}

impl PickGeneratorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, g: *const Generator) -> bool {
        if !VectorStringAllocator::empty(&raw const (*(*this).this_).generator_names)
            && eq_wrap_iter::<basic_string<i8>>(
                find_ptr___wrap_iter_4::<*mut basic_string<i8>, basic_string<i8>>(
                    VectorStringAllocator::begin(&raw mut (*(*this).this_).generator_names),
                    VectorStringAllocator::end(&raw mut (*(*this).this_).generator_names),
                    Component::name(g as *const Component),
                ),
                VectorStringAllocator::end(&raw mut (*(*this).this_).generator_names),
            )
        {
            return false;
        }
        Generator::applicable(g, (*this).gen_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertMutatorVtable {
    pub destroy: unsafe fn(*mut InsertMutator),
    pub delete: unsafe fn(*mut InsertMutator),
    pub description: unsafe fn(*const InsertMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut InsertMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const InsertMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut InsertMutator, i32, i32) -> bool,
}

pub static INSERT_MUTATOR_VTABLE: rt::Const<(rt::VTable<InsertMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InsertMutatorVtable {
        destroy: InsertMutator::destroy,
        delete: |p0| unsafe {
            InsertMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: InsertMutator::mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        set_insert_counts: InsertMutator::set_insert_counts,
    },
},));

impl minimize_command::Call<*const Generator, bool, 0, (), 0> for PickGeneratorClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, g: *const Generator) -> bool { PickGeneratorClosure::call(this, g) }
}

// --- Expression mutator
// -------------------------------------------------------------

pub static EXPRESSION_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_max_attempts() {
    Tunable::construct(
        EXPRESSION_MAX_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Expression.max_attempts".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"value expressions the Expression mutator tries before giving up".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static EXPRESSION_COMPLEX_CANDIDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_complex_candidate_chance() {
    Tunable::construct(
        EXPRESSION_COMPLEX_CANDIDATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Expression.complex_candidate_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a spread, template, function or class expression is kept as a candidate"
                .as_ptr(),
            __size: 88,
            _of: std::marker::PhantomData,
        },
    );
}

pub static EXPRESSION_ACCESSOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_chance() {
    Tunable::construct(
        EXPRESSION_ACCESSOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Expression.accessor_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.35,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that Expression converts a property or method into a getter or setter".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static EXPRESSION_ACCESSOR_BOTH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_both_chance() {
    Tunable::construct(
        EXPRESSION_ACCESSOR_BOTH_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Expression.accessor_both_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an Object.defineProperty accessor defines both get and set".as_ptr(),
            __size: 75,
            _of: std::marker::PhantomData,
        },
    );
}

pub static EXPRESSION_ACCESSOR_GETTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_getter_chance() {
    Tunable::construct(
        EXPRESSION_ACCESSOR_GETTER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Expression.accessor_getter_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.75,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a single accessor is a getter rather than a setter".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static EXPRESSION_ACCESSOR_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_max_statements() {
    Tunable::construct(
        EXPRESSION_ACCESSOR_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Expression.accessor_max_statements".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in an accessor body before returning".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn can_move_into_accessor(expr: *mut Expression) -> bool {
    if expr.is_null() {
        return true;
    }
    rt::object!(Requirements, req = analyze_requirements(expr as *mut Node));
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

pub unsafe fn method_can_become_returned_function(fn_: *mut FunctionExpression) -> bool {
    if fn_.is_null() || (*fn_).base_function_data.body.is_null() {
        return false;
    }
    if {
        rt::temp!(t, Requirements);
        analyze_requirements(t.p(), &raw mut (*(*fn_).base_function_data.body).base.base);
        (*t.live()).needs_super
    } {
        return false;
    }
    for param in rt::values(
        VectorExpressionPtrAllocator::begin(&raw mut (*fn_).base_function_data.params).__i,
        VectorExpressionPtrAllocator::end(&raw mut (*fn_).base_function_data.params).__i,
    ) {
        if {
            rt::temp!(t, Requirements);
            !param.is_null()
                && (*{
                    analyze_requirements(t.p(), param as *mut Node);
                    t.live()
                })
                .needs_super
        } {
            return false;
        }
    }
    true
}

pub unsafe fn is_forbidden_object_accessor_key(key: *mut Expression) -> bool {
    if key.is_null() || (*key).base.is::<{ PrivateIdentifier::KIND as u8 }>() {
        return true;
    }
    let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(key as *mut Node);
    if !id.is_null() {
        return eq(
            (*id).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"__proto__".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        );
    }
    let s = Node::as_::<StringLiteral, { StringLiteral::KIND as u8 }>(key as *mut Node);
    if !s.is_null() {
        return eq_str(&raw const (*s).value, c"__proto__".as_ptr());
    }
    false
}

pub unsafe fn is_forbidden_class_accessor_key(key: *mut Expression) -> bool {
    if key.is_null() || (*key).base.is::<{ PrivateIdentifier::KIND as u8 }>() {
        return true;
    }
    let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(key as *mut Node);
    if !id.is_null() {
        return eq(
            (*id).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"constructor".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ) || eq(
            (*id).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prototype".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) || eq(
            (*id).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"__proto__".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        );
    }
    let s = Node::as_::<StringLiteral, { StringLiteral::KIND as u8 }>(key as *mut Node);
    if !s.is_null() {
        return eq_str(&raw const (*s).value, c"constructor".as_ptr())
            || eq_str(&raw const (*s).value, c"prototype".as_ptr())
            || eq_str(&raw const (*s).value, c"__proto__".as_ptr());
    }
    !(*key).base.is::<{ NumericLiteral::KIND as u8 }>()
}

pub unsafe fn is_in_pattern_or_assignment_target(b: *mut Builder, node: *mut Node) -> bool {
    let mut p = node;
    let mut up = Builder::parent_of(b, p);
    while !up.is_null() {
        if (*up).is::<{ AssignmentPattern::KIND as u8 }>() {
            if (*Node::cast::<AssignmentPattern>(up)).right as *mut Node == p {
                break;
            }
            return true;
        }
        if Node::is_pattern(up) {
            return true;
        }
        if (*up).is::<{ AssignmentExpression::KIND as u8 }>()
            && (*Node::cast::<AssignmentExpression>(up)).left as *mut Node == p
        {
            return true;
        }
        if (*up).is::<{ ForInStatement::KIND as u8 }>() && (*Node::cast::<ForInStatement>(up)).left == p {
            return true;
        }
        if (*up).is::<{ ForOfStatement::KIND as u8 }>() && (*Node::cast::<ForOfStatement>(up)).left == p {
            return true;
        }
        p = up;
        up = Builder::parent_of(b, p);
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionMutator {
    pub base: Mutator,
}

impl ExpressionMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    /// Closest Fuzzilli counterpart: PropertyAccessorMutator (weight 1, shared
    /// with Call), up to 3 simultaneous.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Expression".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::construct(
                this as *mut Mutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"replaces or wraps an expression in value position".as_ptr(),
                    __size: 49,
                    _of: std::marker::PhantomData,
                },
                0.5,
                false,
                3,
            );
        }
        (*this).base.base.vptr = &raw const EXPRESSION_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        if Random::chance(r, Tunable::call(EXPRESSION_ACCESSOR_CHANCE.p())) && Self::mutate_accessor(this, b, ctx) {
            return true;
        }
        rt::object!(VectorExpressionPtrAllocator, candidates = Builder::value_expressions(b));
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(EXPRESSION_MAX_ATTEMPTS.p()) && !VectorExpressionPtrAllocator::empty(candidates)
        {
            'next: {
                let e = *VectorExpressionPtrAllocator::index(
                    candidates,
                    Random::index(r, VectorExpressionPtrAllocator::size(candidates)),
                );
                if ((*e).base.is::<{ SpreadElement::KIND as u8 }>()
                    || (*e).base.is::<{ TemplateLiteral::KIND as u8 }>()
                    || (*e).base.is::<{ FunctionExpression::KIND as u8 }>()
                    || (*e).base.is::<{ ClassExpression::KIND as u8 }>()
                    || (*e).base.is::<{ ArrowFunctionExpression::KIND as u8 }>())
                    && !Random::chance(r, Tunable::call(EXPRESSION_COMPLEX_CANDIDATE_CHANCE.p()))
                {
                    break 'next;
                }
                let parent = Builder::parent_of(b, e as *mut Node);
                if parent.is_null() {
                    break 'next;
                }
                if (*parent).is::<{ ExpressionStatement::KIND as u8 }>()
                    && (*Node::cast::<ExpressionStatement>(parent)).is_directive
                {
                    break 'next;
                }
                if (*parent).is::<{ SpreadElement::KIND as u8 }>() && !Random::coin(r) {
                    break 'next;
                }
                let under_delete = (*parent).is::<{ UnaryExpression::KIND as u8 }>()
                    && matches!((*Node::cast::<UnaryExpression>(parent)).op, UnaryOp::Delete);
                let exp_left = (*parent).is::<{ BinaryExpression::KIND as u8 }>()
                    && matches!((*Node::cast::<BinaryExpression>(parent)).op, BinaryOp::Exp)
                    && (*Node::cast::<BinaryExpression>(parent)).left == e;
                rt::object!(GenContext, gen_ = context_for_node(b, e as *mut Node, ctx));
                let mut cg = CodeGen::new(gen_);
                let type_ = Builder::guess_type(e);
                rt::object!(basic_string<i8>, how = <basic_string<i8>>::construct());
                let replacement: *mut Expression;
                match Random::index(r, 10) {
                    0 | 1 | 2 => {
                        let v = CodeGen::variable(&raw mut cg, type_);
                        if v.is_null() || under_delete {
                            break 'next;
                        }
                        replacement = v as *mut Expression;
                        <basic_string<i8>>::assign_str_2(how, c"variable".as_ptr());
                    }
                    3 | 4 => {
                        replacement = CodeGen::literal(&raw mut cg, type_);
                        <basic_string<i8>>::assign_str_2(how, c"literal".as_ptr());
                    }
                    5 | 6 => {
                        replacement = CodeGen::expression(&raw mut cg, 1);
                        <basic_string<i8>>::assign_str_2(how, c"expression".as_ptr());
                    }
                    _ => {
                        if (*e).base.is::<{ SpreadElement::KIND as u8 }>() {
                            // `...x + 1` is not an expression
                            break 'next;
                        }
                        replacement = Self::wrap(this, &raw mut cg, e, gen_, exp_left);
                        <basic_string<i8>>::assign_str_2(how, c"wrap".as_ptr());
                    }
                }
                if replacement.is_null() {
                    break 'next;
                }
                if under_delete && (*replacement).base.is::<{ Identifier::KIND as u8 }>() {
                    break 'next;
                }
                rt::object!(basic_string<i8>, old = describe(e as *mut Node));
                if replace_anchored(b, e as *mut Node, replacement as *mut Node).is_null() {
                    break 'next;
                }
                <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"expression `".as_ptr());
                <basic_string<i8>>::add_assign(&raw mut (*ctx).detail, old);
                <basic_string<i8>>::add_assign_2(&raw mut (*ctx).detail, c"` -> ".as_ptr());
                <basic_string<i8>>::add_assign(&raw mut (*ctx).detail, how);
                return true;
            }
            attempt += 1;
        }
        false
    }

    /// Wraps `e` in a new expression that uses it. `e` is detached from its
    /// parent by the caller's Replace; it may be reused inside the wrapper.
    #[inline]
    pub unsafe fn wrap(
        this: *mut Self,
        cg: *mut CodeGen,
        e: *mut Expression,
        gen_: *mut GenContext,
        exp_left: bool,
    ) -> *mut Expression {
        let r = CodeGen::rng(cg);
        let t = CodeGen::tree(cg);
        match Random::index(r, 14) {
            0 => {
                binary(t, CodeGen::random_arithmetic_op(r), e, CodeGen::value(cg, JsType::Number, 1)) as *mut Expression
            }
            1 => binary(t, CodeGen::random_arithmetic_op(r), CodeGen::value(cg, JsType::Unknown, 1), e)
                as *mut Expression,
            2 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin: &[
                                    c"String".as_ptr(),
                                    c"Number".as_ptr(),
                                    c"Boolean".as_ptr(),
                                    c"Object".as_ptr(),
                                    c"BigInt".as_ptr(),
                                    c"Symbol".as_ptr(),
                                ] as *const [*const i8; 6] as *const *const i8,
                                __size: 6,
                            },
                        )),
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [e];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            }
            3 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call_method(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Math".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin: &[
                                c"abs".as_ptr(),
                                c"floor".as_ptr(),
                                c"round".as_ptr(),
                                c"sqrt".as_ptr(),
                                c"trunc".as_ptr(),
                                c"fround".as_ptr(),
                                c"sign".as_ptr(),
                            ] as *const [*const i8; 7] as *const *const i8,
                            __size: 7,
                        },
                    )),
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [e];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            }
            4 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_2 = [e];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                array(t, t_3.live()) as *mut Expression
            }
            5 => {
                let mut t_2 = rt::room!([*mut Node; 1]);
                rt::temp!(t_3, VectorNodePtrAllocator);
                VectorNodePtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Node> {
                        __begin: {
                            t_2 = [prop(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"x".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                },
                                e,
                            ) as *mut Node];
                            &raw const t_2
                        } as *const *mut Node,
                        __size: 1,
                    },
                );
                object(t, t_3.live()) as *mut Expression
            }
            6 => {
                if exp_left {
                    return std::ptr::null_mut::<Expression>();
                }
                unary(t, CodeGen::random_unary_op(r), e) as *mut Expression
            }
            7 => cond(t, CodeGen::condition(cg, 1), e, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Expression,
            8 => cond(t, CodeGen::condition(cg, 1), CodeGen::value(cg, JsType::Unknown, 1), e) as *mut Expression,
            9 => {
                let mut t_2 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_2 = [CodeGen::value(cg, JsType::Unknown, 1), e];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size: 2,
                    },
                );
                seq(t, t_3.live()) as *mut Expression
            }
            10 => {
                if (*gen_).syntax.in_async && !(*gen_).syntax.in_static_block && !exp_left {
                    return await_(t, e) as *mut Expression;
                }
                if !can_move_into_accessor(e) {
                    return std::ptr::null_mut::<Expression>();
                }
                call(
                    t,
                    arrow_expr(t, &mut rt::scoped(VectorStringViewAllocator::new()).0, e, false) as *mut Expression,
                    &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                ) as *mut Expression
            }
            11 => {
                logical(t, CodeGen::random_logical_op(r), e, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Expression
            }
            12 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                let mut t_4 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, VectorExpressionPtrAllocator);
                call_method(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"JSON".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"parse".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_5.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_4 = [call_method(
                                        t,
                                        id(
                                            t,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"JSON".as_ptr(),
                                                __size: 4,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"stringify".as_ptr(),
                                            __size: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        {
                                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                t_3.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin: {
                                                        t_2 = [e];
                                                        &raw const t_2
                                                    }
                                                        as *const *mut Expression,
                                                    __size: 1,
                                                },
                                            );
                                            t_3.live()
                                        },
                                    ) as *mut Expression];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_5.live()
                    },
                ) as *mut Expression
            }
            _ => {
                let p = Builder::fresh_name(
                    (*gen_).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"x".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                );
                {
                    let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
                    rt::temp!(t_3, VectorStringViewAllocator);
                    let mut t_4 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_5, VectorExpressionPtrAllocator);
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_3.p(),
                        InitializerListStringView {
                            __begin: {
                                t_2 = [p];
                                &raw const t_2
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 1,
                        },
                    );
                    call(t, arrow_expr(t, t_3.live(), id(t, p) as *mut Expression, false) as *mut Expression, {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_5.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_4 = [e];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_5.live()
                    }) as *mut Expression
                }
            }
        }
    }

    #[inline]
    pub unsafe fn is_accessor_candidate(b: *mut Builder, n: *mut Node) -> bool {
        if is_in_pattern_or_assignment_target(b, n) {
            return false;
        }
        match (*n).kind {
            NodeKind::AssignmentExpression => {
                let e = Node::cast::<AssignmentExpression>(n);
                if !matches!((*e).op, AssignOp::Assign)
                    || !matches!(Builder::role_of(b, &raw mut (*e).base.base), ExpressionRole::Value)
                    || !(*(*e).left).base.is::<{ MemberExpression::KIND as u8 }>()
                {
                    return false;
                }
                let m = Node::cast::<MemberExpression>((*e).left as *mut Node);
                if (*m).optional
                    || (*(*m).object).base.is::<{ Super::KIND as u8 }>()
                    || (*(*m).property).base.is::<{ PrivateIdentifier::KIND as u8 }>()
                    || (!(*m).computed && !(*(*m).property).base.is::<{ Identifier::KIND as u8 }>())
                {
                    return false;
                }
                can_move_into_accessor((*e).right)
            }
            NodeKind::Property => {
                let prop = Node::cast::<Property>(n);
                let parent = Builder::parent_of(b, prop as *mut Node);
                if parent.is_null()
                    || !(*parent).is::<{ ObjectExpression::KIND as u8 }>()
                    || !matches!(Builder::role_of(b, parent), ExpressionRole::Value)
                    || !matches!((*prop).property_kind, PropertyKind::Init)
                    || is_forbidden_object_accessor_key((*prop).key)
                {
                    return false;
                }
                if (*prop).method {
                    return (*(*prop).value).base.is::<{ FunctionExpression::KIND as u8 }>()
                        && method_can_become_returned_function(Node::cast::<FunctionExpression>(
                            (*prop).value as *mut Node,
                        ));
                }
                can_move_into_accessor((*prop).value)
            }
            NodeKind::MethodDefinition => {
                let m = Node::cast::<MethodDefinition>(n);
                let parent = Builder::parent_of(b, m as *mut Node);
                if parent.is_null()
                    || !(*parent).is::<{ ClassBody::KIND as u8 }>()
                    || !matches!((*m).method_kind, MethodKind::Method)
                    || (*m).computed
                    || is_forbidden_class_accessor_key((*m).key)
                {
                    return false;
                }
                method_can_become_returned_function((*m).value)
            }
            NodeKind::PropertyDefinition => {
                let f = Node::cast::<PropertyDefinition>(n);
                let parent = Builder::parent_of(b, f as *mut Node);
                if parent.is_null()
                    || !(*parent).is::<{ ClassBody::KIND as u8 }>()
                    || (*f).is_auto_accessor
                    || (*f).computed
                    || is_forbidden_class_accessor_key((*f).key)
                {
                    return false;
                }
                can_move_into_accessor((*f).value)
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn mutate_accessor(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(candidates, VectorNodePtrAllocator);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<MutateAccessorClosure>(t.p(), MutateAccessorClosure { b });
            Builder::collect(candidates, b, t.live());
        }
        let _candidates = rt::guard(candidates);
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(EXPRESSION_MAX_ATTEMPTS.p()) && !VectorNodePtrAllocator::empty(candidates) {
            let node =
                *VectorNodePtrAllocator::index(candidates, Random::index(r, VectorNodePtrAllocator::size(candidates)));
            if Self::convert_to_accessor(this, b, node, ctx) {
                return true;
            }
            attempt += 1;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutateAccessorClosure {
    pub b: *mut Builder,
}

impl MutateAccessorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        ExpressionMutator::is_accessor_candidate((*this).b, n)
    }
}

impl ExpressionMutator {
    #[inline]
    pub unsafe fn convert_to_accessor(
        this: *mut Self,
        b: *mut Builder,
        node: *mut Node,
        ctx: *mut MutationContext,
    ) -> bool {
        let r = Builder::rng(b);
        let t = Builder::tree(b);
        rt::object!(GenContext, gen_ = context_for_node(b, node, ctx));
        let max_stmts = Tunable::as_int(EXPRESSION_ACCESSOR_MAX_STATEMENTS.p());
        match (*node).kind {
            NodeKind::AssignmentExpression => {
                let e = Node::cast::<AssignmentExpression>(node);
                let m = Node::cast::<MemberExpression>((*e).left as *mut Node);
                let key_expr: *mut Expression = if (*m).computed {
                    (*m).property
                } else {
                    str_(t, (*Node::cast::<Identifier>((*m).property as *mut Node)).name) as *mut Expression
                };
                let both = Random::chance(r, Tunable::call(EXPRESSION_ACCESSOR_BOTH_CHANCE.p()));
                let has_get = both || Random::chance(r, Tunable::call(EXPRESSION_ACCESSOR_GETTER_CHANCE.p()));
                let has_set = both || !has_get;
                rt::scoped!(VectorNodePtrAllocator, desc_props = VectorNodePtrAllocator::new());
                if has_get {
                    rt::object!(g_ctx = GenContext::nested(gen_, true, false, false, false));
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        VectorStatementPtrAllocator,
                        g_body = CodeGen::body(&mut CodeGen::new(g_ctx), g_ctx, n_stmts)
                    );
                    VectorStatementPtrAllocator::push_back_move_move(g_body, return_(t, (*e).right) as *mut Statement);
                    VectorNodePtrAllocator::push_back_move_move(
                        &raw mut desc_props,
                        method(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"get".as_ptr(),
                                __size: 3,
                                _of: std::marker::PhantomData,
                            },
                            function(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: rt::EMPTY.as_ptr(),
                                    __size: 0,
                                    _of: std::marker::PhantomData,
                                },
                                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                                &mut rt::scoped(VectorStatementPtrAllocator::new_move(g_body)).0,
                                false,
                                false,
                            ),
                        ) as *mut Node,
                    );
                }
                if has_set {
                    let param = Builder::fresh_name(
                        b,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"v".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                    );
                    rt::object!(s_ctx = GenContext::nested(gen_, true, false, false, false));
                    GenContext::declare(s_ctx, param, JsType::Unknown, false);
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        VectorStatementPtrAllocator,
                        s_body = CodeGen::body(&mut CodeGen::new(s_ctx), s_ctx, n_stmts)
                    );
                    if !has_get {
                        VectorStatementPtrAllocator::push_back_move_move(
                            s_body,
                            expr_stmt(t, (*e).right) as *mut Statement,
                        );
                    }
                    {
                        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
                        rt::temp!(t_4, VectorStringViewAllocator);
                        rt::temp!(t_3, VectorStatementPtrAllocator);
                        VectorNodePtrAllocator::push_back_move_move(
                            &raw mut desc_props,
                            method(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"set".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                function(
                                    t,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: rt::EMPTY.as_ptr(),
                                        __size: 0,
                                        _of: std::marker::PhantomData,
                                    },
                                    {
                                        VectorStringViewAllocator::construct_from_initializer_list(
                                            t_4.p(),
                                            InitializerListStringView {
                                                __begin: {
                                                    t_2 = [param];
                                                    &raw const t_2
                                                }
                                                    as *const basic_string_view<i8, CharTraitsI8>,
                                                __size: 1,
                                            },
                                        );
                                        t_4.live()
                                    },
                                    {
                                        *t_3.p() = VectorStatementPtrAllocator::new_move(s_body);
                                        t_3.live()
                                    },
                                    false,
                                    false,
                                ),
                            ) as *mut Node,
                        );
                    }
                }
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut desc_props,
                    ast_builder::prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"configurable".as_ptr(),
                            __size: 12,
                            _of: std::marker::PhantomData,
                        },
                        bool_(t, true) as *mut Expression,
                    ) as *mut Node,
                );
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut desc_props,
                    ast_builder::prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"enumerable".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        },
                        bool_(t, Random::coin(r)) as *mut Expression,
                    ) as *mut Node,
                );
                let replacement: *mut Expression = {
                    rt::temp!(t_2, VectorNodePtrAllocator);
                    let mut t_3 = rt::room!([*mut Expression; 3]);
                    rt::temp!(t_4, VectorExpressionPtrAllocator);
                    call_method(
                        t,
                        id(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"Object".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"defineProperty".as_ptr(),
                            __size: 14,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_4.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_3 = [
                                            (*m).object,
                                            key_expr,
                                            object(t, {
                                                *t_2.p() = VectorNodePtrAllocator::new_move(&raw mut desc_props);
                                                t_2.live()
                                            }) as *mut Expression,
                                        ];
                                        &raw const t_3
                                    } as *const *mut Expression,
                                    __size: 3,
                                },
                            );
                            t_4.live()
                        },
                    ) as *mut Expression
                };
                rt::object!(basic_string<i8>, old = describe(&raw mut (*e).base.base));
                if replace_anchored(b, &raw mut (*e).base.base, replacement as *mut Node).is_null() {
                    return false;
                }
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_str(
                        t_3.p(),
                        {
                            add_str(t_2.p(), c"expression `".as_ptr(), old);
                            t_2.live()
                        },
                        c"` -> accessor defineProperty".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_3.live());
                }
                true
            }
            NodeKind::Property => {
                let prop = Node::cast::<Property>(node);
                rt::object!(basic_string<i8>, old = describe(prop as *mut Node));
                if (*prop).method {
                    let fn_ = Node::cast::<FunctionExpression>((*prop).value as *mut Node);
                    (*fn_).base_function_data.name = std::ptr::null_mut::<Identifier>();
                    rt::object!(g_ctx = GenContext::nested(gen_, true, false, false, false));
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        VectorStatementPtrAllocator,
                        g_body = CodeGen::body(&mut CodeGen::new(g_ctx), g_ctx, n_stmts)
                    );
                    VectorStatementPtrAllocator::push_back_move_move(
                        g_body,
                        return_(t, fn_ as *mut Expression) as *mut Statement,
                    );
                    let getter = function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(VectorStringViewAllocator::new()).0,
                        &mut rt::scoped(VectorStatementPtrAllocator::new_move(g_body)).0,
                        false,
                        false,
                    );
                    if (*prop).base.start >= 0 {
                        anchor(getter as *mut Node, (*prop).base.start);
                    }
                    (*prop).property_kind = PropertyKind::Get;
                    (*prop).method = false;
                    (*prop).shorthand = false;
                    (*prop).value = getter as *mut Expression;
                    Builder::invalidate(b);
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        add_move_str(
                            t_3.p(),
                            {
                                add_str(t_2.p(), c"property `".as_ptr(), old);
                                t_2.live()
                            },
                            c"` -> getter".as_ptr(),
                        );
                        <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_3.live());
                    }
                    return true;
                }
                if (*prop).key == (*prop).value && (*(*prop).key).base.is::<{ Identifier::KIND as u8 }>() {
                    (*prop).key = id(t, (*Node::cast::<Identifier>((*prop).key as *mut Node)).name) as *mut Expression;
                }
                let old_val = (*prop).value;
                let is_get = Random::chance(r, Tunable::call(EXPRESSION_ACCESSOR_GETTER_CHANCE.p()));
                let acc_fn: *mut FunctionExpression;
                if is_get {
                    rt::object!(g_ctx = GenContext::nested(gen_, true, false, false, false));
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        VectorStatementPtrAllocator,
                        g_body = CodeGen::body(&mut CodeGen::new(g_ctx), g_ctx, n_stmts)
                    );
                    VectorStatementPtrAllocator::push_back_move_move(g_body, return_(t, old_val) as *mut Statement);
                    acc_fn = function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(VectorStringViewAllocator::new()).0,
                        &mut rt::scoped(VectorStatementPtrAllocator::new_move(g_body)).0,
                        false,
                        false,
                    );
                    (*prop).property_kind = PropertyKind::Get;
                } else {
                    let param = Builder::fresh_name(
                        b,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"v".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                    );
                    rt::object!(s_ctx = GenContext::nested(gen_, true, false, false, false));
                    GenContext::declare(s_ctx, param, JsType::Unknown, false);
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        VectorStatementPtrAllocator,
                        s_body = CodeGen::body(&mut CodeGen::new(s_ctx), s_ctx, n_stmts)
                    );
                    if !old_val.is_null() {
                        VectorStatementPtrAllocator::push_back_move_move(
                            s_body,
                            expr_stmt(t, old_val) as *mut Statement,
                        );
                    }
                    {
                        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
                        rt::temp!(t_3, VectorStringViewAllocator);
                        rt::temp!(t_4, VectorStatementPtrAllocator);
                        acc_fn = function(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: rt::EMPTY.as_ptr(),
                                __size: 0,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorStringViewAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    InitializerListStringView {
                                        __begin: {
                                            t_2 = [param];
                                            &raw const t_2
                                        }
                                            as *const basic_string_view<i8, CharTraitsI8>,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            },
                            {
                                *t_4.p() = VectorStatementPtrAllocator::new_move(s_body);
                                t_4.live()
                            },
                            false,
                            false,
                        );
                    }
                    (*prop).property_kind = PropertyKind::Set;
                }
                if (*prop).base.start >= 0 {
                    anchor(acc_fn as *mut Node, (*prop).base.start);
                }
                (*prop).shorthand = false;
                (*prop).method = false;
                (*prop).value = acc_fn as *mut Expression;
                Builder::invalidate(b);
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_str(
                        t_3.p(),
                        {
                            add_str(t_2.p(), c"property `".as_ptr(), old);
                            t_2.live()
                        },
                        if is_get { rt::literal(b"` -> getter\0") } else { rt::literal(b"` -> setter\0") } as *const i8,
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_3.live());
                }
                true
            }
            NodeKind::MethodDefinition => {
                let m = Node::cast::<MethodDefinition>(node);
                rt::object!(basic_string<i8>, old = describe(m as *mut Node));
                let fn_ = (*m).value;
                (*fn_).base_function_data.name = std::ptr::null_mut::<Identifier>();
                rt::object!(g_ctx = GenContext::nested(gen_, true, false, false, false));
                let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                rt::object!(
                    VectorStatementPtrAllocator,
                    g_body = CodeGen::body(&mut CodeGen::new(g_ctx), g_ctx, n_stmts)
                );
                VectorStatementPtrAllocator::push_back_move_move(
                    g_body,
                    return_(t, fn_ as *mut Expression) as *mut Statement,
                );
                let getter = function(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorStringViewAllocator::new()).0,
                    &mut rt::scoped(VectorStatementPtrAllocator::new_move(g_body)).0,
                    false,
                    false,
                );
                if (*m).base.start >= 0 {
                    anchor(getter as *mut Node, (*m).base.start);
                }
                (*m).method_kind = MethodKind::Get;
                (*m).value = getter;
                Builder::invalidate(b);
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_str(
                        t_3.p(),
                        {
                            add_str(t_2.p(), c"class method `".as_ptr(), old);
                            t_2.live()
                        },
                        c"` -> getter".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_3.live());
                }
                true
            }
            NodeKind::PropertyDefinition => {
                let f = Node::cast::<PropertyDefinition>(node);
                rt::object!(basic_string<i8>, old = describe(f as *mut Node));
                let is_get = Random::chance(r, Tunable::call(EXPRESSION_ACCESSOR_GETTER_CHANCE.p()));
                let mut acc_fn: *mut FunctionExpression = if is_get {
                    rt::object!(g_ctx = GenContext::nested(gen_, true, false, false, false));
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    let mut cg = CodeGen::new(g_ctx);
                    rt::object!(VectorStatementPtrAllocator, g_body = CodeGen::body(&raw mut cg, g_ctx, n_stmts));
                    let ret_val: *mut Expression = if !(*f).value.is_null() {
                        (*f).value
                    } else {
                        CodeGen::value(&raw mut cg, JsType::Unknown, 1)
                    };
                    VectorStatementPtrAllocator::push_back_move_move(g_body, return_(t, ret_val) as *mut Statement);
                    function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(VectorStringViewAllocator::new()).0,
                        &mut rt::scoped(VectorStatementPtrAllocator::new_move(g_body)).0,
                        false,
                        false,
                    )
                } else {
                    let param = Builder::fresh_name(
                        b,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"v".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                    );
                    rt::object!(s_ctx = GenContext::nested(gen_, true, false, false, false));
                    GenContext::declare(s_ctx, param, JsType::Unknown, false);
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        VectorStatementPtrAllocator,
                        s_body = CodeGen::body(&mut CodeGen::new(s_ctx), s_ctx, n_stmts)
                    );
                    if !(*f).value.is_null() {
                        VectorStatementPtrAllocator::push_back_move_move(
                            s_body,
                            expr_stmt(t, (*f).value) as *mut Statement,
                        );
                    }
                    {
                        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
                        rt::temp!(t_3, VectorStringViewAllocator);
                        rt::temp!(t_4, VectorStatementPtrAllocator);
                        function(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: rt::EMPTY.as_ptr(),
                                __size: 0,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorStringViewAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    InitializerListStringView {
                                        __begin: {
                                            t_2 = [param];
                                            &raw const t_2
                                        }
                                            as *const basic_string_view<i8, CharTraitsI8>,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            },
                            {
                                *t_4.p() = VectorStatementPtrAllocator::new_move(s_body);
                                t_4.live()
                            },
                            false,
                            false,
                        )
                    }
                };
                let m = class_method_expression(
                    t,
                    (*f).key,
                    acc_fn,
                    if is_get { MethodKind::Get } else { MethodKind::Set },
                    (*f).is_static,
                );
                (*m).computed = (*f).computed;
                if replace_anchored(b, f as *mut Node, m as *mut Node).is_null() {
                    return false;
                }
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_str(
                        t_3.p(),
                        {
                            add_str(t_2.p(), c"class field `".as_ptr(), old);
                            t_2.live()
                        },
                        if is_get { rt::literal(b"` -> getter\0") } else { rt::literal(b"` -> setter\0") } as *const i8,
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_3.live());
                }
                true
            }
            _ => false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionMutatorVtable {
    pub destroy: unsafe fn(*mut ExpressionMutator),
    pub delete: unsafe fn(*mut ExpressionMutator),
    pub description: unsafe fn(*const ExpressionMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut ExpressionMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ExpressionMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut ExpressionMutator, i32, i32) -> bool,
}

pub static EXPRESSION_MUTATOR_VTABLE: rt::Const<(rt::VTable<ExpressionMutatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExpressionMutatorVtable {
            destroy: ExpressionMutator::destroy,
            delete: |p0| unsafe {
                ExpressionMutator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
            mutate: ExpressionMutator::mutate,
            runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
            set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
        },
    },));

impl Construct for ExpressionMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ExpressionMutator::construct(this) }
}

impl minimize_command::Call<*mut Node, bool, 0, (), 0> for MutateAccessorClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { MutateAccessorClosure::call(this, n) }
}

// --- Wrap mutator
// ---------------------------------------------------------------------

pub static WRAP_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrap_max_attempts() {
    Tunable::construct(
        WRAP_MAX_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Wrap.max_attempts".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"statement slots the Wrap mutator tries before giving up".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static WRAP_MAX_EXTRA_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrap_max_extra_statements() {
    Tunable::construct(
        WRAP_MAX_EXTRA_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Wrap.max_extra_statements".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements after the first that one wrapper encloses".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static WRAP_EXTRA_STATEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrap_extra_statement_chance() {
    Tunable::construct(
        WRAP_EXTRA_STATEMENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Wrap.extra_statement_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of extending the wrapped run by one more statement".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapMutator {
    pub base: Mutator,
}

impl WrapMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Wrap".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::construct(
                this as *mut Mutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"wraps statements in a loop, if, try, label or IIFE".as_ptr(),
                    __size: 50,
                    _of: std::marker::PhantomData,
                },
                0.0,
                false,
                1,
            );
        }
        (*this).base.base.vptr = &raw const WRAP_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::object!(VectorBuilderSlotAllocator, slots = Builder::statement_slots(b));
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(WRAP_MAX_ATTEMPTS.p()) && !VectorBuilderSlotAllocator::empty(slots) {
            'next: {
                let slot = *VectorBuilderSlotAllocator::index(
                    slots,
                    Random::index(r, VectorBuilderSlotAllocator::size(slots)),
                );
                let first = BuilderSlot::statement(&raw const slot);
                if first.is_null() || is_directive(first) {
                    break 'next;
                }
                // A run of 1..4 statements.
                let mut count: usize = 1usize.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(WRAP_MAX_EXTRA_STATEMENTS.p()),
                    Tunable::call(WRAP_EXTRA_STATEMENT_CHANCE.p()),
                ) as usize);
                count = count.min(VectorStatementPtrAllocator::size(slot.list).wrapping_sub(slot.index));
                rt::scoped!(VectorStatementPtrAllocator, run = VectorStatementPtrAllocator::new());
                rt::scoped!(Requirements, req = Requirements::new());
                for i in 0..count {
                    let s = *VectorStatementPtrAllocator::index(slot.list, slot.index.wrapping_add(i));
                    if is_directive(s) {
                        break;
                    }
                    rt::object!(Requirements, sr = analyze_requirements(s as *mut Node));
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
                    VectorStatementPtrAllocator::push_back(&raw mut run, s);
                }
                if VectorStatementPtrAllocator::empty(&raw const run) {
                    break 'next;
                }
                // Moving block-scoped declarations into a block hides them from the
                // code that uses them; `var`s survive every wrapper except the IIFE.
                rt::object!(
                    VectorNodePtrAllocator,
                    run_nodes = VectorNodePtrAllocator::construct_with_first_first_3::<
                        __wrap_iter<*mut *mut Statement>,
                        *mut *mut Statement,
                    >(
                        VectorStatementPtrAllocator::begin(&raw mut run),
                        VectorStatementPtrAllocator::end(&raw mut run)
                    )
                );
                if {
                    rt::temp!(t, VectorBinding);
                    Builder::escaping_bindings(t.p(), b, run_nodes, /* block_scoped_only= */ true);
                    !VectorBinding::empty(t.live())
                } {
                    break 'next;
                }
                let vars_escape: bool = {
                    rt::temp!(t, VectorBinding);
                    Builder::escaping_bindings(t.p(), b, run_nodes, /* block_scoped_only= */ false);
                    !VectorBinding::empty(t.live())
                };
                let t = Builder::tree(b);
                rt::object!(GenContext, gen_ = context_for_slot(b, &raw const slot, ctx));
                let mut cg = CodeGen::new(gen_);
                rt::object!(basic_string<i8>, how = <basic_string<i8>>::construct());
                let wrapper: *mut Statement;
                match Random::index(r, 8) {
                    0 | 1 => {
                        let counter = Builder::fresh_name(
                            b,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"i".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        {
                            rt::temp!(t_2, VectorStatementPtrAllocator);
                            wrapper = counted_loop(
                                t,
                                counter,
                                num(t, *(MUTATE_COUNTS.p() as *const f64).add(Random::index(r, 7))) as *mut Expression,
                                block(t, {
                                    VectorStatementPtrAllocator::construct_copy(t_2.p(), &raw const run);
                                    t_2.live()
                                }) as *mut Statement,
                            ) as *mut Statement;
                        }
                        <basic_string<i8>>::assign_str_2(how, c"loop".as_ptr());
                    }
                    2 => {
                        {
                            rt::temp!(t_2, VectorStatementPtrAllocator);
                            wrapper = if_(
                                t,
                                CodeGen::condition(&raw mut cg, 1),
                                block(t, {
                                    VectorStatementPtrAllocator::construct_copy(t_2.p(), &raw const run);
                                    t_2.live()
                                }) as *mut Statement,
                                std::ptr::null_mut::<Statement>(),
                            ) as *mut Statement;
                        }
                        <basic_string<i8>>::assign_str_2(how, c"if".as_ptr());
                    }
                    3 => {
                        {
                            rt::temp!(t_2, VectorStatementPtrAllocator);
                            rt::temp!(t_3, VectorStatementPtrAllocator);
                            VectorStatementPtrAllocator::construct_copy(t_2.p(), &raw const run);
                            wrapper = try_(
                                t,
                                t_2.live(),
                                Builder::fresh_name(
                                    b,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"e".as_ptr(),
                                        __size: 1,
                                        _of: std::marker::PhantomData,
                                    },
                                ),
                                {
                                    *t_3.p() = VectorStatementPtrAllocator::new();
                                    t_3.live()
                                },
                                std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                            ) as *mut Statement;
                        }
                        <basic_string<i8>>::assign_str_2(how, c"try".as_ptr());
                    }
                    4 => {
                        rt::scoped!(VectorStatementPtrAllocator, finalizer = VectorStatementPtrAllocator::new());
                        {
                            rt::temp!(t_2, VectorStatementPtrAllocator);
                            rt::temp!(t_3, VectorStatementPtrAllocator);
                            VectorStatementPtrAllocator::construct_copy(t_2.p(), &raw const run);
                            wrapper = try_(
                                t,
                                t_2.live(),
                                basic_string_view::<i8, CharTraitsI8>::new(),
                                {
                                    *t_3.p() = VectorStatementPtrAllocator::new();
                                    t_3.live()
                                },
                                &raw mut finalizer,
                            ) as *mut Statement;
                        }
                        <basic_string<i8>>::assign_str_2(how, c"try-finally".as_ptr());
                    }
                    5 => {
                        let label = Builder::fresh_name(
                            b,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"L".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        {
                            rt::temp!(t_2, VectorStatementPtrAllocator);
                            VectorStatementPtrAllocator::construct_copy(t_2.p(), &raw const run);
                            wrapper = labeled(t, label, block(t, t_2.live()) as *mut Statement) as *mut Statement;
                        }
                        <basic_string<i8>>::assign_str_2(how, c"label".as_ptr());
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
                            rt::temp!(t_2, VectorStringViewAllocator);
                            rt::temp!(t_3, VectorStatementPtrAllocator);
                            *t_2.p() = VectorStringViewAllocator::new();
                            arrow(
                                t,
                                t_2.live(),
                                {
                                    VectorStatementPtrAllocator::construct_copy(t_3.p(), &raw const run);
                                    t_3.live()
                                },
                                req.needs_async,
                            ) as *mut Expression
                        };
                        wrapper = expr_stmt(
                            t,
                            call(t, fn_, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0) as *mut Expression,
                        ) as *mut Statement;
                        <basic_string<i8>>::assign_str_2(how, c"iife".as_ptr());
                    }
                    _ => {
                        let e = Builder::fresh_name(
                            b,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"e".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        {
                            rt::temp!(t_2, VectorStatementPtrAllocator);
                            wrapper = for_of(
                                t,
                                VariableKind::Const,
                                e,
                                CodeGen::array_literal(&raw mut cg, 1),
                                block(t, {
                                    VectorStatementPtrAllocator::construct_copy(t_2.p(), &raw const run);
                                    t_2.live()
                                }) as *mut Statement,
                                false,
                            ) as *mut Statement;
                        }
                        <basic_string<i8>>::assign_str_2(how, c"for-of".as_ptr());
                    }
                }
                // Replace the run by the wrapper.
                VectorStatementPtrAllocator::erase_wrap_iter(
                    slot.list,
                    __wrap_iter::<*const *mut Statement>::from_ptr(
                        VectorStatementPtrAllocator::begin(slot.list).add(slot.index as isize),
                    ),
                    __wrap_iter::<*const *mut Statement>::from_ptr(
                        VectorStatementPtrAllocator::begin(slot.list)
                            .add(slot.index.wrapping_add(VectorStatementPtrAllocator::size(&raw const run)) as isize),
                    ),
                );
                Builder::invalidate(b);
                Builder::insert(b, &raw const slot, wrapper);
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    add_move(
                        t_5.p(),
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_str_move(t_3.p(), c"wrapped ".as_ptr(), {
                                        to_string_usize(t_2.p(), VectorStatementPtrAllocator::size(&raw const run));
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                c" statement(s) in ".as_ptr(),
                            );
                            t_4.live()
                        },
                        how,
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                return true;
            }
            attempt += 1;
        }
        false
    }
}

pub static MUTATE_COUNTS: rt::Const<[f64; 7]> = rt::Const::new([2.0, 3.0, 5.0, 1e01, 1e02, 1e03, 1e04]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapMutatorVtable {
    pub destroy: unsafe fn(*mut WrapMutator),
    pub delete: unsafe fn(*mut WrapMutator),
    pub description: unsafe fn(*const WrapMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut WrapMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const WrapMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut WrapMutator, i32, i32) -> bool,
}

pub static WRAP_MUTATOR_VTABLE: rt::Const<(rt::VTable<WrapMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WrapMutatorVtable {
        destroy: WrapMutator::destroy,
        delete: |p0| unsafe {
            WrapMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: WrapMutator::mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl Construct for WrapMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WrapMutator::construct(this) }
}

// --- Duplicate / Reorder
// ------------------------------------------------------------------

pub static DUPLICATE_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_duplicate_max_attempts() {
    Tunable::construct(
        DUPLICATE_MAX_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Duplicate.max_attempts".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"statement slots the Duplicate mutator tries before giving up".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicateMutator {
    pub base: Mutator,
}

impl DuplicateMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Duplicate".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::construct(
                this as *mut Mutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"duplicates a statement".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
                0.0,
                false,
                1,
            );
        }
        (*this).base.base.vptr = &raw const DUPLICATE_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::object!(VectorBuilderSlotAllocator, slots = Builder::statement_slots(b));
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(DUPLICATE_MAX_ATTEMPTS.p()) && !VectorBuilderSlotAllocator::empty(slots) {
            'next: {
                let slot = *VectorBuilderSlotAllocator::index(
                    slots,
                    Random::index(r, VectorBuilderSlotAllocator::size(slots)),
                );
                let s = BuilderSlot::statement(&raw const slot);
                if s.is_null() || is_directive(s) || is_lexical_declaration(s) {
                    break 'next;
                }
                if (*s).base.is::<{ FunctionDeclaration::KIND as u8 }>() {
                    // Duplicate function declarations are only fine in sloppy
                    // function/script scope.
                    rt::object!(BuilderContext, c = Builder::context_at_slot(b, &raw const slot));
                    let function_body = (*slot.owner).is::<{ BlockStatement::KIND as u8 }>()
                        && !Builder::parent_of(b, slot.owner).is_null()
                        && Node::is_function(Builder::parent_of(b, slot.owner));
                    if (*c).strict || !((*slot.owner).is::<{ Program::KIND as u8 }>() || function_body) {
                        break 'next;
                    }
                }
                let copy = Tree::clone_node::<Statement>(Builder::tree(b), s);
                let mut where_ = slot;
                where_.index = if Random::coin(r) {
                    slot.index.wrapping_add(1)
                } else {
                    Random::range(
                        r,
                        (slot.index as isize).wrapping_add(1),
                        VectorStatementPtrAllocator::size(slot.list) as isize,
                    ) as usize
                };
                Builder::insert(b, &raw const where_, copy);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    add_move_str(
                        t_6.p(),
                        {
                            add_move_move(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_move_str(
                                                t_4.p(),
                                                {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"duplicated ".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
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
                                    describe(t_5.p(), s as *mut Node);
                                    t_5.live()
                                },
                            );
                            t_2.live()
                        },
                        c"`".as_ptr(),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_6.live());
                }
                return true;
            }
            attempt += 1;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicateMutatorVtable {
    pub destroy: unsafe fn(*mut DuplicateMutator),
    pub delete: unsafe fn(*mut DuplicateMutator),
    pub description: unsafe fn(*const DuplicateMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut DuplicateMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const DuplicateMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut DuplicateMutator, i32, i32) -> bool,
}

pub static DUPLICATE_MUTATOR_VTABLE: rt::Const<(rt::VTable<DuplicateMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DuplicateMutatorVtable {
        destroy: DuplicateMutator::destroy,
        delete: |p0| unsafe {
            DuplicateMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: DuplicateMutator::mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl Construct for DuplicateMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { DuplicateMutator::construct(this) }
}

pub static REORDER_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_reorder_max_attempts() {
    Tunable::construct(
        REORDER_MAX_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Reorder.max_attempts".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"statement slots the Reorder mutator tries before giving up".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReorderMutator {
    pub base: Mutator,
}

impl ReorderMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Reorder".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::construct(
                this as *mut Mutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"swaps two adjacent statements".as_ptr(),
                    __size: 29,
                    _of: std::marker::PhantomData,
                },
                0.0,
                false,
                1,
            );
        }
        (*this).base.base.vptr = &raw const REORDER_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::object!(VectorBuilderSlotAllocator, slots = Builder::statement_slots(b));
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(REORDER_MAX_ATTEMPTS.p()) && !VectorBuilderSlotAllocator::empty(slots) {
            'next: {
                let slot = *VectorBuilderSlotAllocator::index(
                    slots,
                    Random::index(r, VectorBuilderSlotAllocator::size(slots)),
                );
                if slot.index.wrapping_add(1) >= VectorStatementPtrAllocator::size(slot.list) {
                    break 'next;
                }
                let a = *VectorStatementPtrAllocator::index(slot.list, slot.index);
                let c = *VectorStatementPtrAllocator::index(slot.list, slot.index.wrapping_add(1));
                if is_directive(a) || is_directive(c) {
                    break 'next;
                }
                // Do not move a declaration past a use of it (TDZ, undefined values).
                if {
                    let mut t = rt::room!([*mut Node; 1]);
                    rt::temp!(t_2, VectorNodePtrAllocator);
                    rt::temp!(t_5, VectorBinding);
                    let mut t_6 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_4, VectorNodePtrAllocator);
                    rt::temp!(t_3, VectorBinding);
                    Builder::escaping_bindings(
                        t_5.p(),
                        b,
                        {
                            VectorNodePtrAllocator::construct_from_initializer_list(
                                t_2.p(),
                                initializer_list::<*mut Node> {
                                    __begin: {
                                        t = [a as *mut Node];
                                        &raw const t
                                    } as *const *mut Node,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                        false,
                    );
                    uses(b, c as *mut Node, t_5.live())
                        || uses(b, a as *mut Node, {
                            Builder::escaping_bindings(
                                t_3.p(),
                                b,
                                {
                                    VectorNodePtrAllocator::construct_from_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Node> {
                                            __begin: {
                                                t_6 = [c as *mut Node];
                                                &raw const t_6
                                            } as *const *mut Node,
                                            __size: 1,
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
                swap_ref::<*mut Statement>(
                    VectorStatementPtrAllocator::index(slot.list, slot.index),
                    VectorStatementPtrAllocator::index(slot.list, slot.index.wrapping_add(1)),
                );
                Builder::invalidate(b);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    add_move_str(
                        t_4.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_2.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                c"swapped ".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        (*a).base.kind_name(),
                                    );
                                    t_2.live()
                                },
                                c" and ".as_ptr(),
                            );
                            t_3.live()
                        },
                        (*c).base.kind_name(),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_4.live());
                }
                return true;
            }
            attempt += 1;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReorderMutatorVtable {
    pub destroy: unsafe fn(*mut ReorderMutator),
    pub delete: unsafe fn(*mut ReorderMutator),
    pub description: unsafe fn(*const ReorderMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut ReorderMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const ReorderMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut ReorderMutator, i32, i32) -> bool,
}

pub static REORDER_MUTATOR_VTABLE: rt::Const<(rt::VTable<ReorderMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReorderMutatorVtable {
        destroy: ReorderMutator::destroy,
        delete: |p0| unsafe {
            ReorderMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: ReorderMutator::mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl Construct for ReorderMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ReorderMutator::construct(this) }
}

// --- Call mutator
// ------------------------------------------------------------------------

pub static CALL_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_call_max_attempts() {
    Tunable::construct(
        CALL_MAX_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Call.max_attempts".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"call/new expressions the Call mutator tries before giving up".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMutator {
    pub base: Mutator,
}

impl CallMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    /// Closest Fuzzilli counterpart: PropertyAccessorMutator (weight 1, shared
    /// with Expression), up to 3 simultaneous.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Call".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::construct(
                this as *mut Mutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"adds/removes/spreads arguments, swaps callees, call <-> new".as_ptr(),
                    __size: 59,
                    _of: std::marker::PhantomData,
                },
                0.5,
                false,
                3,
            );
        }
        (*this).base.base.vptr = &raw const CALL_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(candidates, VectorNodePtrAllocator);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<CallMutatorMutateClosure>(
                t.p(),
                CallMutatorMutateClosure { _empty: 0 },
            );
            Builder::collect(candidates, b, t.live());
        }
        let _candidates = rt::guard(candidates);
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(CALL_MAX_ATTEMPTS.p()) && !VectorNodePtrAllocator::empty(candidates) {
            'next: {
                let node = *VectorNodePtrAllocator::index(
                    candidates,
                    Random::index(r, VectorNodePtrAllocator::size(candidates)),
                );
                let parent = Builder::parent_of(b, node);
                if parent.is_null() {
                    break 'next;
                }
                if (*parent).is::<{ ChainExpression::KIND as u8 }>() {
                    break 'next;
                }
                rt::object!(GenContext, gen_ = context_for_node(b, node, ctx));
                let mut cg = CodeGen::new(gen_);
                let t = Builder::tree(b);
                let args: *mut VectorExpressionPtrAllocator = if (*node).is::<{ CallExpression::KIND as u8 }>() {
                    &raw mut (*Node::cast::<CallExpression>(node)).arguments
                } else {
                    &raw mut (*Node::cast::<NewExpression>(node)).arguments
                };
                let callee: *mut *mut Expression = if (*node).is::<{ CallExpression::KIND as u8 }>() {
                    &raw mut (*Node::cast::<CallExpression>(node)).callee
                } else {
                    &raw mut (*Node::cast::<NewExpression>(node)).callee
                };
                match Random::index(r, 6) {
                    0 | 1 => {
                        let at = Random::index(r, VectorExpressionPtrAllocator::size(args).wrapping_add(1));
                        VectorExpressionPtrAllocator::insert_move(
                            args,
                            __wrap_iter::<*const *mut Expression>::from_ptr(
                                VectorExpressionPtrAllocator::begin(args).add(at as isize),
                            ),
                            &mut CodeGen::value(&raw mut cg, JsType::Unknown, 1),
                        );
                        <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"added argument".as_ptr());
                    }
                    2 => {
                        if VectorExpressionPtrAllocator::empty(args) {
                            break 'next;
                        }
                        let at = Random::index(r, VectorExpressionPtrAllocator::size(args));
                        let old = *VectorExpressionPtrAllocator::index(args, at);
                        if (*old).base.is::<{ SpreadElement::KIND as u8 }>() {
                            break 'next;
                        }
                        {
                            let mut t_3 = rt::room!([*mut Expression; 1]);
                            rt::temp!(t_2, VectorExpressionPtrAllocator);
                            *VectorExpressionPtrAllocator::index(args, at) = if Random::coin(r) {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_3 = [old];
                                            &raw const t_3
                                        } as *const *mut Expression,
                                        __size: 1,
                                    },
                                );
                                spread(t, array(t, t_2.live()) as *mut Expression) as *mut Expression
                            } else {
                                CodeGen::value(&raw mut cg, JsType::Unknown, 1)
                            };
                        }
                        <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"replaced argument".as_ptr());
                    }
                    3 => {
                        let mut f = CodeGen::variable(&raw mut cg, JsType::Function);
                        if f.is_null() {
                            f = CodeGen::variable(&raw mut cg, JsType::Class);
                        }
                        if f.is_null() {
                            break 'next;
                        }
                        if (**callee).base.is::<{ Identifier::KIND as u8 }>()
                            && eq((*Node::cast::<Identifier>(*callee as *mut Node)).name, (*f).name)
                        {
                            break 'next;
                        }
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, basic_string<i8>);
                            add_str_move(t_3.p(), c"callee -> ".as_ptr(), {
                                <basic_string<i8>>::construct_with_t(t_2.p(), (*f).name, rt::zeroed!(allocator<i8>));
                                t_2.live()
                            });
                            <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_3.live());
                        }
                        *callee = f as *mut Expression;
                    }
                    4 => {
                        // call <-> new
                        if (*node).is::<{ CallExpression::KIND as u8 }>() {
                            if (**callee).base.is::<{ MemberExpression::KIND as u8 }>()
                                && (*Node::cast::<MemberExpression>(*callee as *mut Node)).optional
                            {
                                break 'next;
                            }
                            if (**callee).base.is::<{ ChainExpression::KIND as u8 }>()
                                || (**callee).base.is::<{ ArrowFunctionExpression::KIND as u8 }>()
                            {
                                break 'next;
                            }
                            let n: *mut NewExpression = {
                                rt::temp!(t_2, VectorExpressionPtrAllocator);
                                make(t, *callee, {
                                    VectorExpressionPtrAllocator::construct_copy(t_2.p(), args);
                                    t_2.live()
                                })
                            };
                            if replace_anchored(b, node, &raw mut (*n).base.base).is_null() {
                                break 'next;
                            }
                            <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"call -> new".as_ptr());
                        } else {
                            let c: *mut CallExpression = {
                                rt::temp!(t_2, VectorExpressionPtrAllocator);
                                call(t, *callee, {
                                    VectorExpressionPtrAllocator::construct_copy(t_2.p(), args);
                                    t_2.live()
                                })
                            };
                            if replace_anchored(b, node, &raw mut (*c).base.base).is_null() {
                                break 'next;
                            }
                            <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"new -> call".as_ptr());
                        }
                        return true;
                    }
                    _ => {
                        if !(*node).is::<{ CallExpression::KIND as u8 }>() {
                            break 'next;
                        }
                        // f(args) -> f.call(thisArg, args) / Reflect.apply
                        rt::object!(
                            new_args =
                                VectorExpressionPtrAllocator::construct_from_initializer_list(initializer_list::<
                                    *mut Expression,
                                > {
                                    __begin: &[CodeGen::object_like(&raw mut cg)] as *const [*mut Expression; 1]
                                        as *const *mut Expression,
                                    __size: 1
                                })
                        );
                        VectorExpressionPtrAllocator::insert_with_last(
                            new_args,
                            __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::end(
                                new_args,
                            )),
                            VectorExpressionPtrAllocator::begin(args),
                            VectorExpressionPtrAllocator::end(args),
                        );
                        let c = call_method(
                            t,
                            *callee,
                            if Random::coin(r) {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"call".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"bind".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                }
                            },
                            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(new_args)).0,
                        );
                        if replace_anchored(b, node, &raw mut (*c).base.base).is_null() {
                            break 'next;
                        }
                        <basic_string<i8>>::assign_str_2(&raw mut (*ctx).detail, c"call -> .call/.bind".as_ptr());
                        return true;
                    }
                }
                Builder::invalidate(b);
                return true;
            }
            attempt += 1;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMutatorMutateClosure {
    pub _empty: u8,
}

impl CallMutatorMutateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let c = Node::as_::<CallExpression, { CallExpression::KIND as u8 }>(n);
        if !c.is_null() {
            return !(*(*c).callee).base.is::<{ Super::KIND as u8 }>() && !(*c).optional;
        }
        (*n).is::<{ NewExpression::KIND as u8 }>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMutatorVtable {
    pub destroy: unsafe fn(*mut CallMutator),
    pub delete: unsafe fn(*mut CallMutator),
    pub description: unsafe fn(*const CallMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut CallMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const CallMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut CallMutator, i32, i32) -> bool,
}

pub static CALL_MUTATOR_VTABLE: rt::Const<(rt::VTable<CallMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallMutatorVtable {
        destroy: CallMutator::destroy,
        delete: |p0| unsafe {
            CallMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: CallMutator::mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl Construct for CallMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CallMutator::construct(this) }
}

impl minimize_command::Call<*mut Node, bool, 0, (), 0> for CallMutatorMutateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { CallMutatorMutateClosure::call(this, n) }
}

// --- Splice mutator
// ---------------------------------------------------------------------

pub static SPLICE_MIN_DONOR_NODES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_min_donor_nodes() {
    Tunable::construct(
        SPLICE_MIN_DONOR_NODES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Splice.min_donor_nodes".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        1024.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest AST nodes a donor statement must have to be spliced".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SPLICE_MAX_DONOR_NODES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_max_donor_nodes() {
    Tunable::construct(
        SPLICE_MAX_DONOR_NODES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Splice.max_donor_nodes".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        4e02,
        1.0,
        4096.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most AST nodes a donor statement may have to be spliced".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SPLICE_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_max_attempts() {
    Tunable::construct(
        SPLICE_MAX_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Splice.max_attempts".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"donor statements the Splice mutator tries before giving up".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SPLICE_SLOT_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_slot_attempts() {
    Tunable::construct(
        SPLICE_SLOT_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Splice.slot_attempts".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"insertion slots drawn to find one compatible with the donor statement".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SPLICE_ANY_TYPE_REWIRE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_any_type_rewire_chance() {
    Tunable::construct(
        SPLICE_ANY_TYPE_REWIRE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Splice.any_type_rewire_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability of rewiring an external input to a variable of any type when none of its type is visible"
                    .as_ptr(),
            __size: 100,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SPLICE_SLICE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_slice_chance() {
    Tunable::construct(
        SPLICE_SLICE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Splice.slice_chance".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of splicing earlier statements from the donor block that feed the spliced statement"
                .as_ptr(),
            __size: 95,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SPLICE_MAX_SLICE_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_max_slice_statements() {
    Tunable::construct(
        SPLICE_MAX_SLICE_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Splice.max_slice_statements".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most preceding statements from the donor block included in a slice".as_ptr(),
            __size: 66,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SPLICE_MUTATING_STATEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_mutating_statement_chance() {
    Tunable::construct(
        SPLICE_MUTATING_STATEMENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Splice.mutating_statement_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of including an earlier statement that uses or mutates a needed variable".as_ptr(),
            __size: 84,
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

impl SpliceMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    /// Fuzzilli: SpliceMutator, weight 2, up to 7 simultaneous.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Splice".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::construct(
                this as *mut Mutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"copies a statement from another program and rewires its inputs".as_ptr(),
                    __size: 62,
                    _of: std::marker::PhantomData,
                },
                2.0,
                true,
                7,
            );
        }
        (*this).base.base.vptr = &raw const SPLICE_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        if eq_x_const::<program::Program>((*ctx).partner, std::ptr::null_mut::<rt::c_void>()) {
            return false;
        }
        let r = Builder::rng(b);
        rt::scoped!(UniquePtrTree, donor_tree = program::Program::copy_tree((*ctx).partner.arrow()));
        let mut donor_rng = Random::fork(r);
        rt::object!(donor = Builder::construct(donor_tree.get(), &raw mut donor_rng));
        rt::local!(candidates, VectorNodePtrAllocator);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<SpliceMutatorMutateClosure>(
                t.p(),
                SpliceMutatorMutateClosure { donor },
            );
            Builder::collect(candidates, donor, t.live());
        }
        let _candidates = rt::guard(candidates);
        if VectorNodePtrAllocator::empty(candidates) {
            return false;
        }
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(SPLICE_MAX_ATTEMPTS.p()) {
            'next: {
                let donor_node = *VectorNodePtrAllocator::index(
                    candidates,
                    Random::index(r, VectorNodePtrAllocator::size(candidates)),
                );
                rt::object!(Requirements, req = analyze_requirements(donor_node));
                // Find a compatible insertion slot.
                let mut slot = BuilderSlot::new();
                let mut found = false;
                let mut i: i32 = 0;
                while i < Tunable::as_int(SPLICE_SLOT_ATTEMPTS.p()) {
                    slot = Builder::random_insertion_slot(b);
                    if !BuilderSlot::valid(&raw const slot) {
                        return false;
                    }
                    if {
                        rt::temp!(t, BuilderContext);
                        Builder::context_at_slot(t.p(), b, &raw const slot);
                        compatible(req, t.live())
                    } {
                        found = true;
                        break;
                    }
                    i += 1;
                }
                if !found {
                    break 'next;
                }
                if Self::splice(this, b, donor, Node::cast::<Statement>(donor_node), &raw const slot, ctx) {
                    return true;
                }
            }
            attempt += 1;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutatorMutateClosure {
    pub donor: *mut Builder,
}

impl SpliceMutatorMutateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        if !(*n).is_statement() {
            return false;
        }
        let s = Node::cast::<Statement>(n);
        if is_directive(s)
            || (*s).base.is::<{ EmptyStatement::KIND as u8 }>()
            || (*s).base.is::<{ BreakStatement::KIND as u8 }>()
            || (*s).base.is::<{ ContinueStatement::KIND as u8 }>()
            || (*s).base.is::<{ ReturnStatement::KIND as u8 }>()
            || (*s).base.is::<{ DebuggerStatement::KIND as u8 }>()
        {
            return false;
        }
        // Loop heads (`for (const e of ...)`) are declarations without
        // initializers: not statements on their own.
        if (*s).base.is::<{ VariableDeclaration::KIND as u8 }>() {
            let parent = Builder::parent_of((*this).donor, n);
            if !parent.is_null()
                && ((*parent).is::<{ ForStatement::KIND as u8 }>()
                    || (*parent).is::<{ ForInStatement::KIND as u8 }>()
                    || (*parent).is::<{ ForOfStatement::KIND as u8 }>())
            {
                return false;
            }
        }
        // Code using a private name of its class cannot leave it.
        if uses_private_name_of_enclosing_class(n) {
            return false;
        }
        let size = count_nodes(n);
        let min_nodes = Tunable::as_int(SPLICE_MIN_DONOR_NODES.p()) as usize;
        let max_nodes = Tunable::as_int(SPLICE_MAX_DONOR_NODES.p()) as usize;
        size >= min_nodes && size <= max_nodes
    }
}

impl SpliceMutator {
    #[inline]
    pub unsafe fn splice(
        this: *mut Self,
        b: *mut Builder,
        donor: *mut Builder,
        donor_stmt: *mut Statement,
        slot: *const BuilderSlot,
        ctx: *mut MutationContext,
    ) -> bool {
        let r = Builder::rng(b);
        let mut t = Builder::tree(b);
        let donor_scopes = Builder::scopes(donor);
        rt::object!(
            slice = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
                __begin: &[donor_stmt] as *const [*mut Statement; 1] as *const *mut Statement,
                __size: 1
            })
        );
        let max_extra = Tunable::as_int(SPLICE_MAX_SLICE_STATEMENTS.p());
        if max_extra > 0 && Random::chance(r, Tunable::call(SPLICE_SLICE_CHANCE.p())) {
            let donor_slot = Builder::slot_of(donor, donor_stmt);
            if BuilderSlot::valid(&raw const donor_slot) && donor_slot.index > 0 {
                rt::object!(BuilderContext, dest_ctx = Builder::context_at_slot(b, slot));
                let max_nodes = Tunable::as_int(SPLICE_MAX_DONOR_NODES.p()) as usize;
                let mut idx = donor_slot.index;
                while idx > 0 && (VectorStatementPtrAllocator::size(slice) as i32).wrapping_sub(1) < max_extra {
                    rt::scoped!(FlatHashSetNode, slice_nodes = FlatHashSetNode::new());
                    for s in rt::values(
                        VectorStatementPtrAllocator::begin(slice).__i,
                        VectorStatementPtrAllocator::end(slice).__i,
                    ) {
                        walk::<SpliceMutatorSpliceClosure, SpliceMutatorSpliceClosure>(
                            s as *mut Node,
                            &mut SpliceMutatorSpliceClosure { slice_nodes: &raw mut slice_nodes },
                        );
                    }
                    rt::scoped!(FlatHashSetBinding_2, needed = FlatHashSetBinding_2::new());
                    for s in rt::values(
                        VectorStatementPtrAllocator::begin(slice).__i,
                        VectorStatementPtrAllocator::end(slice).__i,
                    ) {
                        walk::<SpliceMutatorSpliceClosure_2, SpliceMutatorSpliceClosure_2>(
                            s as *mut Node,
                            &mut SpliceMutatorSpliceClosure_2 {
                                donor_scopes,
                                slice_nodes: &raw mut slice_nodes,
                                needed: &raw mut needed,
                            },
                        );
                    }
                    if raw_hash_set::<FlatHashSetPolicy<*mut Binding>>::empty(&raw const needed.base) {
                        break;
                    }
                    idx -= 1;
                    let prev = *VectorStatementPtrAllocator::index(donor_slot.list, idx);
                    if is_directive(prev)
                        || (*prev).base.is::<{ EmptyStatement::KIND as u8 }>()
                        || (*prev).base.is::<{ BreakStatement::KIND as u8 }>()
                        || (*prev).base.is::<{ ContinueStatement::KIND as u8 }>()
                        || (*prev).base.is::<{ ReturnStatement::KIND as u8 }>()
                        || (*prev).base.is::<{ DebuggerStatement::KIND as u8 }>()
                    {
                        continue;
                    }
                    let vd = Node::as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(prev as *mut Node);
                    if !vd.is_null() {
                        if matches!((*vd).declaration_kind, VariableKind::Using | VariableKind::AwaitUsing) {
                            continue;
                        }
                    }
                    if {
                        rt::temp!(t_2, Requirements);
                        uses_private_name_of_enclosing_class(prev as *mut Node)
                            || count_nodes(prev as *const Node) > max_nodes
                            || !compatible(
                                {
                                    analyze_requirements(t_2.p(), prev as *mut Node);
                                    t_2.live()
                                },
                                dest_ctx,
                            )
                    } {
                        continue;
                    }
                    let mut declares_needed = false;
                    let mut uses_needed = false;
                    walk::<SpliceMutatorSpliceClosure_3, SpliceMutatorSpliceClosure_3>(
                        prev as *mut Node,
                        &mut SpliceMutatorSpliceClosure_3 {
                            donor_scopes,
                            needed: &raw mut needed,
                            declares_needed: &raw mut declares_needed,
                            uses_needed: &raw mut uses_needed,
                        },
                    );
                    if declares_needed
                        || (uses_needed && Random::chance(r, Tunable::call(SPLICE_MUTATING_STATEMENT_CHANCE.p())))
                    {
                        VectorStatementPtrAllocator::insert(
                            slice,
                            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(slice)),
                            &raw const prev,
                        );
                    }
                }
            }
        }
        // Nodes inside the donor slice.
        rt::scoped!(FlatHashSetNode, inside = FlatHashSetNode::new());
        for s in rt::values(VectorStatementPtrAllocator::begin(slice).__i, VectorStatementPtrAllocator::end(slice).__i)
        {
            walk::<SpliceMutatorSpliceClosure_4, SpliceMutatorSpliceClosure_4>(
                s as *mut Node,
                &mut SpliceMutatorSpliceClosure_4 { inside: &raw mut inside },
            );
        }
        // Clone and map donor nodes to clone nodes.
        rt::scoped!(VectorStatementPtrAllocator, clones = VectorStatementPtrAllocator::new());
        VectorStatementPtrAllocator::reserve(&raw mut clones, VectorStatementPtrAllocator::size(slice));
        rt::scoped!(FlatHashMapNode, to_clone = FlatHashMapNode::new());
        let mut total_nodes: usize = 0;
        for s in rt::values(VectorStatementPtrAllocator::begin(slice).__i, VectorStatementPtrAllocator::end(slice).__i)
        {
            let clone = Tree::clone_node::<Statement>(t, s);
            VectorStatementPtrAllocator::push_back(&raw mut clones, clone);
            parallel_walk::<SpliceMutatorSpliceClosure_6>(
                s as *mut Node,
                clone as *mut Node,
                &mut SpliceMutatorSpliceClosure_6 { to_clone: &raw mut to_clone },
            );
            total_nodes = total_nodes.wrapping_add(count_nodes(s as *const Node));
        }
        // Classify bindings touched by the donor. They are collected in the
        // order of their first occurrence in the (source-ordered) walk so that
        // the renaming below is deterministic for a given seed.
        rt::scoped!(VectorBinding, internal = VectorBinding::new());
        rt::scoped!(VectorBinding, external = VectorBinding::new());
        rt::scoped!(FlatHashSetBinding_2, seen = FlatHashSetBinding_2::new());
        for s in rt::values(VectorStatementPtrAllocator::begin(slice).__i, VectorStatementPtrAllocator::end(slice).__i)
        {
            walk::<SpliceMutatorSpliceClosure_5, SpliceMutatorSpliceClosure_5>(
                s as *mut Node,
                &mut SpliceMutatorSpliceClosure_5 {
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
        Builder::reserve_names(b, ScopeAnalysis::all_names(donor_scopes));
        let dest_names = ScopeAnalysis::all_names(Builder::scopes(b));
        rt::object!(
            FlatHashSetStringView,
            used_names = FlatHashSetStringView::construct_2::<
                RawHashSetConstIteratorStringView,
                *const StringHash,
                *const StringEq,
                *const AllocatorStringViewBasicStringView,
                false,
            >(
                raw_hash_set::<FlatHashSetPolicyStringView>::begin_const::<basic_string_view<i8, CharTraitsI8>>(
                    dest_names as *const raw_hash_set<FlatHashSetPolicyStringView>
                ),
                raw_hash_set::<FlatHashSetPolicyStringView>::end_const::<basic_string_view<i8, CharTraitsI8>>(
                    dest_names as *const raw_hash_set<FlatHashSetPolicyStringView>
                ),
                0,
                &rt::zeroed!(StringHash),
                &rt::zeroed!(StringEq),
                &rt::zeroed!(AllocatorStringViewBasicStringView)
            )
        );
        rt::object!(VectorVariableAllocator, visible = Builder::visible_at_slot(b, slot));
        let rename = SpliceMutatorSpliceClosure_7 { t: &raw mut t, to_clone: &raw mut to_clone };
        let mut renamed: i32 = 0;
        let mut rewired: i32 = 0;
        let mut declared: i32 = 0;
        for binding in
            rt::values(VectorBinding::begin(&raw mut internal).__i, VectorBinding::end(&raw mut internal).__i)
        {
            if eq(
                (*binding).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arguments".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                continue;
            }
            if raw_hash_set::<FlatHashSetPolicyStringView>::count::<
                basic_string_view<i8, CharTraitsI8>,
                basic_string_view<i8, CharTraitsI8>,
                FlatHashSetPolicyStringView,
                StringHash,
            >(used_names as *const raw_hash_set<FlatHashSetPolicyStringView>, &raw const (*binding).name)
                != 0
            {
                let fresh = Builder::fresh_name(b, (*binding).name);
                SpliceMutatorSpliceClosure_7::call(&raw const rename, binding, fresh);
                raw_hash_set::<FlatHashSetPolicyStringView>::insert_2(
                    used_names as *mut raw_hash_set<FlatHashSetPolicyStringView>,
                    fresh,
                );
                renamed = renamed.wrapping_add(1);
            } else {
                raw_hash_set::<FlatHashSetPolicyStringView>::insert_2(
                    used_names as *mut raw_hash_set<FlatHashSetPolicyStringView>,
                    (*binding).name,
                );
            }
        }
        rt::scoped!(VectorStatementPtrAllocator, prologue = VectorStatementPtrAllocator::new());
        for binding in
            rt::values(VectorBinding::begin(&raw mut external).__i, VectorBinding::end(&raw mut external).__i)
        {
            if eq(
                (*binding).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arguments".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                continue;
            }
            let type_ = Builder::guess_type_binding(donor, binding);
            rt::scoped!(VectorVariablePtrAllocator, options = VectorVariablePtrAllocator::new());
            for v in rt::each(VectorVariableAllocator::begin(visible).__i, VectorVariableAllocator::end(visible).__i) {
                if eq(
                    (*v).name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"arguments".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    continue;
                }
                if (*binding).assigned && (*v).is_constant {
                    continue;
                }
                if matches!(type_, JsType::Unknown) || (*v).type_ == type_ {
                    VectorVariablePtrAllocator::push_back_move_move(&raw mut options, v);
                }
            }
            if VectorVariablePtrAllocator::empty(&raw const options)
                && Random::chance(r, Tunable::call(SPLICE_ANY_TYPE_REWIRE_CHANCE.p()))
            {
                for v in
                    rt::each(VectorVariableAllocator::begin(visible).__i, VectorVariableAllocator::end(visible).__i)
                {
                    if eq(
                        (*v).name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"arguments".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) || ((*binding).assigned && (*v).is_constant)
                    {
                        continue;
                    }
                    VectorVariablePtrAllocator::push_back_move_move(&raw mut options, v);
                }
            }
            if !VectorVariablePtrAllocator::empty(&raw const options) {
                let choice = *VectorVariablePtrAllocator::index(
                    &raw mut options,
                    Random::index(r, VectorVariablePtrAllocator::size(&raw const options)),
                );
                SpliceMutatorSpliceClosure_7::call(&raw const rename, binding, (*choice).name);
                rewired = rewired.wrapping_add(1);
            } else {
                // Declare a stand-in before the spliced statement.
                let name: basic_string_view<i8, CharTraitsI8> = if raw_hash_set::<FlatHashSetPolicyStringView>::count::<
                    basic_string_view<i8, CharTraitsI8>,
                    basic_string_view<i8, CharTraitsI8>,
                    FlatHashSetPolicyStringView,
                    StringHash,
                >(
                    used_names as *const raw_hash_set<FlatHashSetPolicyStringView>,
                    &raw const (*binding).name,
                ) != 0
                {
                    Builder::fresh_name(b, (*binding).name)
                } else {
                    Tree::intern(t, (*binding).name)
                };
                raw_hash_set::<FlatHashSetPolicyStringView>::insert_2(
                    used_names as *mut raw_hash_set<FlatHashSetPolicyStringView>,
                    name,
                );
                if !eq(name, (*binding).name) {
                    SpliceMutatorSpliceClosure_7::call(&raw const rename, binding, name);
                }
                rt::object!(GenContext, gen_ = context_for_slot(b, slot, ctx));
                let mut cg = CodeGen::new(gen_);
                VectorStatementPtrAllocator::push_back_move_move(
                    &raw mut prologue,
                    let_(t, name, CodeGen::literal(&raw mut cg, type_)) as *mut Statement,
                );
                declared = declared.wrapping_add(1);
            }
        }
        for c in rt::values(
            VectorStatementPtrAllocator::begin(&raw mut clones).__i,
            VectorStatementPtrAllocator::end(&raw mut clones).__i,
        ) {
            VectorStatementPtrAllocator::push_back(&raw mut prologue, c);
        }
        Builder::insert_all(b, slot, &raw const prologue);
        {
            rt::temp!(t_2, basic_string<i8>);
            string_printf(
                t_2.p(),
                c"spliced %s (%zu stmts, %zu nodes; %d renamed, %d rewired, %d declared)".as_ptr(),
                rt::va!(
                    (*donor_stmt).base.kind_name(),
                    VectorStatementPtrAllocator::size(slice),
                    total_nodes,
                    renamed,
                    rewired,
                    declared
                ),
            );
            <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_2.live());
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutatorSpliceClosure {
    pub slice_nodes: *mut FlatHashSetNode,
}

impl SpliceMutatorSpliceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        raw_hash_set::<FlatHashSetPolicy<*const Node>>::insert::<*mut Node>(
            (*this).slice_nodes as *mut raw_hash_set<FlatHashSetPolicy<*const Node>>,
            &raw const n,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutatorSpliceClosure_2 {
    pub donor_scopes: *mut ScopeAnalysis,
    pub slice_nodes: *mut FlatHashSetNode,
    pub needed: *mut FlatHashSetBinding_2,
}

impl SpliceMutatorSpliceClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(n);
        if !id.is_null() {
            let binding = ScopeAnalysis::binding_of((*this).donor_scopes, id);
            if !binding.is_null()
                && !eq(
                    (*binding).name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"arguments".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                let mut declared_in_slice = false;
                for d in rt::values(
                    VectorIdentifier::begin(&raw mut (*binding).declarations).__i,
                    VectorIdentifier::end(&raw mut (*binding).declarations).__i,
                ) {
                    if raw_hash_set::<FlatHashSetPolicy<*const Node>>::count::<
                        *mut Identifier,
                        (),
                        (),
                        HashEqHash<*const Node>,
                    >(
                        (*this).slice_nodes as *const raw_hash_set<FlatHashSetPolicy<*const Node>>, &raw const d
                    ) != 0
                    {
                        declared_in_slice = true;
                        break;
                    }
                }
                if !declared_in_slice {
                    raw_hash_set::<FlatHashSetPolicy<*mut Binding>>::insert_2(
                        (*this).needed as *mut raw_hash_set<FlatHashSetPolicy<*mut Binding>>,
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
pub struct SpliceMutatorSpliceClosure_3 {
    pub donor_scopes: *mut ScopeAnalysis,
    pub needed: *mut FlatHashSetBinding_2,
    pub declares_needed: *mut bool,
    pub uses_needed: *mut bool,
}

impl SpliceMutatorSpliceClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(n);
        if !id.is_null() {
            let binding = ScopeAnalysis::binding_of((*this).donor_scopes, id);
            if !binding.is_null()
                && raw_hash_set::<FlatHashSetPolicy<*mut Binding>>::count::<
                    *mut Binding,
                    (),
                    (),
                    HashEqHash<*mut Binding>,
                >(
                    (*this).needed as *const raw_hash_set<FlatHashSetPolicy<*mut Binding>>, &raw const binding
                ) != 0
            {
                if !eq_wrap_iter::<*mut Identifier>(
                    find_ptr___wrap_iter_2::<*mut *mut Identifier, *mut Identifier, *mut Identifier>(
                        VectorIdentifier::begin(&raw mut (*binding).declarations),
                        VectorIdentifier::end(&raw mut (*binding).declarations),
                        &raw const id,
                    ),
                    VectorIdentifier::end(&raw mut (*binding).declarations),
                ) {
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
pub struct SpliceMutatorSpliceClosure_4 {
    pub inside: *mut FlatHashSetNode,
}

impl SpliceMutatorSpliceClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        raw_hash_set::<FlatHashSetPolicy<*const Node>>::insert::<*mut Node>(
            (*this).inside as *mut raw_hash_set<FlatHashSetPolicy<*const Node>>,
            &raw const n,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutatorSpliceClosure_6 {
    pub to_clone: *mut FlatHashMapNode,
}

impl SpliceMutatorSpliceClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *mut Node, c: *mut Node) {
        *RawHashMapNode::index_key_2::<*mut Node>((*this).to_clone as *mut RawHashMapNode, &raw const a) = c;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutatorSpliceClosure_5 {
    pub donor_scopes: *mut ScopeAnalysis,
    pub seen: *mut FlatHashSetBinding_2,
    pub inside: *mut FlatHashSetNode,
    pub internal: *mut VectorBinding,
    pub external: *mut VectorBinding,
}

impl SpliceMutatorSpliceClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(n);
        if !id.is_null() {
            let binding = ScopeAnalysis::binding_of((*this).donor_scopes, id);
            if binding.is_null()
                || !raw_hash_set::<FlatHashSetPolicy<*mut Binding>>::insert_2(
                    (*this).seen as *mut raw_hash_set<FlatHashSetPolicy<*mut Binding>>,
                    binding,
                )
                .second
            {
                return true;
            }
            let mut declared_inside = false;
            for d in rt::values(
                VectorIdentifier::begin(&raw mut (*binding).declarations).__i,
                VectorIdentifier::end(&raw mut (*binding).declarations).__i,
            ) {
                if raw_hash_set::<FlatHashSetPolicy<*const Node>>::count::<
                    *mut Identifier,
                    (),
                    (),
                    HashEqHash<*const Node>,
                >((*this).inside as *const raw_hash_set<FlatHashSetPolicy<*const Node>>, &raw const d)
                    != 0
                {
                    declared_inside = true;
                }
            }
            VectorBinding::push_back(if declared_inside { (*this).internal } else { (*this).external }, binding);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutatorSpliceClosure_7 {
    pub t: *mut *mut Tree,
    pub to_clone: *mut FlatHashMapNode,
}

impl SpliceMutatorSpliceClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self, binding: *mut Binding, new_name: basic_string_view<i8, CharTraitsI8>) {
        let interned = Tree::intern(*(*this).t, new_name);
        for d in rt::values(
            VectorIdentifier::begin(&raw mut (*binding).declarations).__i,
            VectorIdentifier::end(&raw mut (*binding).declarations).__i,
        ) {
            let it = RawHashSetNode::find::<
                *mut Identifier,
                map_slot_type<*const Node, *mut Node>,
                (),
                (),
                HashEqHash<*const Node>,
            >(&raw mut (*(*this).to_clone).base.base, &raw const d);
            if ne::<FlatHashMapPolicy<*const Node, *mut Node>, map_slot_type<*const Node, *mut Node>>(
                &raw const it,
                &RawHashSetNode::end::<map_slot_type<*const Node, *mut Node>>(&raw mut (*(*this).to_clone).base.base),
            ) {
                (*Node::cast::<Identifier>(
                    (*RawHashSetIteratorNodePtrFlatHashMapPolicy::arrow(&raw const it)).second,
                ))
                .name = interned;
            }
        }
        for ref_ in rt::values(
            VectorIdentifier::begin(&raw mut (*binding).references).__i,
            VectorIdentifier::end(&raw mut (*binding).references).__i,
        ) {
            let it = RawHashSetNode::find::<
                *mut Identifier,
                map_slot_type<*const Node, *mut Node>,
                (),
                (),
                HashEqHash<*const Node>,
            >(&raw mut (*(*this).to_clone).base.base, &raw const ref_);
            if ne::<FlatHashMapPolicy<*const Node, *mut Node>, map_slot_type<*const Node, *mut Node>>(
                &raw const it,
                &RawHashSetNode::end::<map_slot_type<*const Node, *mut Node>>(&raw mut (*(*this).to_clone).base.base),
            ) {
                (*Node::cast::<Identifier>(
                    (*RawHashSetIteratorNodePtrFlatHashMapPolicy::arrow(&raw const it)).second,
                ))
                .name = interned;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutatorVtable {
    pub destroy: unsafe fn(*mut SpliceMutator),
    pub delete: unsafe fn(*mut SpliceMutator),
    pub description: unsafe fn(*const SpliceMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut SpliceMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const SpliceMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut SpliceMutator, i32, i32) -> bool,
}

pub static SPLICE_MUTATOR_VTABLE: rt::Const<(rt::VTable<SpliceMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpliceMutatorVtable {
        destroy: SpliceMutator::destroy,
        delete: |p0| unsafe {
            SpliceMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: SpliceMutator::mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl Construct for SpliceMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SpliceMutator::construct(this) }
}

impl minimize_command::Call<*mut Node, bool, 0, (), 0> for SpliceMutatorMutateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { SpliceMutatorMutateClosure::call(this, n) }
}

impl Call_2 for SpliceMutatorSpliceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { SpliceMutatorSpliceClosure::call(this, n) }
}

impl Call_2 for SpliceMutatorSpliceClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { SpliceMutatorSpliceClosure_2::call(this, n) }
}

impl Call_2 for SpliceMutatorSpliceClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { SpliceMutatorSpliceClosure_3::call(this, n) }
}

impl Call_2 for SpliceMutatorSpliceClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { SpliceMutatorSpliceClosure_4::call(this, n) }
}

impl Call_2 for SpliceMutatorSpliceClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { SpliceMutatorSpliceClosure_5::call(this, n) }
}

// --- Combine mutator
// -----------------------------------------------------------------------

pub static COMBINE_IIFE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_iife_chance() {
    Tunable::construct(
        COMBINE_IIFE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Combine.iife_chance".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of merging the partner program as an IIFE rather than flat at the top level".as_ptr(),
            __size: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COMBINE_SLOT_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_slot_attempts() {
    Tunable::construct(
        COMBINE_SLOT_ATTEMPTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Combine.slot_attempts".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"insertion slots drawn to find one whose strictness suits the partner program".as_ptr(),
            __size: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COMBINE_IIFE_AT_END_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_iife_at_end_chance() {
    Tunable::construct(
        COMBINE_IIFE_AT_END_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Combine.iife_at_end_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the IIFE goes at the end of the program rather than at a random slot".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COMBINE_FLAT_AT_END_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_flat_at_end_chance() {
    Tunable::construct(
        COMBINE_FLAT_AT_END_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"mutators.Combine.flat_at_end_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the flat merge is appended at the end rather than at a random top-level index"
                .as_ptr(),
            __size: 94,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineMutator {
    pub base: Mutator,
}

impl CombineMutator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }

    /// Fuzzilli: CombineMutator, weight 1, one program per application.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Combine".as_ptr(), rt::zeroed!(allocator<i8>));
            Mutator::construct(
                this as *mut Mutator,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"merges another whole program in (as an IIFE or flat with renaming)".as_ptr(),
                    __size: 66,
                    _of: std::marker::PhantomData,
                },
                1.0,
                true,
                1,
            );
        }
        (*this).base.base.vptr = &raw const COMBINE_MUTATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        if eq_x_const::<program::Program>((*ctx).partner, std::ptr::null_mut::<rt::c_void>()) {
            return false;
        }
        let r = Builder::rng(b);
        rt::scoped!(UniquePtrTree, donor_tree = program::Program::copy_tree((*ctx).partner.arrow()));
        let mut donor_rng = Random::fork(r);
        rt::object!(donor = Builder::construct(donor_tree.get(), &raw mut donor_rng));
        let donor_root = Builder::root(donor);
        if VectorStatementPtrAllocator::empty(&raw const (*donor_root).body) {
            return false;
        }
        rt::object!(Requirements, req = analyze_requirements(donor_root as *mut Node));
        let t = Builder::tree(b);
        if Random::chance(r, Tunable::call(COMBINE_IIFE_CHANCE.p())) {
            // IIFE: `(function() { <donor> })();` at a random insertion slot.
            let mut slot = BuilderSlot::new();
            let mut found = false;
            let mut i: i32 = 0;
            while i < Tunable::as_int(COMBINE_SLOT_ATTEMPTS.p()) {
                {
                    slot = if Random::chance(r, Tunable::call(COMBINE_IIFE_AT_END_CHANCE.p())) {
                        BuilderSlot {
                            list: &raw mut (*Builder::root(b)).body,
                            index: VectorStatementPtrAllocator::size(&raw const (*Builder::root(b)).body),
                            owner: Builder::root(b) as *mut Node,
                        }
                    } else {
                        Builder::random_insertion_slot(b)
                    };
                    if !BuilderSlot::valid(&raw const slot) {
                        return false;
                    }
                    rt::object!(BuilderContext, c = Builder::context_at_slot(b, &raw const slot));
                    if !(*req).needs_sloppy || !(*c).strict {
                        found = true;
                        break;
                    }
                }
                i += 1;
            }
            if !found {
                return false;
            }
            rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
            VectorStatementPtrAllocator::reserve(
                &raw mut body,
                VectorStatementPtrAllocator::size(&raw const (*donor_root).body),
            );
            for s in rt::values(
                VectorStatementPtrAllocator::begin(&raw mut (*donor_root).body).__i,
                VectorStatementPtrAllocator::end(&raw mut (*donor_root).body).__i,
            ) {
                VectorStatementPtrAllocator::push_back_move_move(&raw mut body, Tree::clone_node::<Statement>(t, s));
            }
            let fn_ = function(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
                false,
                false,
            ) as *mut Expression;
            Builder::insert(
                b,
                &raw const slot,
                expr_stmt(t, call(t, fn_, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0) as *mut Expression)
                    as *mut Statement,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                string_printf(
                    t_2.p(),
                    c"combined as IIFE (%zu statements)".as_ptr(),
                    rt::va!(VectorStatementPtrAllocator::size(&raw const (*donor_root).body)),
                );
                <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_2.live());
            }
            return true;
        }
        // Flat merge into the top level, renaming clashing top-level bindings.
        if (*req).needs_sloppy && (*Builder::root(b)).strict {
            return false;
        }
        let donor_scopes = Builder::scopes(donor);
        Builder::reserve_names(b, ScopeAnalysis::all_names(donor_scopes));
        let dest_names = ScopeAnalysis::all_names(Builder::scopes(b));
        let mut renamed: i32 = 0;
        rt::scoped!(VectorBinding, clashing = VectorBinding::new());
        let range = &raw mut (*ScopeAnalysis::root(donor_scopes)).bindings;
        for binding in rt::values(VectorBinding::begin(range).__i, VectorBinding::end(range).__i) {
            if raw_hash_set::<FlatHashSetPolicyStringView>::count::<
                basic_string_view<i8, CharTraitsI8>,
                basic_string_view<i8, CharTraitsI8>,
                FlatHashSetPolicyStringView,
                StringHash,
            >(dest_names as *const raw_hash_set<FlatHashSetPolicyStringView>, &raw const (*binding).name)
                != 0
            {
                VectorBinding::push_back(&raw mut clashing, binding);
            }
        }
        for binding in
            rt::values(VectorBinding::begin(&raw mut clashing).__i, VectorBinding::end(&raw mut clashing).__i)
        {
            rename_binding(donor_tree.get(), binding, Builder::fresh_name(b, (*binding).name));
            renamed = renamed.wrapping_add(1);
        }
        rt::scoped!(VectorStatementPtrAllocator, statements = VectorStatementPtrAllocator::new());
        for s in rt::values(
            VectorStatementPtrAllocator::begin(&raw mut (*donor_root).body).__i,
            VectorStatementPtrAllocator::end(&raw mut (*donor_root).body).__i,
        ) {
            if is_directive(s) {
                continue;
            }
            VectorStatementPtrAllocator::push_back_move_move(&raw mut statements, Tree::clone_node::<Statement>(t, s));
        }
        if VectorStatementPtrAllocator::empty(&raw const statements) {
            return false;
        }
        let dest = &raw mut (*Builder::root(b)).body;
        let mut first: usize = 0;
        while first < VectorStatementPtrAllocator::size(dest)
            && is_directive(*VectorStatementPtrAllocator::index(dest, first))
        {
            first += 1;
        }
        let index: usize = if Random::chance(r, Tunable::call(COMBINE_FLAT_AT_END_CHANCE.p())) {
            VectorStatementPtrAllocator::size(dest)
        } else {
            Random::range(r, first as isize, VectorStatementPtrAllocator::size(dest) as isize) as usize
        };
        let mut slot = BuilderSlot { list: dest, index, owner: Builder::root(b) as *mut Node };
        Builder::insert_all(b, &raw const slot, &raw const statements);
        {
            rt::temp!(t_2, basic_string<i8>);
            string_printf(
                t_2.p(),
                c"combined flat (%zu statements, %d renamed)".as_ptr(),
                rt::va!(VectorStatementPtrAllocator::size(&raw const statements), renamed),
            );
            <basic_string<i8>>::assign_move(&raw mut (*ctx).detail, t_2.live());
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineMutatorVtable {
    pub destroy: unsafe fn(*mut CombineMutator),
    pub delete: unsafe fn(*mut CombineMutator),
    pub description: unsafe fn(*const CombineMutator) -> basic_string_view<i8, CharTraitsI8>,
    pub mutate: unsafe fn(*mut CombineMutator, *mut Builder, *mut MutationContext) -> bool,
    pub runtime_assisted: unsafe fn(*const CombineMutator) -> bool,
    pub set_insert_counts: unsafe fn(*mut CombineMutator, i32, i32) -> bool,
}

pub static COMBINE_MUTATOR_VTABLE: rt::Const<(rt::VTable<CombineMutatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CombineMutatorVtable {
        destroy: CombineMutator::destroy,
        delete: |p0| unsafe {
            CombineMutator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Mutator::description(p0 as *const Mutator) },
        mutate: CombineMutator::mutate,
        runtime_assisted: |p0| unsafe { Mutator::runtime_assisted(p0 as *const Mutator) },
        set_insert_counts: |p0, p1, p2| unsafe { Mutator::set_insert_counts(p0 as *mut Mutator, p1, p2) },
    },
},));

impl Construct for CombineMutator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CombineMutator::construct(this) }
}

impl MutatorSet {
    // --- MutatorSet
    // ------------------------------------------------------------------------------

    pub unsafe fn create_default() -> UniquePtrMutatorSet {
        rt::scoped!(UniquePtrMutatorSet, set = make_unique::<Self>(Self::new()));
        let add = MutatorSetCreateDefaultClosure { set: &raw mut set };
        // Fuzzilli: CodeGenMutator, weight 2, 1-3 insertion points per
        // application, each with about five instructions' worth of new code
        // (defaultCodeGenerationAmount) = 1-3 generator outputs here.
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrInsertMutator, InsertMutator>(
                &mut rt::scoped(make_unique_0(
                    rt::literal(b"CodeGen\0"),
                    rt::literal(b"inserts freshly generated statements\0"),
                    &mut 2,
                    &mut rt::scoped(VectorStringAllocator::new()).0,
                    &mut false,
                    /* min_count= */ &mut 1,
                    /* extra_count= */ &mut 2,
                    /* at_top= */ &mut false,
                    /* max_simultaneous= */ &mut 3,
                ))
                .0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrExploreMutator, ExploreMutator>(
                &mut rt::scoped(make_unique_2::<ExploreMutator>()).0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrProbingMutator, ProbingMutator>(
                &mut rt::scoped(make_unique_2::<ProbingMutator>()).0,
            ),
        );
        // Weight 0: never picked at random; the worker applies it to the parent of
        // every mutation chain so that the mutators have fresh values to work with
        // (10-15 values, like Fuzzilli's buildPrefix()). Only generators that
        // cannot throw, in a context that makes CodeGen produce values that cannot
        // throw: an exception in the prefix would fail every mutant of the chain.
        rt::local!(prefix_generators, VectorStringAllocator);
        {
            rt::temp!(t, [basic_string<i8>; 12]);
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a, c"IntegerDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(1), c"FloatDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(2), c"StringDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(3), c"BooleanDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(4), c"BigIntDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(5), c"RegExpDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(6), c"SymbolDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(7), c"ArrayDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(8), c"ObjectDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(9), c"TypedArrayDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(10), c"ArrowDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(11), c"TemplateDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                prefix_generators,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 12 },
            );
        }
        let _prefix_generators = rt::guard(prefix_generators);
        let range = cannot_throw_value_generators();
        for name in rt::each(VectorStringAllocator::begin_const(range).__i, VectorStringAllocator::end_const(range).__i)
        {
            VectorStringAllocator::push_back_string_basic_string_2(prefix_generators, name);
        }
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrInsertMutator, InsertMutator>(
                &mut rt::scoped(make_unique_bool(
                    rt::literal(b"Prefix\0"),
                    rt::literal(b"fresh value declarations at the top of a mutation chain's parent\0"),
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
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrSpliceMutator, SpliceMutator>(
                &mut rt::scoped(make_unique_2::<SpliceMutator>()).0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrCombineMutator, CombineMutator>(
                &mut rt::scoped(make_unique_2::<CombineMutator>()).0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrInputMutator, InputMutator>(
                &mut rt::scoped(make_unique_2::<InputMutator>()).0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrOperationMutator, OperationMutator>(
                &mut rt::scoped(make_unique_2::<OperationMutator>()).0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrExpressionMutator, ExpressionMutator>(
                &mut rt::scoped(make_unique_2::<ExpressionMutator>()).0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrCallMutator, CallMutator>(
                &mut rt::scoped(make_unique_2::<CallMutator>()).0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrRemoveMutator, RemoveMutator>(
                &mut rt::scoped(make_unique_2::<RemoveMutator>()).0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrWrapMutator, WrapMutator>(
                &mut rt::scoped(make_unique_2::<WrapMutator>()).0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrDuplicateMutator, DuplicateMutator>(
                &mut rt::scoped(make_unique_2::<DuplicateMutator>()).0,
            ),
        );
        MutatorSetCreateDefaultClosure::call(
            &raw const add,
            UniquePtrMutator::from_unique_ptr::<UniquePtrReorderMutator, ReorderMutator>(
                &mut rt::scoped(make_unique_2::<ReorderMutator>()).0,
            ),
        );
        // No Fuzzilli counterpart as a mutator (Fuzzilli reaches the JIT through
        // its code generators, which CodeGen also has): weight 0 by default.
        {
            rt::temp!(t, [basic_string<i8>; 8]);
            rt::temp!(t_2, VectorStringAllocator);
            rt::temp!(t_3, UniquePtrInsertMutator);
            *t_3.p() = make_unique_string(
                rt::literal(b"JitStress\0"),
                rt::literal(b"inserts JIT tiering/deopt/GC idioms around existing functions\0"),
                &mut 0,
                {
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"JitOptimize".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"JitBaseline".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"Deopt".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    c"OsrLoop".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(4),
                                    c"NativeCall".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(5),
                                    c"Gc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(6),
                                    c"ElementsKind".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(7),
                                    c"ShapeChange".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 8,
                        },
                    );
                    t_2.live()
                },
                &mut true,
            );
            MutatorSetCreateDefaultClosure::call(
                &raw const add,
                UniquePtrMutator::from_unique_ptr::<UniquePtrInsertMutator, InsertMutator>(t_3.live()),
            );
        }
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !Self::set_selector(
            set.arrow(),
            UniquePtrMutatorSelector::from_unique_ptr::<
                UniquePtrMutatorWeightedSelector,
                WeightedSelectorVtable<Mutator>,
            >(
                &mut rt::scoped(make_unique_with_args_string_pair_vector_move::<8, Mutator>(
                    rt::literal(b"mutator\0"),
                    &mut rt::scoped(VectorStringPairAllocatorF64::new()).0,
                ))
                .0,
            ),
            error,
        ) {
            redline_error!(
                c"mutators".as_ptr(),
                c"default mutator strategy: %s".as_ptr(),
                <basic_string<i8>>::c_str(error)
            );
            return UniquePtrMutatorSet::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrMutatorSet::new_move(&raw mut set)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorSetCreateDefaultClosure {
    pub set: *mut UniquePtrMutatorSet,
}

impl MutatorSetCreateDefaultClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut m: UniquePtrMutator) {
        let _m = rt::guard(&raw mut m);
        VectorMutatorPtrAllocator::push_back_move_move(&raw mut (*(*(*this).set).arrow()).candidates, m.get());
        VectorMutatorUniquePtrAllocator::push_back_move(&raw mut (*(*(*this).set).arrow()).mutators, &raw mut m);
    }
}

impl MutatorSet {
    /// Number of fresh values the Prefix mutator declares: min_values plus
    /// 0..extra_values (FuzzConfig::prefix_min_values/prefix_extra_values).
    pub unsafe fn configure_prefix(this: *mut Self, min_values: i32, extra_values: i32) -> bool {
        let prefix = Self::find(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Prefix".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        );
        !prefix.is_null()
            && ((**(prefix as *const *const MutatorVtable)).set_insert_counts)(prefix, min_values, extra_values)
    }

    /// Installs a selection strategy and initializes it with the mutators
    /// (weight names are validated here). Returns false with *error set.
    pub unsafe fn set_selector(
        this: *mut Self,
        mut selector: UniquePtrMutatorSelector,
        error: *mut basic_string<i8>,
    ) -> bool {
        let _selector = rt::guard(&raw mut selector);
        let object = selector.arrow();
        if !((**(object as *const *const Selector_2<Mutator>)).initialize)(object, &raw const (*this).candidates, error)
        {
            return false;
        }
        UniquePtrMutatorSelector::assign_move::<*mut Mutator, ()>(&raw mut (*this).selector, &raw mut selector);
        true
    }

    pub unsafe fn find(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> *mut Mutator {
        for m in rt::each(
            VectorMutatorUniquePtrAllocator::begin_const(&raw const (*this).mutators).__i,
            VectorMutatorUniquePtrAllocator::end_const(&raw const (*this).mutators).__i,
        ) {
            if eq(name, <basic_string<i8>>::to_string_view(Component::name((*m).arrow() as *const Component))) {
                return (*m).get();
            }
        }
        std::ptr::null_mut::<Mutator>()
    }

    pub unsafe fn names(ret: *mut VectorStringAllocator, this: *const Self) {
        *ret = VectorStringAllocator::new();
        let _names = rt::guard(ret);
        VectorStringAllocator::reserve(ret, VectorMutatorUniquePtrAllocator::size(&raw const (*this).mutators));
        for m in rt::each(
            VectorMutatorUniquePtrAllocator::begin_const(&raw const (*this).mutators).__i,
            VectorMutatorUniquePtrAllocator::end_const(&raw const (*this).mutators).__i,
        ) {
            VectorStringAllocator::push_back_string_basic_string_2(
                ret,
                Component::name((*m).arrow() as *const Component),
            );
        }
        core::mem::forget(_names);
    }

    /// Picks a mutator with the strategy. Mutators needing a partner are only
    /// eligible when `has_partner`.
    pub unsafe fn pick(this: *const Self, rng: *mut Random, has_partner: bool) -> *mut Mutator {
        let index: usize = {
            rt::temp!(t, function_3<*const Mutator>);
            let object = (*this).selector.arrow();
            ((**(object as *const *const Selector_2<Mutator>)).pick)(object, &raw const (*this).candidates, rng, {
                <function_3<*const Mutator>>::construct_2::<MutatorSetPickClosure>(
                    t.p(),
                    MutatorSetPickClosure { has_partner },
                );
                t.live()
            })
        };
        if index == NO_CHOICE {
            std::ptr::null_mut::<Mutator>()
        } else {
            *VectorMutatorPtrAllocator::index_const(&raw const (*this).candidates, index)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorSetPickClosure {
    pub has_partner: bool,
}

impl MutatorSetPickClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *const Mutator) -> bool {
        (*this).has_partner || !Mutator::needs_partner(m)
    }
}

impl minimize_command::Call<*const Mutator, bool, 0, (), 0> for MutatorSetPickClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, m: *const Mutator) -> bool { MutatorSetPickClosure::call(this, m) }
}

// --- selection strategies for mutators -------------------------------------
//
// To add one: derive from Selector<Mutator>, then add a Register() line
// below. Parameters are declared in the Entry so that the configuration is
// validated before the fuzzer starts.

pub unsafe fn register_builtin_selectors(registry: *mut SelectorRegistry<Mutator>) {
    {
        rt::temp!(t, SelectorRegistryEntry<Mutator>);
        let v = t.p();
        <basic_string<i8>>::construct_with_t(
            &raw mut (*v).name,
            *WEIGHTED_SELECTOR_NAME.p(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"one weighted random draw among the eligible mutators".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        WeightedSelectorVtable::<Mutator>::specs(&raw mut (*v).params);
        let t_2 = RegisterBuiltinSelectorsClosure { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure::to_fn(&raw const t_2);
        SelectorRegistry::<Mutator>::register(registry, t.live());
    }
    SelectorRegistry::<Mutator>::set_default(registry, *WEIGHTED_SELECTOR_NAME.p());
    {
        rt::temp!(t, SelectorRegistryEntry<Mutator>);
        let v = t.p();
        <basic_string<i8>>::construct_with_t(
            &raw mut (*v).name,
            *ADAPTIVE_SELECTOR_NAME.p(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"weighted draw whose weights follow each mutator's recent yield (new corpus programs per execution)"
                .as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        AdaptiveSelectorVtable::<Mutator>::specs(&raw mut (*v).params);
        let t_2 = RegisterBuiltinSelectorsClosure_2 { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure_2::to_fn(&raw const t_2);
        SelectorRegistry::<Mutator>::register(registry, t.live());
    }
}

impl RegisterBuiltinSelectors for *mut SelectorRegistry<Mutator> {
    #[inline(always)]
    unsafe fn register_builtin_selectors(registry: Self) { register_builtin_selectors(registry) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, error: *mut basic_string<i8>) -> UniquePtrMutatorSelector {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrMutatorSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> UniquePtrMutatorSelector {
        rt::scoped!(VectorStringPairAllocatorF64, overrides = VectorStringPairAllocatorF64::new());
        if !read_weight_overrides(params, &raw mut overrides, error) {
            return UniquePtrMutatorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // Names are checked against the mutators in
        // Initialize().
        UniquePtrMutatorSelector::from_unique_ptr::<UniquePtrMutatorWeightedSelector, WeightedSelectorVtable<Mutator>>(
            &mut rt::scoped(make_unique_with_args_string_pair_vector_move::<8, Mutator>(
                rt::literal(b"mutator\0"),
                &raw mut overrides,
            ))
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure_2 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure_2 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, error: *mut basic_string<i8>) -> UniquePtrMutatorSelector {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrMutatorSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> UniquePtrMutatorSelector {
        rt::scoped!(VectorStringPairAllocatorF64, overrides = VectorStringPairAllocatorF64::new());
        if !read_weight_overrides(params, &raw mut overrides, error) {
            return UniquePtrMutatorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut p = AdaptiveSelectorVtable::<Mutator>::read_params(params);
        if !AdaptiveSelectorVtable::<Mutator>::validate(&raw const p, error) {
            return UniquePtrMutatorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrMutatorSelector::from_unique_ptr::<UniquePtrMutatorAdaptiveSelector, AdaptiveSelectorVtable<Mutator>>(
            &mut rt::scoped(make_unique_with_args_i8::<8, Mutator>(
                rt::literal(b"mutator\0"),
                &raw mut overrides,
                &raw mut p,
            ))
            .0,
        )
    }
}

impl MutatorSet {
    pub unsafe fn components(ret: *mut VectorComponent, this: *const Self) {
        *ret = VectorComponent::new();
        let _components = rt::guard(ret);
        VectorComponent::reserve(ret, VectorMutatorUniquePtrAllocator::size(&raw const (*this).mutators));
        for m in rt::each(
            VectorMutatorUniquePtrAllocator::begin_const(&raw const (*this).mutators).__i,
            VectorMutatorUniquePtrAllocator::end_const(&raw const (*this).mutators).__i,
        ) {
            VectorComponent::push_back_move_move(ret, (*m).get() as *const Component);
        }
        core::mem::forget(_components);
    }
}

impl MutationContext {
    pub unsafe fn construct(this: *mut Self) {
        (*this).parent = shared_ptr::<program::Program, *const program::Program>::new_2();
        (*this).partner = shared_ptr::<program::Program, *const program::Program>::new_2();
        (*this).env = std::ptr::null::<Environment>();
        (*this).generators = std::ptr::null::<GeneratorSet>();
        <basic_string<i8>>::construct(&raw mut (*this).detail);
        (*this).probes = VectorExploreProbe::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        VectorExploreProbe::destroy_2(&raw mut (*this).probes);
        <basic_string<i8>>::destroy(&raw mut (*this).detail);
        shared_ptr::<program::Program, *const program::Program>::destroy(&raw mut (*this).partner);
        shared_ptr::<program::Program, *const program::Program>::destroy(&raw mut (*this).parent);
    }
}

/// Applies `mutator` to a copy of `parent`'s tree. On success returns the
/// mutated tree; on failure returns nullptr. `rounds` sub-mutations are
/// attempted (at least one must succeed).
/// Applies `mutator` `rounds` times to a copy of `parent`'s tree. Returns the
/// mutated tree, or nullptr if no round changed anything. For runtime-assisted
/// mutators `probes` (if given) receives the inserted probes.
pub unsafe fn apply_mutation(
    mutator: *mut Mutator,
    parent: *const program::Program,
    partner: *const shared_ptr<program::Program, *const program::Program>,
    rng: *mut Random,
    env: *const Environment,
    generators: *const GeneratorSet,
    mut rounds: i32,
    detail: *mut basic_string<i8>,
    probes: *mut VectorExploreProbe,
) -> UniquePtrTree {
    rt::scoped!(UniquePtrTree, tree = program::Program::copy_tree(parent));
    rt::object!(builder = Builder::construct(tree.get(), rng));
    rt::object!(ctx = MutationContext::construct());
    shared_ptr::<program::Program, *const program::Program>::assign(&raw mut (*ctx).partner, *partner);
    (*ctx).env = env;
    (*ctx).generators = generators;
    let mut applied: i32 = 0;
    rt::object!(basic_string<i8>, all = <basic_string<i8>>::construct());
    // Runtime-assisted mutators instrument once; their probes are completed
    // by the worker.
    if ((**(mutator as *const *const MutatorVtable)).runtime_assisted)(mutator) {
        rounds = 1;
    }
    for _ in 0..rounds {
        <basic_string<i8>>::clear(&raw mut (*ctx).detail);
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(mutator as *mut Component)).invocations.base, 0);
        if ((**(mutator as *const *const MutatorVtable)).mutate)(mutator, builder, ctx) {
            applied = applied.wrapping_add(1);
            if !<basic_string<i8>>::empty(all) {
                <basic_string<i8>>::add_assign_2(all, c"; ".as_ptr());
            }
            <basic_string<i8>>::add_assign(all, &raw const (*ctx).detail);
        }
    }
    if applied == 0 {
        return UniquePtrTree::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(mutator as *mut Component)).produced.base, 0);
    if !detail.is_null() {
        <basic_string<i8>>::assign_str_str_2(detail, all);
    }
    if !probes.is_null() {
        VectorExploreProbe::assign_move_move(probes, &raw mut (*ctx).probes);
    }
    UniquePtrTree::new_move(&raw mut tree)
}

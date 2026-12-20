// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/mutators.cc

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::copies::lib::memory::{make_unique_0, make_unique_bool, make_unique_string};
use crate::experimental::redline::core_::{ast_builder, program};
use crate::experimental::redline::core_::adaptive_selector::{ADAPTIVE_SELECTOR_NAME, AdaptiveSelector};
use crate::experimental::redline::core_::ast_builder::{
    anchor, array, arrow, arrow_expr, await_, binary, block, bool_, call, call_method, class_method_expression, cond,
    counted_loop, expr_stmt, for_of, function, id, if_, labeled, let_, logical, make, method, num, object, prop,
    return_, seq, spread, str_, try_, unary,
};
use crate::experimental::redline::core_::builder::{
    Builder, BuilderContext, BuilderSlot, ExpressionRole, JsType, MemberSlot, Variable,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{BuiltinFunction, Environment};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    NO_CHOICE, Selector, SelectorRegistry, SelectorRegistryEntry, read_weight_overrides,
};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::core_::weighted_selector::{WEIGHTED_SELECTOR_NAME, WeightedSelector};
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrowFunctionExpression, AssignOp, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BinaryExpression, BinaryOp, BlockStatement, BooleanLiteral, BreakStatement, CallExpression, ChainExpression,
    ClassBody, ClassDeclaration, ClassExpression, ContinueStatement, DebuggerStatement, EmptyStatement, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionData, FunctionDeclaration,
    FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement, LogicalExpression,
    MemberExpression, MetaProperty, MetaPropertyKind, MethodDefinition, MethodKind, NewExpression, Node, NodeKind,
    NumericLiteral, ObjectExpression, PrivateIdentifier, Program, Property, PropertyDefinition, PropertyKind,
    RegExpLiteral, ReturnStatement, SpreadElement, Statement, StringLiteral, Super, TemplateLiteral, UnaryExpression,
    UnaryOp, UpdateExpression, UpdateOp, VariableDeclaration, VariableKind, as_function_data_mut, count_nodes,
    for_each_child, operator_text, operator_text_assign_op, operator_text_binary_op, operator_text_logical_op, walk,
};
use crate::experimental::redline::fast::printer::{NodeSpan, PrintOptions, print_with_spans};
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis, rename_binding};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, note_generator_used};
use crate::experimental::redline::generators::values_generators::cannot_throw_value_generators;
use crate::experimental::redline::mutators::explore::{ExploreMutator, ExploreProbe};
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator, MutatorSet};
use crate::experimental::redline::mutators::probing::ProbingMutator;
use crate::lib::algorithm::{find_wrap_iter, find_wrap_iter_2, find_wrap_iter_3};
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::{abs_f64, isinf_f64};
use crate::lib::memory::{
    Delete, ProgramPtr, UniquePtrMutatorAdaptiveSelector, UniquePtrMutatorSelector, UniquePtrMutatorWeightedSelector,
    allocator, default_delete, eq_x_const, make_unique, make_unique_2, make_unique_with_args_i8,
    make_unique_with_args_string_pair, unique_ptr,
};
use crate::lib::string::{
    add, add_copy, add_copy_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, eq_str, string,
};
use crate::lib::string_view::{eq, string_view};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::utility::swap_mut;
use crate::lib::vector::{VectorMutator, VectorStringPairF64, vector};
use crate::src::base::lazy_instance::Construct;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapNode, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetBinding, FlatHashSetBinding_2, FlatHashSetNode, FlatHashSetPolicy, FlatHashSetStringView,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorNode, ne, raw_hash_set_2, raw_hash_set_const_iterator, raw_hash_set_iterator,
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
    pub declared_labels: vector<string_view, allocator<string_view>>,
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
            declared_labels: vector::<string_view, allocator<string_view>>::new(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            needs_function: (*other).needs_function,
            needs_async: (*other).needs_async,
            needs_generator: (*other).needs_generator,
            needs_break: (*other).needs_break,
            needs_continue: (*other).needs_continue,
            needs_sloppy: (*other).needs_sloppy,
            needs_arguments: (*other).needs_arguments,
            needs_super: (*other).needs_super,
            needs_new_target: (*other).needs_new_target,
            has_external_label: (*other).has_external_label,
            has_lexical_declaration: (*other).has_lexical_declaration,
            declared_labels: vector::<string_view, allocator<string_view>>::new_copy(
                &raw const (*other).declared_labels,
            ),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).needs_function = (*other).needs_function;
        (*this).needs_async = (*other).needs_async;
        (*this).needs_generator = (*other).needs_generator;
        (*this).needs_break = (*other).needs_break;
        (*this).needs_continue = (*other).needs_continue;
        (*this).needs_sloppy = (*other).needs_sloppy;
        (*this).needs_arguments = (*other).needs_arguments;
        (*this).needs_super = (*other).needs_super;
        (*this).needs_new_target = (*other).needs_new_target;
        (*this).has_external_label = (*other).has_external_label;
        (*this).has_lexical_declaration = (*other).has_lexical_declaration;
        vector::<string_view, allocator<string_view>>::assign_move(
            &raw mut (*this).declared_labels,
            &raw mut (*other).declared_labels,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string_view, allocator<string_view>>::destroy(&raw mut (*this).declared_labels);
    }
}

impl rt::Destroy for Requirements {
    #[inline(always)]
    unsafe fn destroy(this: *mut Requirements) { Requirements::destroy(this) }
}

pub unsafe fn is_legacy_octal(raw: string_view) -> bool {
    if raw.size() < 2 || *raw.index(0) as u8 != b'0' {
        return false;
    }
    *raw.index(1) >= b'0' as i8 && *raw.index(1) <= b'9' as i8
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequirementsAnalyzer {
    pub req: Requirements,
    pub labels: vector<string_view, allocator<string_view>>,
}

impl RequirementsAnalyzer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { req: Requirements::new(), labels: vector::<string_view, allocator<string_view>>::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string_view, allocator<string_view>>::destroy(&raw mut (*this).labels);
        Requirements::destroy(&raw mut (*this).req);
    }

    #[inline]
    pub unsafe fn analyze(ret: *mut Requirements, this: *mut Self, root: *mut Node) {
        Requirements::assign_move(&raw mut (*this).req, &mut rt::scoped(Requirements::new()).0);
        if (*root).is::<{ VariableDeclaration::KIND as u8 }>() {
            let k = (*Node::cast_mut::<VariableDeclaration>(root)).declaration_kind;
            (*this).req.has_lexical_declaration = !matches!(k, VariableKind::Var);
        } else if (*root).is::<{ ClassDeclaration::KIND as u8 }>() {
            (*this).req.has_lexical_declaration = true;
        }
        Self::visit(this, root, 0, 0, 0, 0);
        *ret = Requirements::new_copy(&raw const (*this).req);
    }

    #[inline]
    pub unsafe fn visit(
        this: *mut Self,
        node: *mut Node,
        fn_depth: i32,
        this_fn_depth: i32,
        loop_depth: i32,
        switch_depth: i32,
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
                if (*Node::cast_mut::<ForOfStatement>(node)).is_await && fn_depth == 0 {
                    (*this).req.needs_async = true;
                }
            }
            NodeKind::BreakStatement => {
                let label = (*Node::cast_mut::<BreakStatement>(node)).label;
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
                let label = (*Node::cast_mut::<ContinueStatement>(node)).label;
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
                let u = Node::cast_mut::<UnaryExpression>(node);
                if matches!((*u).op, UnaryOp::Delete) && (*(*u).argument).base.is::<{ Identifier::KIND as u8 }>() {
                    (*this).req.needs_sloppy = true;
                }
            }
            NodeKind::NumericLiteral => {
                if is_legacy_octal((*Node::cast_mut::<NumericLiteral>(node)).raw) {
                    (*this).req.needs_sloppy = true;
                }
                return;
            }
            NodeKind::Identifier => {
                if eq((*Node::cast_mut::<Identifier>(node)).name, string_view::of(c"arguments")) && this_fn_depth == 0 {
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
                if matches!((*Node::cast_mut::<MetaProperty>(node)).meta_kind, MetaPropertyKind::NewTarget)
                    && this_fn_depth == 0
                {
                    (*this).req.needs_new_target = true;
                }
                return;
            }
            NodeKind::FunctionDeclaration | NodeKind::FunctionExpression | NodeKind::ArrowFunctionExpression => {
                let fn_ = as_function_data_mut(node) as *const FunctionData;
                let next_this = this_fn_depth.wrapping_add(if (*fn_).is_arrow { 0 } else { 1 });
                rt::scoped!(vector<string_view, allocator<string_view>>, saved = vector::<string_view, allocator<string_view>>::new_move(&raw mut (*this).labels));
                vector::<string_view, allocator<string_view>>::clear(&raw mut (*this).labels);
                for_each_child(node, move |child: *mut Node| {
                    Self::visit(this, child, fn_depth.wrapping_add(1), next_this, 0, 0);
                });
                vector::<string_view, allocator<string_view>>::assign_move(&raw mut (*this).labels, &raw mut saved);
                return;
            }
            NodeKind::PropertyDefinition | NodeKind::StaticBlock => {
                rt::scoped!(vector<string_view, allocator<string_view>>, saved = vector::<string_view, allocator<string_view>>::new_move(&raw mut (*this).labels));
                vector::<string_view, allocator<string_view>>::clear(&raw mut (*this).labels);
                for_each_child(node, move |child: *mut Node| {
                    Self::visit(this, child, fn_depth.wrapping_add(1), this_fn_depth.wrapping_add(1), 0, 0);
                });
                vector::<string_view, allocator<string_view>>::assign_move(&raw mut (*this).labels, &raw mut saved);
                return;
            }
            NodeKind::LabeledStatement => {
                let l = Node::cast_mut::<LabeledStatement>(node);
                if fn_depth == 0 {
                    vector::<string_view, allocator<string_view>>::push_back_copy(
                        &raw mut (*this).req.declared_labels,
                        (*(*l).label).name,
                    );
                }
                vector::<string_view, allocator<string_view>>::push_back_copy(
                    &raw mut (*this).labels,
                    (*(*l).label).name,
                );
                Self::visit(this, (*l).body as *mut Node, fn_depth, this_fn_depth, loop_depth, switch_depth);
                vector::<string_view, allocator<string_view>>::pop_back(&raw mut (*this).labels);
                return;
            }
            NodeKind::WhileStatement
            | NodeKind::DoWhileStatement
            | NodeKind::ForStatement
            | NodeKind::ForInStatement => {
                for_each_child(node, move |child: *mut Node| {
                    Self::visit(this, child, fn_depth, this_fn_depth, loop_depth.wrapping_add(1), switch_depth);
                });
                return;
            }
            NodeKind::SwitchStatement => {
                for_each_child(node, move |child: *mut Node| {
                    Self::visit(this, child, fn_depth, this_fn_depth, loop_depth, switch_depth.wrapping_add(1));
                });
                return;
            }
            _ => {}
        }
        if (*node).is::<{ ForOfStatement::KIND as u8 }>() {
            for_each_child(node, move |child: *mut Node| {
                Self::visit(this, child, fn_depth, this_fn_depth, loop_depth.wrapping_add(1), switch_depth);
            });
            return;
        }
        for_each_child(node, move |child: *mut Node| {
            Self::visit(this, child, fn_depth, this_fn_depth, loop_depth, switch_depth);
        });
    }

    #[inline]
    pub unsafe fn has_label(this: *const Self, name: string_view) -> bool {
        !eq_wrap_iter_wrap_iter::<string_view>(
            find_wrap_iter_3::<*const string_view, string_view>(
                vector::<string_view, allocator<string_view>>::begin(&raw const (*this).labels),
                vector::<string_view, allocator<string_view>>::end(&raw const (*this).labels),
                &raw const name,
            ),
            vector::<string_view, allocator<string_view>>::end(&raw const (*this).labels),
        )
    }
}

impl rt::Destroy for RequirementsAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut RequirementsAnalyzer) { RequirementsAnalyzer::destroy(this) }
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
        vector::<string_view, allocator<string_view>>::begin(&raw const (*req).declared_labels).__i,
        vector::<string_view, allocator<string_view>>::end(&raw const (*req).declared_labels).__i,
    ) {
        if !eq_wrap_iter_wrap_iter::<string_view>(
            find_wrap_iter_3::<*const string_view, string_view>(
                vector::<string_view, allocator<string_view>>::begin(&raw const (*ctx).labels),
                vector::<string_view, allocator<string_view>>::end(&raw const (*ctx).labels),
                &raw const label,
            ),
            vector::<string_view, allocator<string_view>>::end(&raw const (*ctx).labels),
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
pub unsafe fn parallel_walk(a: *mut Node, b: *mut Node, f: impl Fn(*mut Node, *mut Node) + Copy) {
    if a.is_null() || b.is_null() {
        return;
    }
    f(a, b);
    rt::scoped!(vector<*mut Node, allocator<*mut Node>>, ca = vector::<*mut Node, allocator<*mut Node>>::new());
    rt::scoped!(vector<*mut Node, allocator<*mut Node>>, cb = vector::<*mut Node, allocator<*mut Node>>::new());
    for_each_child(a, {
        let ca = &raw mut ca;
        move |c: *mut Node| {
            vector::<*mut Node, allocator<*mut Node>>::push_back_copy(ca, c);
        }
    });
    for_each_child(b, {
        let cb = &raw mut cb;
        move |c: *mut Node| {
            vector::<*mut Node, allocator<*mut Node>>::push_back_copy(cb, c);
        }
    });
    let mut i: usize = 0;
    while i < vector::<*mut Node, allocator<*mut Node>>::size(&raw const ca)
        && i < vector::<*mut Node, allocator<*mut Node>>::size(&raw const cb)
    {
        parallel_walk(
            *vector::<*mut Node, allocator<*mut Node>>::index_mut(&raw mut ca, i),
            *vector::<*mut Node, allocator<*mut Node>>::index_mut(&raw mut cb, i),
            f,
        );
        i += 1;
    }
}

pub unsafe fn is_lexical_declaration(s: *const Statement) -> bool {
    let v = Node::as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(s as *const Node);
    if !v.is_null() {
        return !matches!((*v).declaration_kind, VariableKind::Var);
    }
    (*s).base.is::<{ ClassDeclaration::KIND as u8 }>()
}

pub unsafe fn is_directive(s: *const Statement) -> bool {
    let e = Node::as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(s as *const Node);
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
    walk(root, {
        let found = &raw mut found;
        move |n: *mut Node| -> bool {
            if *found || Node::is_class(n) {
                // a nested class declares its own names
                return false;
            }
            if (*n).is::<{ PrivateIdentifier::KIND as u8 }>() {
                *found = true;
            }
            true
        }
    });
    found
}

/// True if `root` contains a reference to one of `bindings`.
pub unsafe fn uses(
    b: *mut Builder,
    root: *mut Node,
    bindings: *const vector<*mut Binding, allocator<*mut Binding>>,
) -> bool {
    if vector::<*mut Binding, allocator<*mut Binding>>::empty(bindings) {
        return false;
    }
    rt::object!(
        FlatHashSetBinding,
        set = FlatHashSetBinding::construct::<
            __wrap_iter<*const *mut Binding>,
            HashEqHash<*const Binding>,
            HashEqEq<*const Binding>,
            allocator<*const Binding>,
            true,
        >(
            vector::<*mut Binding, allocator<*mut Binding>>::begin(bindings),
            vector::<*mut Binding, allocator<*mut Binding>>::end(bindings),
            0,
            rt::zeroed!(HashEqHash<*const Binding>),
            rt::zeroed!(HashEqEq<*const Binding>),
            rt::zeroed!(allocator<*const Binding>)
        )
    );
    let mut found = false;
    walk(root, {
        let found = &raw mut found;
        move |n: *mut Node| -> bool {
            if *found {
                return false;
            }
            let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>(n);
            if !id.is_null()
                && ScopeAnalysis::is_reference(Builder::scopes(b), id)
                && raw_hash_set_2::<FlatHashSetPolicy<*const Binding>>::count::<
                    *mut Binding,
                    (),
                    (),
                    HashEqHash<*const Binding>,
                >(
                    set as *const raw_hash_set_2<FlatHashSetPolicy<*const Binding>>,
                    &ScopeAnalysis::binding_of(Builder::scopes(b), id),
                ) != 0
            {
                *found = true;
            }
            !*found
        }
    });
    found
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
        rt::temp!(t, vector<Variable, allocator<Variable>>);
        Builder::visible_at_slot(t.p(), b, slot);
        vector::<Variable, allocator<Variable>>::assign_move(&raw mut (*ret).visible, t.live());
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
        rt::temp!(t, vector<Variable, allocator<Variable>>);
        Builder::visible_at(t.p(), b, node);
        vector::<Variable, allocator<Variable>>::assign_move(&raw mut (*ret).visible, t.live());
    }
    core::mem::forget(_gen);
}

pub unsafe fn replace_anchored(b: *mut Builder, old_node: *mut Node, new_node: *mut Node) -> *mut Node {
    if (*old_node).start >= 0 {
        anchor(new_node, (*old_node).start);
    }
    if Builder::replace(b, old_node, new_node) { new_node } else { std::ptr::null_mut::<Node>() }
}

pub unsafe fn describe(ret: *mut string, node: *mut Node) {
    print_with_spans(
        ret,
        node,
        &PrintOptions { pretty: true, node_ids: false },
        std::ptr::null_mut::<vector<NodeSpan, allocator<NodeSpan>>>(),
    );
    let _s = rt::guard(ret);
    if string::size(ret) > 60 {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str_string(
                t_2.p(),
                {
                    string::substr(t.p(), ret, 0, 57);
                    t.live()
                },
                c"...".as_ptr(),
            );
            string::assign_move(ret, t_2.live());
        }
    }
    for c in rt::each(string::begin_mut(ret).__i, string::end_mut(ret).__i) {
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
        string_view::of(c"mutators.Operation.empty_string_candidate_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that an empty string literal is kept as an Operation candidate"),
    );
}

pub static OPERATION_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_max_attempts() {
    Tunable::construct(
        OPERATION_MAX_ATTEMPTS.p(),
        string_view::of(c"mutators.Operation.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"candidate nodes the Operation mutator tries before giving up"),
    );
}

pub static OPERATION_BINARY_OP_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_binary_op_attempts() {
    Tunable::construct(
        OPERATION_BINARY_OP_ATTEMPTS.p(),
        string_view::of(c"mutators.Operation.binary_op_attempts"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"draws to find a binary operator different from the current one"),
    );
}

pub static OPERATION_PLAIN_ASSIGN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_plain_assign_chance() {
    Tunable::construct(
        OPERATION_PLAIN_ASSIGN_CHANCE.p(),
        string_view::of(c"mutators.Operation.plain_assign_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a mutated assignment operator becomes plain `=` rather than a compound one"),
    );
}

pub static OPERATION_RANDOM_NUMBER_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_random_number_max() {
    Tunable::construct(
        OPERATION_RANDOM_NUMBER_MAX.p(),
        string_view::of(c"mutators.Operation.random_number_max"),
        1e02,
        1.0,
        1024.0,
        string_view::of(c"upper bound of the uniform random replacement for a numeric literal (0..max)"),
    );
}

pub static OPERATION_PROPERTY_NAME_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_property_name_attempts() {
    Tunable::construct(
        OPERATION_PROPERTY_NAME_ATTEMPTS.p(),
        string_view::of(c"mutators.Operation.property_name_attempts"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"draws to find a property name different from the current one"),
    );
}

pub static OPERATION_CHAR_EDIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_char_edit_chance() {
    Tunable::construct(OPERATION_CHAR_EDIT_CHANCE.p(), string_view::of(c"mutators.Operation.char_edit_chance"), 0.4, 0.0, 1.0, string_view::of(c"probability that a string literal gets a one-character edit (add, remove or replace) rather than a new value"));
}

/// The regular expression flags that do not change the syntax of the
/// pattern. The `u` and `v` flags do, so the mutator never toggles them.
pub static SYNTAX_NEUTRAL_REGEXP_FLAGS: rt::Const<string_view> = rt::Const::new(string_view::of(c"dgimsy"));

/// A printable ASCII character for a one-character string edit.
pub unsafe fn random_string_char(r: *mut Random) -> i8 { *(*RANDOM_STRING_CHAR_CHARS.p()).index(Random::index(r, 48)) }

pub static RANDOM_STRING_CHAR_CHARS: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"abcxyzABCXYZ0189 _-.,:/\\'\"`$#@!?%&*+=<>()[]{}|~^"));

/// True if `pos` is not inside a multi-byte WTF-8 sequence of `s`.
pub unsafe fn is_char_boundary(s: *const string, pos: usize) -> bool {
    pos >= string::size(s) || (*string::index(s, pos) as u8 & 0xC0) != 0x80
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationMutator {
    pub base: Mutator,
}

impl OperationMutator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const OperationMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }
}

rt::forward!(OperationMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl OperationMutator {
    /// Fuzzilli: OperationMutator, weight 1, up to 7 simultaneous.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::with_s(c"Operation".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"changes an operator, literal value or property name in place"),
            1.0,
            false,
            7,
        );
        (*this).base.base.vptr = rt::table!(OPERATION_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(candidates, vector<*mut Node, allocator<*mut Node>>);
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
        while attempt < Tunable::as_int(OPERATION_MAX_ATTEMPTS.p())
            && !vector::<*mut Node, allocator<*mut Node>>::empty(candidates)
        {
            let node = *vector::<*mut Node, allocator<*mut Node>>::index_mut(
                candidates,
                Random::index(r, vector::<*mut Node, allocator<*mut Node>>::size(candidates)),
            );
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
                !string::empty(&raw const (*Node::cast_mut::<StringLiteral>(n)).value)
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
                let e = Node::cast_mut::<BinaryExpression>(node);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_5, string);
                    add_str_string(
                        t_5.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str_string(
                                        t_3.p(),
                                        {
                                            *t_4.p() = string::with_s(c"binary ".as_ptr(), rt::zeroed!(allocator<i8>));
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
                    string::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*e).op = op;
                true
            }
            NodeKind::LogicalExpression => {
                let e = Node::cast_mut::<LogicalExpression>(node);
                let mut op = (*e).op;
                while op == (*e).op {
                    op = CodeGen::random_logical_op(r);
                }
                // `a ?? b || c` without parentheses is an error; the printer adds
                // them when precedences mix, so this is safe.
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    add_str_string(
                        t_5.p(),
                        {
                            add_str_string(
                                t_4.p(),
                                {
                                    add_str_string(
                                        t_3.p(),
                                        {
                                            *t_2.p() = string::with_s(c"logical ".as_ptr(), rt::zeroed!(allocator<i8>));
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
                    string::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*e).op = op;
                true
            }
            NodeKind::UnaryExpression => {
                let e = Node::cast_mut::<UnaryExpression>(node);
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
                    && matches!((*Node::cast_mut::<BinaryExpression>(parent)).op, BinaryOp::Exp)
                    && (*Node::cast_mut::<BinaryExpression>(parent)).left as *mut Node == node
                {
                    // `-x ** 2`
                    return false;
                }
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    add_str_string(
                        t_5.p(),
                        {
                            add_str_string(
                                t_4.p(),
                                {
                                    add_str_string(
                                        t_3.p(),
                                        {
                                            *t_2.p() = string::with_s(c"unary ".as_ptr(), rt::zeroed!(allocator<i8>));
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
                    string::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*e).op = op;
                true
            }
            NodeKind::UpdateExpression => {
                let e = Node::cast_mut::<UpdateExpression>(node);
                if Random::coin(r) {
                    (*e).op =
                        if matches!((*e).op, UpdateOp::Increment) { UpdateOp::Decrement } else { UpdateOp::Increment };
                    string::assign_str_2(&raw mut (*ctx).detail, c"update operator flipped".as_ptr());
                } else {
                    (*e).prefix = !(*e).prefix;
                    string::assign_str_2(&raw mut (*ctx).detail, c"update prefix flipped".as_ptr());
                }
                true
            }
            NodeKind::AssignmentExpression => {
                let e = Node::cast_mut::<AssignmentExpression>(node);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    add_str_string(
                        t_5.p(),
                        {
                            add_str_string(
                                t_4.p(),
                                {
                                    add_str_string(
                                        t_3.p(),
                                        {
                                            *t_2.p() =
                                                string::with_s(c"assignment ".as_ptr(), rt::zeroed!(allocator<i8>));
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
                    string::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*e).op = op;
                true
            }
            NodeKind::NumericLiteral => {
                let n = Node::cast_mut::<NumericLiteral>(node);
                let mut old = (*n).value;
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
                        && (*Node::cast_mut::<Property>(parent)).key as *mut Node == node
                        && !(*Node::cast_mut::<Property>(parent)).computed)
                        || ((*parent).is::<{ MethodDefinition::KIND as u8 }>()
                            && (*Node::cast_mut::<MethodDefinition>(parent)).key as *mut Node == node
                            && !(*Node::cast_mut::<MethodDefinition>(parent)).computed)
                        || ((*parent).is::<{ PropertyDefinition::KIND as u8 }>()
                            && (*Node::cast_mut::<PropertyDefinition>(parent)).key as *mut Node == node
                            && !(*Node::cast_mut::<PropertyDefinition>(parent)).computed));
                if is_key && (v < 0.0 || v != v || isinf_f64(v)) {
                    v = abs_f64(if v == v { v } else { 1.0 });
                }
                if is_key && isinf_f64(v) {
                    v = 1.0;
                }
                (*n).value = v;
                (*n).raw = string_view::new();
                {
                    rt::temp!(t_2, string);
                    string_printf(t_2.p(), c"number %g -> %g".as_ptr(), rt::va!(old, v));
                    string::assign_move(&raw mut (*ctx).detail, t_2.live());
                }
                true
            }
            NodeKind::BooleanLiteral => {
                let lit = Node::cast_mut::<BooleanLiteral>(node);
                (*lit).value = !(*lit).value;
                string::assign_str_2(&raw mut (*ctx).detail, c"boolean flipped".as_ptr());
                true
            }
            NodeKind::StringLiteral => {
                let s = Node::cast_mut::<StringLiteral>(node);
                let parent = Builder::parent_of(b, node);
                if !parent.is_null()
                    && (*parent).is::<{ ExpressionStatement::KIND as u8 }>()
                    && (*Node::cast_mut::<ExpressionStatement>(parent)).is_directive
                {
                    return false;
                }
                if !parent.is_null() && (*parent).is::<{ ImportExpression::KIND as u8 }>() {
                    return false;
                }
                rt::scoped!(string, old = string::new_copy(&raw const (*s).value));
                rt::scoped!(string, v = string::new());
                if Random::chance(r, Tunable::call(OPERATION_CHAR_EDIT_CHANCE.p())) {
                    // One character added, removed or replaced (Fuzzilli's
                    // OperationMutator edits strings the same way).
                    string::assign_str_str_2(&raw mut v, &raw const old);
                    let pos = Random::index(r, string::size(&raw const old).wrapping_add(1));
                    let action: usize = if string::empty(&raw const old) { 0 } else { Random::index(r, 3) };
                    if !is_char_boundary(&raw const old, pos) {
                        return false;
                    }
                    if action == 0 {
                        string::insert_usize(&raw mut v, pos, 1, random_string_char(r));
                    } else if pos >= string::size(&raw const old) || *string::index_mut(&raw mut old, pos) as u8 >= 0x80
                    {
                        // Only ASCII characters are removed or replaced.
                        return false;
                    } else if action == 1 {
                        string::erase_usize(&raw mut v, pos, 1);
                    } else {
                        *string::index_mut(&raw mut v, pos) = random_string_char(r);
                    }
                } else {
                    match Random::index(r, 5) {
                        0 => {
                            let t_2: allocator<i8> = rt::zeroed!(allocator<i8>);
                            string::assign_move(
                                &raw mut v,
                                &mut rt::scoped(string::with_t(
                                    *Random::pick::<string_view>(r, Environment::strings((*ctx).env)),
                                    t_2,
                                ))
                                .0,
                            );
                        }
                        1 => {
                            let t_2: allocator<i8> = rt::zeroed!(allocator<i8>);
                            string::assign_move(
                                &raw mut v,
                                &mut rt::scoped(string::with_t(
                                    *Random::pick::<string_view>(r, Environment::property_names((*ctx).env)),
                                    t_2,
                                ))
                                .0,
                            );
                        }
                        2 => {
                            rt::temp!(t_2, string);
                            add_copy_copy(t_2.p(), &raw const old, &raw const old);
                            string::assign_move(&raw mut v, t_2.live());
                        }
                        3 => {
                            rt::temp!(t_2, string);
                            string::substr(t_2.p(), &raw const old, 0, string::size(&raw const old) / 2);
                            string::assign_move(&raw mut v, t_2.live());
                        }
                        _ => {
                            rt::temp!(t_2, string);
                            add_copy_copy_str(t_2.p(), &raw const old, c"x".as_ptr());
                            string::assign_move(&raw mut v, t_2.live());
                        }
                    }
                }
                if crate::lib::string::eq(&raw const v, &raw const old) {
                    return false;
                }
                string::assign_str_str_2(&raw mut (*s).value, &raw const v);
                (*s).raw = string_view::new();
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_8, string);
                    rt::temp!(t_9, string);
                    add_str_string(
                        t_9.p(),
                        {
                            add(
                                t_8.p(),
                                {
                                    add_str_string(
                                        t_5.p(),
                                        {
                                            add_str(t_4.p(), c"string \"".as_ptr(), {
                                                if string::size(&raw const old) > 20 {
                                                    add_str_string(
                                                        t_3.p(),
                                                        {
                                                            string::substr(t_2.p(), &raw const old, 0, 20);
                                                            t_2.live()
                                                        },
                                                        c"...".as_ptr(),
                                                    );
                                                } else {
                                                    *t_3.p() = string::new_copy(&raw const old);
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
                                    if string::size(&raw const v) > 20 {
                                        add_str_string(
                                            t_7.p(),
                                            {
                                                string::substr(t_6.p(), &raw const v, 0, 20);
                                                t_6.live()
                                            },
                                            c"...".as_ptr(),
                                        );
                                    } else {
                                        *t_7.p() = string::new_copy(&raw const v);
                                    }
                                    t_7.live()
                                },
                            );
                            t_8.live()
                        },
                        c"\"".as_ptr(),
                    );
                    string::assign_move(&raw mut (*ctx).detail, t_9.live());
                }
                true
            }
            NodeKind::MemberExpression => {
                let m = Node::cast_mut::<MemberExpression>(node);
                if (*m).computed
                    || !(*(*m).property).base.is::<{ Identifier::KIND as u8 }>()
                    || (*(*m).object).base.is::<{ Super::KIND as u8 }>()
                {
                    return false;
                }
                let mut old = (*Node::cast_mut::<Identifier>((*m).property as *mut Node)).name;
                let mut name = old;
                // Type-directed names when the object is a known variable.
                let type_ = Builder::guess_type((*m).object);
                let bt = Environment::for_type((*ctx).env, type_);
                let mut i: i32 = 0;
                while i < Tunable::as_int(OPERATION_PROPERTY_NAME_ATTEMPTS.p()) && eq(name, old) {
                    if !bt.is_null() && Random::coin(r) {
                        if !vector::<BuiltinFunction, allocator<BuiltinFunction>>::empty(&raw const (*bt).methods)
                            && Random::coin(r)
                        {
                            name = (*Random::pick::<BuiltinFunction>(r, &raw const (*bt).methods)).name;
                        } else if !vector::<string_view, allocator<string_view>>::empty(&raw const (*bt).properties) {
                            name = *Random::pick::<string_view>(r, &raw const (*bt).properties);
                        }
                    } else {
                        name = *Random::pick::<string_view>(r, Environment::property_names((*ctx).env));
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_6, string);
                    add(
                        t_6.p(),
                        {
                            add_str_string(
                                t_4.p(),
                                {
                                    add_str(t_3.p(), c"property .".as_ptr(), {
                                        *t_2.p() = string::with_t(old, rt::zeroed!(allocator<i8>));
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                c" -> .".as_ptr(),
                            );
                            t_4.live()
                        },
                        {
                            *t_5.p() = string::with_t(name, rt::zeroed!(allocator<i8>));
                            t_5.live()
                        },
                    );
                    string::assign_move(&raw mut (*ctx).detail, t_6.live());
                }
                true
            }
            NodeKind::RegExpLiteral => {
                // Toggles one flag that does not change the pattern syntax.
                let re = Node::cast_mut::<RegExpLiteral>(node);
                let flag = *(*SYNTAX_NEUTRAL_REGEXP_FLAGS.p()).index(Random::index(r, 6));
                rt::scoped!(string, flags = string::with_t((*re).regexp_flags, rt::zeroed!(allocator<i8>)));
                let at = string::find_2(&raw const flags, flag, 0);
                if at == usize::MAX {
                    string::push_back(&raw mut flags, flag);
                } else {
                    string::erase_usize(&raw mut flags, at, 1);
                }
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    add_copy(
                        t_5.p(),
                        {
                            add_str_string(
                                t_4.p(),
                                {
                                    add_str(t_3.p(), c"regexp flags /".as_ptr(), {
                                        *t_2.p() = string::with_t((*re).regexp_flags, rt::zeroed!(allocator<i8>));
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                c" -> /".as_ptr(),
                            );
                            t_4.live()
                        },
                        &raw const flags,
                    );
                    string::assign_move(&raw mut (*ctx).detail, t_5.live());
                }
                (*re).regexp_flags = Tree::intern(t, string::to_string_view(&raw const flags));
                true
            }
            NodeKind::IfStatement => {
                // Inverts the condition (Fuzzilli: BeginIf.inverted), or removes an
                // inversion.
                let s = Node::cast_mut::<IfStatement>(node);
                if (*(*s).test).base.is::<{ UnaryExpression::KIND as u8 }>()
                    && matches!((*Node::cast_mut::<UnaryExpression>((*s).test as *mut Node)).op, UnaryOp::Not)
                {
                    (*s).test = (*Node::cast_mut::<UnaryExpression>((*s).test as *mut Node)).argument;
                    string::assign_str_2(&raw mut (*ctx).detail, c"if condition: inversion removed".as_ptr());
                } else {
                    (*s).test = unary(t, UnaryOp::Not, (*s).test) as *mut Expression;
                    string::assign_str_2(&raw mut (*ctx).detail, c"if condition inverted".as_ptr());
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
    pub description: unsafe fn(*const OperationMutator) -> string_view,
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

rt::forward!(OperationMutator as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(OperationMutatorMutateClosure as CallWithSeed<*mut Node, bool, 0, 0>: call(this: *const Self, n: *mut Node) -> bool = Self::call);

// --- Input mutator
// -------------------------------------------------------------------

pub static INPUT_SKIP_UNDEFINED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_skip_undefined_chance() {
    Tunable::construct(
        INPUT_SKIP_UNDEFINED_CHANCE.p(),
        string_view::of(c"mutators.Input.skip_undefined_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a reference to `undefined` is skipped as an Input candidate"),
    );
}

pub static INPUT_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_max_attempts() {
    Tunable::construct(
        INPUT_MAX_ATTEMPTS.p(),
        string_view::of(c"mutators.Input.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"identifier references the Input mutator tries before giving up"),
    );
}

pub static INPUT_TYPE_MISMATCH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_type_mismatch_chance() {
    Tunable::construct(
        INPUT_TYPE_MISMATCH_CHANCE.p(),
        string_view::of(c"mutators.Input.type_mismatch_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a visible variable of a different type is an acceptable replacement"),
    );
}

pub static INPUT_LITERAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_literal_chance() {
    Tunable::construct(
        INPUT_LITERAL_CHANCE.p(),
        string_view::of(c"mutators.Input.literal_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a value reference is replaced by a literal rather than another variable"),
    );
}

pub static INPUT_SUBTYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_subtype_chance() {
    Tunable::construct(INPUT_SUBTYPE_CHANCE.p(), string_view::of(c"mutators.Input.subtype_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a visible variable of an object subtype (an array, a map, a function and others) is an acceptable replacement for an object"));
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const InputMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }
}

rt::forward!(InputMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl InputMutator {
    /// Fuzzilli: InputMutator (loose 2 + aware 1), up to 7 simultaneous.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::with_s(c"Input".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"replaces a variable reference by another visible variable"),
            3.0,
            false,
            7,
        );
        (*this).base.base.vptr = rt::table!(INPUT_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        let scopes = Builder::scopes(b);
        rt::local!(candidates, vector<*mut Node, allocator<*mut Node>>);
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
        while attempt < Tunable::as_int(INPUT_MAX_ATTEMPTS.p())
            && !vector::<*mut Node, allocator<*mut Node>>::empty(candidates)
        {
            'next: {
                let id = Node::cast_mut::<Identifier>(*vector::<*mut Node, allocator<*mut Node>>::index_mut(
                    candidates,
                    Random::index(r, vector::<*mut Node, allocator<*mut Node>>::size(candidates)),
                ));
                let role = Builder::role_of(b, &raw mut (*id).base.base);
                rt::object!(vector<Variable, allocator<Variable>>, visible = Builder::visible_at(b, &raw mut (*id).base.base));
                let binding = ScopeAnalysis::binding_of(scopes, id);
                let type_: JsType =
                    if !binding.is_null() { Builder::guess_type_binding(b, binding) } else { JsType::Unknown };
                rt::scoped!(
                    vector<*const Variable, allocator<*const Variable>>,
                    options = vector::<*const Variable, allocator<*const Variable>>::new()
                );
                for v in rt::each(
                    vector::<Variable, allocator<Variable>>::begin_mut(visible).__i,
                    vector::<Variable, allocator<Variable>>::end_mut(visible).__i,
                ) {
                    if eq((*v).name, (*id).name) {
                        continue;
                    }
                    if {
                        rt::temp!(t, BuilderContext);
                        eq((*v).name, string_view::of(c"arguments"))
                            && !(*{
                                Builder::context_at(t.p(), b, &raw mut (*id).base.base);
                                t.live()
                            })
                            .has_arguments
                    } {
                        continue;
                    }
                    if matches!(role, ExpressionRole::Target)
                        && ((*v).is_constant || eq((*v).name, string_view::of(c"arguments")))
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
                        vector::<*const Variable, allocator<*const Variable>>::push_back_move(&raw mut options, v);
                    }
                }
                if matches!(role, ExpressionRole::Value) && Random::chance(r, Tunable::call(INPUT_LITERAL_CHANCE.p())) {
                    // Replace by a literal of the same type instead.
                    rt::object!(GenContext, gen_ = context_for_node(b, &raw mut (*id).base.base, ctx));
                    let mut cg = CodeGen::new(gen_);
                    rt::scoped!(string, old = string::with_t((*id).name, rt::zeroed!(allocator<i8>)));
                    if !replace_anchored(b, &raw mut (*id).base.base, CodeGen::literal(&raw mut cg, type_) as *mut Node)
                        .is_null()
                    {
                        {
                            rt::temp!(t, string);
                            rt::temp!(t_2, string);
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str_copy(t.p(), c"input ".as_ptr(), &raw const old);
                                    t.live()
                                },
                                c" -> literal".as_ptr(),
                            );
                            string::assign_move(&raw mut (*ctx).detail, t_2.live());
                        }
                        return true;
                    }
                    break 'next;
                }
                if vector::<*const Variable, allocator<*const Variable>>::empty(&raw const options) {
                    break 'next;
                }
                let choice = *vector::<*const Variable, allocator<*const Variable>>::index_mut(
                    &raw mut options,
                    Random::index(r, vector::<*const Variable, allocator<*const Variable>>::size(&raw const options)),
                );
                // Don't create `delete name` in strict code.
                let parent = Builder::parent_of(b, &raw mut (*id).base.base);
                if !parent.is_null()
                    && (*parent).is::<{ UnaryExpression::KIND as u8 }>()
                    && matches!((*Node::cast_mut::<UnaryExpression>(parent)).op, UnaryOp::Delete)
                {
                    break 'next;
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    add(
                        t_5.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str(t_2.p(), c"input ".as_ptr(), {
                                        *t.p() = string::with_t((*id).name, rt::zeroed!(allocator<i8>));
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                c" -> ".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            *t_4.p() = string::with_t((*choice).name, rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                    );
                    string::assign_move(&raw mut (*ctx).detail, t_5.live());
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
        let id = Node::cast_mut::<Identifier>(n);
        if !ScopeAnalysis::is_reference((*this).scopes, id) {
            return false;
        }
        if eq((*id).name, string_view::of(c"undefined"))
            && Random::chance((*this).r, Tunable::call(INPUT_SKIP_UNDEFINED_CHANCE.p()))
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
    pub description: unsafe fn(*const InputMutator) -> string_view,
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

rt::forward!(InputMutator as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(InputMutatorMutateClosure as CallWithSeed<*mut Node, bool, 0, 0>: call(this: *const Self, n: *mut Node) -> bool = Self::call);

// --- Remove mutator
// -----------------------------------------------------------------

pub static REMOVE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_remove_element_chance() {
    Tunable::construct(
        REMOVE_ELEMENT_CHANCE.p(),
        string_view::of(c"mutators.Remove.element_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of removing an argument, element or property instead of a statement"),
    );
}

pub static REMOVE_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_remove_max_attempts() {
    Tunable::construct(
        REMOVE_MAX_ATTEMPTS.p(),
        string_view::of(c"mutators.Remove.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"statement slots the Remove mutator tries before giving up"),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveMutator {
    pub base: Mutator,
}

impl RemoveMutator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RemoveMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }
}

rt::forward!(RemoveMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl RemoveMutator {
    /// No Fuzzilli counterpart: weight 0 by default (enable with
    /// --mutator-weights).
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::with_s(c"Remove".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"removes a statement, argument, element or property"),
            0.0,
            false,
            1,
        );
        (*this).base.base.vptr = rt::table!(REMOVE_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        if Random::chance(r, Tunable::call(REMOVE_ELEMENT_CHANCE.p())) && Self::remove_element(this, b, ctx) {
            return true;
        }
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Builder::statement_slots(b));
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(REMOVE_MAX_ATTEMPTS.p())
            && !vector::<BuilderSlot, allocator<BuilderSlot>>::empty(slots)
        {
            'next: {
                let slot = vector::<BuilderSlot, allocator<BuilderSlot>>::index_mut(
                    slots,
                    Random::index(r, vector::<BuilderSlot, allocator<BuilderSlot>>::size(slots)),
                ) as *const BuilderSlot;
                let s = BuilderSlot::statement(slot);
                if s.is_null() || is_directive(s) {
                    break 'next;
                }
                // Removing a declaration that later code still uses only produces a
                // reference_error: never do that.
                if {
                    let mut t = rt::room!([*mut Node; 1]);
                    rt::temp!(t_2, vector<*mut Node, allocator<*mut Node>>);
                    rt::temp!(t_3, vector<*mut Binding, allocator<*mut Binding>>);
                    Builder::escaping_bindings(
                        t_3.p(),
                        b,
                        {
                            t = [s as *mut Node];
                            *t_2.p() =
                                vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::<
                                    *mut Node,
                                >::of(
                                    &raw const t
                                ));
                            t_2.live()
                        },
                        /* block_scoped_only= */ false,
                    );
                    !vector::<*mut Binding, allocator<*mut Binding>>::empty(t_3.live())
                } {
                    break 'next;
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, string);
                    add_str_string(
                        t_4.p(),
                        {
                            add(
                                t_5.p(),
                                {
                                    add_str_string(
                                        t_3.p(),
                                        {
                                            add_str_string(
                                                t_2.p(),
                                                {
                                                    *t.p() = string::with_s(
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
                    string::assign_move(&raw mut (*ctx).detail, t_4.live());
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
        rt::local!(candidates, vector<*mut Node, allocator<*mut Node>>);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<RemoveElementClosure>(t.p(), RemoveElementClosure { _empty: 0 });
            Builder::collect(candidates, b, t.live());
        }
        let _candidates = rt::guard(candidates);
        if vector::<*mut Node, allocator<*mut Node>>::empty(candidates) {
            return false;
        }
        let node = *vector::<*mut Node, allocator<*mut Node>>::index_mut(
            candidates,
            Random::index(r, vector::<*mut Node, allocator<*mut Node>>::size(candidates)),
        );
        match (*node).kind {
            NodeKind::CallExpression => {
                let args = &raw mut (*Node::cast_mut::<CallExpression>(node)).arguments;
                vector::<*mut Expression, allocator<*mut Expression>>::erase_ptr(
                    args,
                    __wrap_iter::<*const *mut Expression>::from_ptr(
                        vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(args).add(Random::index(
                            r,
                            vector::<*mut Expression, allocator<*mut Expression>>::size(args),
                        )
                            as isize),
                    ),
                );
                string::assign_str_2(&raw mut (*ctx).detail, c"removed call argument".as_ptr());
            }
            NodeKind::NewExpression => {
                let args = &raw mut (*Node::cast_mut::<NewExpression>(node)).arguments;
                vector::<*mut Expression, allocator<*mut Expression>>::erase_ptr(
                    args,
                    __wrap_iter::<*const *mut Expression>::from_ptr(
                        vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(args).add(Random::index(
                            r,
                            vector::<*mut Expression, allocator<*mut Expression>>::size(args),
                        )
                            as isize),
                    ),
                );
                string::assign_str_2(&raw mut (*ctx).detail, c"removed constructor argument".as_ptr());
            }
            NodeKind::ArrayExpression => {
                let elements = &raw mut (*Node::cast_mut::<ArrayExpression>(node)).elements;
                vector::<*mut Expression, allocator<*mut Expression>>::erase_ptr(
                    elements,
                    __wrap_iter::<*const *mut Expression>::from_ptr(
                        vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(elements).add(Random::index(
                            r,
                            vector::<*mut Expression, allocator<*mut Expression>>::size(elements),
                        )
                            as isize),
                    ),
                );
                string::assign_str_2(&raw mut (*ctx).detail, c"removed array element".as_ptr());
            }
            NodeKind::ObjectExpression => {
                let props = &raw mut (*Node::cast_mut::<ObjectExpression>(node)).properties;
                vector::<*mut Node, allocator<*mut Node>>::erase_ptr(
                    props,
                    __wrap_iter::<*const *mut Node>::from_ptr(
                        vector::<*mut Node, allocator<*mut Node>>::begin_mut(props).add(Random::index(
                            r,
                            vector::<*mut Node, allocator<*mut Node>>::size(props),
                        )
                            as isize),
                    ),
                );
                string::assign_str_2(&raw mut (*ctx).detail, c"removed object property".as_ptr());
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
            NodeKind::CallExpression => !vector::<*mut Expression, allocator<*mut Expression>>::empty(
                &raw const (*Node::cast_mut::<CallExpression>(n)).arguments,
            ),
            NodeKind::NewExpression => !vector::<*mut Expression, allocator<*mut Expression>>::empty(
                &raw const (*Node::cast_mut::<NewExpression>(n)).arguments,
            ),
            NodeKind::ArrayExpression => !vector::<*mut Expression, allocator<*mut Expression>>::empty(
                &raw const (*Node::cast_mut::<ArrayExpression>(n)).elements,
            ),
            NodeKind::ObjectExpression => !vector::<*mut Node, allocator<*mut Node>>::empty(
                &raw const (*Node::cast_mut::<ObjectExpression>(n)).properties,
            ),
            _ => false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveMutatorVtable {
    pub destroy: unsafe fn(*mut RemoveMutator),
    pub delete: unsafe fn(*mut RemoveMutator),
    pub description: unsafe fn(*const RemoveMutator) -> string_view,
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

rt::forward!(RemoveMutator as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(RemoveElementClosure as CallWithSeed<*mut Node, bool, 0, 0>: call(this: *const Self, n: *mut Node) -> bool = Self::call);

// --- Insert (code generation) mutator
// --------------------------------------------------

pub static INSERT_SLOT_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_insert_slot_attempts() {
    Tunable::construct(
        INSERT_SLOT_ATTEMPTS.p(),
        string_view::of(c"mutators.Insert.slot_attempts"),
        6.0,
        1.0,
        16.0,
        string_view::of(c"slots drawn to find one with a function in scope when preferring functions"),
    );
}

pub static INSERT_EXTRA_CONTINUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_insert_extra_continue_chance() {
    Tunable::construct(
        INSERT_EXTRA_CONTINUE_CHANCE.p(),
        string_view::of(c"mutators.Insert.extra_continue_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of inserting one more generator output beyond the minimum (geometric)"),
    );
}

pub static INSERT_MEMBER_SLOT_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_insert_member_slot_weight() {
    Tunable::construct(INSERT_MEMBER_SLOT_WEIGHT.p(), string_view::of(c"mutators.Insert.member_slot_weight"), 1.0, 0.0, 1e02, string_view::of(c"weight of a member slot (class body or object literal) against a statement slot when CodeGen picks where to insert"));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertMutator {
    pub base: Mutator,
    pub generator_names: vector<string, allocator<string>>,
    pub prefer_functions: bool,
    pub min_count: i32,
    pub extra_count: i32,
    pub at_top: bool,
    pub cannot_throw: bool,
}

impl InsertMutator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const InsertMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).generator_names);
        Mutator::destroy(this as *mut Mutator);
    }
}

rt::forward!(InsertMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl InsertMutator {
    /// Inserts between min_count and min_count + extra_count generator outputs
    /// (geometrically distributed) at a random slot, or at the top of the
    /// program with `at_top` (the "fresh values" prefix every mutation chain
    /// starts with, after Fuzzilli's buildPrefix()). `max_simultaneous` slots
    /// may be filled per application (Fuzzilli's CodeGenMutator: 3).
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut string,
        description: string_view,
        weight: f64,
        generator_names: *mut vector<string, allocator<string>>,
        prefer_functions: bool,
        min_count: i32,
        extra_count: i32,
        at_top: bool,
        max_simultaneous: i32,
        cannot_throw: bool,
    ) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::new_move(name)).0,
            description,
            weight,
            false,
            max_simultaneous,
        );
        (*this).base.base.vptr = rt::table!(INSERT_MUTATOR_VTABLE);
        (*this).generator_names = vector::<string, allocator<string>>::new_move(generator_names);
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
            && vector::<string, allocator<string>>::empty(&raw const (*this).generator_names)
            && Tunable::call(INSERT_MEMBER_SLOT_WEIGHT.p()) > 0.0
        {
            rt::object!(vector<MemberSlot, allocator<MemberSlot>>, member_slots = Builder::member_slots(b));
            if !vector::<MemberSlot, allocator<MemberSlot>>::empty(member_slots) {
                let members = Tunable::call(INSERT_MEMBER_SLOT_WEIGHT.p())
                    * vector::<MemberSlot, allocator<MemberSlot>>::size(member_slots) as f64;
                let statements: f64 = {
                    rt::temp!(t, vector<BuilderSlot, allocator<BuilderSlot>>);
                    Builder::insertion_slots(t.p(), b);
                    vector::<BuilderSlot, allocator<BuilderSlot>>::size(t.live()) as f64
                };
                if Random::chance(r, members / (members + statements)) {
                    return Self::insert_members(this, b, ctx, Random::pick_mut::<MemberSlot>(r, member_slots));
                }
            }
        }
        if (*this).at_top {
            rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Builder::insertion_slots(b));
            for s in rt::each(
                vector::<BuilderSlot, allocator<BuilderSlot>>::begin_mut(slots).__i,
                vector::<BuilderSlot, allocator<BuilderSlot>>::end_mut(slots).__i,
            ) {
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
                rt::object!(vector<Variable, allocator<Variable>>, visible = Builder::visible_at_slot(b, &raw const slot));
                if {
                    rt::temp!(t, vector<Variable, allocator<Variable>>);
                    Builder::of_type(t.p(), visible, JsType::Function);
                    !vector::<Variable, allocator<Variable>>::empty(t.live())
                } {
                    break;
                }
            }
            attempt += 1;
        }
        rt::object!(GenContext, gen_ = context_for_slot(b, &raw const slot, ctx));
        (*gen_).cannot_throw = (*this).cannot_throw;
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            out = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        (*gen_).out = &raw mut out;
        let count = (*this).min_count.wrapping_add(Random::small_count(
            r,
            (*this).extra_count,
            Tunable::call(INSERT_EXTRA_CONTINUE_CHANCE.p()),
        ));
        rt::scoped!(string, names = string::new());
        for _ in 0..count {
            let g = Self::pick_generator(this, gen_);
            if g.is_null() {
                break;
            }
            AtomicBaseTrue::<usize>::post_inc(
                &raw mut (*Component::stats_mut(g as *mut Component)).invocations.base,
                0,
            );
            let before = vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const out);
            if FnGenerator::generate(g as *mut FnGenerator, gen_, &raw mut out)
                && vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const out) > before
            {
                AtomicBaseTrue::<usize>::post_inc(
                    &raw mut (*Component::stats_mut(g as *mut Component)).produced.base,
                    0,
                );
                note_generator_used(g);
                if !string::empty(&raw const names) {
                    string::add_assign_i8(&raw mut names, b'+' as i8);
                }
                string::add_assign(&raw mut names, Component::name(g as *const Component));
            } else {
                vector::<*mut Statement, allocator<*mut Statement>>::resize(&raw mut out, before);
            }
        }
        if vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const out) {
            return false;
        }
        Builder::insert_all(b, &raw const slot, &raw const out);
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), c"inserted ".as_ptr(), &raw const names);
            string::assign_move(&raw mut (*ctx).detail, t.live());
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
        rt::scoped!(
            vector<*mut Node, allocator<*mut Node>>,
            members = vector::<*mut Node, allocator<*mut Node>>::new()
        );
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            unused = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        (*gen_).member_owner = (*slot).owner;
        (*gen_).member_out = &raw mut members;
        let g = Self::pick_generator(this, gen_);
        if g.is_null() {
            return false;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats_mut(g as *mut Component)).invocations.base, 0);
        if !FnGenerator::generate(g as *mut FnGenerator, gen_, &raw mut unused)
            || vector::<*mut Node, allocator<*mut Node>>::empty(&raw const members)
        {
            return false;
        }
        AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats_mut(g as *mut Component)).produced.base, 0);
        note_generator_used(g);
        let mut cursor = *slot;
        for member in rt::values(
            vector::<*mut Node, allocator<*mut Node>>::begin_mut(&raw mut members).__i,
            vector::<*mut Node, allocator<*mut Node>>::end_mut(&raw mut members).__i,
        ) {
            Builder::insert_member(b, &raw const cursor, member);
            cursor.index = cursor.index.wrapping_add(1);
        }
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), c"inserted member ".as_ptr(), Component::name(g as *const Component));
            string::assign_move(&raw mut (*ctx).detail, t.live());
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
            Selector::<Generator>::pick::<*mut Generator>(
                GeneratorSet::selector(set),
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
            *vector::<*mut Generator, allocator<*mut Generator>>::index(GeneratorSet::candidates(set), index)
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
        if !vector::<string, allocator<string>>::empty(&raw const (*(*this).this_).generator_names)
            && eq_wrap_iter::<string>(
                find_wrap_iter_2::<string, string>(
                    vector::<string, allocator<string>>::begin_mut(&raw mut (*(*this).this_).generator_names),
                    vector::<string, allocator<string>>::end_mut(&raw mut (*(*this).this_).generator_names),
                    Component::name(g as *const Component),
                ),
                vector::<string, allocator<string>>::end_mut(&raw mut (*(*this).this_).generator_names),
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
    pub description: unsafe fn(*const InsertMutator) -> string_view,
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

rt::forward!(PickGeneratorClosure as CallWithSeed<*const Generator, bool, 0, 0>: call(this: *const Self, g: *const Generator) -> bool = Self::call);

// --- Expression mutator
// -------------------------------------------------------------

pub static EXPRESSION_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_max_attempts() {
    Tunable::construct(
        EXPRESSION_MAX_ATTEMPTS.p(),
        string_view::of(c"mutators.Expression.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"value expressions the Expression mutator tries before giving up"),
    );
}

pub static EXPRESSION_COMPLEX_CANDIDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_complex_candidate_chance() {
    Tunable::construct(
        EXPRESSION_COMPLEX_CANDIDATE_CHANCE.p(),
        string_view::of(c"mutators.Expression.complex_candidate_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a spread, template, function or class expression is kept as a candidate"),
    );
}

pub static EXPRESSION_ACCESSOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_chance() {
    Tunable::construct(
        EXPRESSION_ACCESSOR_CHANCE.p(),
        string_view::of(c"mutators.Expression.accessor_chance"),
        0.35,
        0.0,
        1.0,
        string_view::of(c"probability that Expression converts a property or method into a getter or setter"),
    );
}

pub static EXPRESSION_ACCESSOR_BOTH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_both_chance() {
    Tunable::construct(
        EXPRESSION_ACCESSOR_BOTH_CHANCE.p(),
        string_view::of(c"mutators.Expression.accessor_both_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an Object.defineProperty accessor defines both get and set"),
    );
}

pub static EXPRESSION_ACCESSOR_GETTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_getter_chance() {
    Tunable::construct(
        EXPRESSION_ACCESSOR_GETTER_CHANCE.p(),
        string_view::of(c"mutators.Expression.accessor_getter_chance"),
        0.75,
        0.0,
        1.0,
        string_view::of(c"probability that a single accessor is a getter rather than a setter"),
    );
}

pub static EXPRESSION_ACCESSOR_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_max_statements() {
    Tunable::construct(
        EXPRESSION_ACCESSOR_MAX_STATEMENTS.p(),
        string_view::of(c"mutators.Expression.accessor_max_statements"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements in an accessor body before returning"),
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
        vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(&raw mut (*fn_).base_function_data.params).__i,
        vector::<*mut Expression, allocator<*mut Expression>>::end_mut(&raw mut (*fn_).base_function_data.params).__i,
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
    let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>(key as *mut Node);
    if !id.is_null() {
        return eq((*id).name, string_view::of(c"__proto__"));
    }
    let s = Node::as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>(key as *mut Node);
    if !s.is_null() {
        return eq_str(&raw const (*s).value, c"__proto__".as_ptr());
    }
    false
}

pub unsafe fn is_forbidden_class_accessor_key(key: *mut Expression) -> bool {
    if key.is_null() || (*key).base.is::<{ PrivateIdentifier::KIND as u8 }>() {
        return true;
    }
    let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>(key as *mut Node);
    if !id.is_null() {
        return eq((*id).name, string_view::of(c"constructor"))
            || eq((*id).name, string_view::of(c"prototype"))
            || eq((*id).name, string_view::of(c"__proto__"));
    }
    let s = Node::as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>(key as *mut Node);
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
            if (*Node::cast_mut::<AssignmentPattern>(up)).right as *mut Node == p {
                break;
            }
            return true;
        }
        if Node::is_pattern(up) {
            return true;
        }
        if (*up).is::<{ AssignmentExpression::KIND as u8 }>()
            && (*Node::cast_mut::<AssignmentExpression>(up)).left as *mut Node == p
        {
            return true;
        }
        if (*up).is::<{ ForInStatement::KIND as u8 }>() && (*Node::cast_mut::<ForInStatement>(up)).left == p {
            return true;
        }
        if (*up).is::<{ ForOfStatement::KIND as u8 }>() && (*Node::cast_mut::<ForOfStatement>(up)).left == p {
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExpressionMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }
}

rt::forward!(ExpressionMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ExpressionMutator {
    /// Closest Fuzzilli counterpart: PropertyAccessorMutator (weight 1, shared
    /// with Call), up to 3 simultaneous.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::with_s(c"Expression".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"replaces or wraps an expression in value position"),
            0.5,
            false,
            3,
        );
        (*this).base.base.vptr = rt::table!(EXPRESSION_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        if Random::chance(r, Tunable::call(EXPRESSION_ACCESSOR_CHANCE.p())) && Self::mutate_accessor(this, b, ctx) {
            return true;
        }
        rt::object!(vector<*mut Expression, allocator<*mut Expression>>, candidates = Builder::value_expressions(b));
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(EXPRESSION_MAX_ATTEMPTS.p())
            && !vector::<*mut Expression, allocator<*mut Expression>>::empty(candidates)
        {
            'next: {
                let e = *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(
                    candidates,
                    Random::index(r, vector::<*mut Expression, allocator<*mut Expression>>::size(candidates)),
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
                    && (*Node::cast_mut::<ExpressionStatement>(parent)).is_directive
                {
                    break 'next;
                }
                if (*parent).is::<{ SpreadElement::KIND as u8 }>() && !Random::coin(r) {
                    break 'next;
                }
                let under_delete = (*parent).is::<{ UnaryExpression::KIND as u8 }>()
                    && matches!((*Node::cast_mut::<UnaryExpression>(parent)).op, UnaryOp::Delete);
                let exp_left = (*parent).is::<{ BinaryExpression::KIND as u8 }>()
                    && matches!((*Node::cast_mut::<BinaryExpression>(parent)).op, BinaryOp::Exp)
                    && (*Node::cast_mut::<BinaryExpression>(parent)).left == e;
                rt::object!(GenContext, gen_ = context_for_node(b, e as *mut Node, ctx));
                let mut cg = CodeGen::new(gen_);
                let type_ = Builder::guess_type(e);
                rt::scoped!(string, how = string::new());
                let replacement: *mut Expression;
                match Random::index(r, 10) {
                    0 | 1 | 2 => {
                        let v = CodeGen::variable(&raw mut cg, type_);
                        if v.is_null() || under_delete {
                            break 'next;
                        }
                        replacement = v as *mut Expression;
                        string::assign_str_2(&raw mut how, c"variable".as_ptr());
                    }
                    3 | 4 => {
                        replacement = CodeGen::literal(&raw mut cg, type_);
                        string::assign_str_2(&raw mut how, c"literal".as_ptr());
                    }
                    5 | 6 => {
                        replacement = CodeGen::expression(&raw mut cg, 1);
                        string::assign_str_2(&raw mut how, c"expression".as_ptr());
                    }
                    _ => {
                        if (*e).base.is::<{ SpreadElement::KIND as u8 }>() {
                            // `...x + 1` is not an expression
                            break 'next;
                        }
                        replacement = Self::wrap(this, &raw mut cg, e, gen_, exp_left);
                        string::assign_str_2(&raw mut how, c"wrap".as_ptr());
                    }
                }
                if replacement.is_null() {
                    break 'next;
                }
                if under_delete && (*replacement).base.is::<{ Identifier::KIND as u8 }>() {
                    break 'next;
                }
                rt::object!(string, old = describe(e as *mut Node));
                if replace_anchored(b, e as *mut Node, replacement as *mut Node).is_null() {
                    break 'next;
                }
                string::assign_str_2(&raw mut (*ctx).detail, c"expression `".as_ptr());
                string::add_assign(&raw mut (*ctx).detail, old);
                string::add_assign_2(&raw mut (*ctx).detail, c"` -> ".as_ptr());
                string::add_assign(&raw mut (*ctx).detail, &raw const how);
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
            2 => call(
                t,
                id(
                    t,
                    string_view::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8>::of(&[
                            c"String".as_ptr(),
                            c"Number".as_ptr(),
                            c"Boolean".as_ptr(),
                            c"Object".as_ptr(),
                            c"BigInt".as_ptr(),
                            c"Symbol".as_ptr(),
                        ]),
                    )),
                ) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[e]),
                ))
                .0,
            ) as *mut Expression,
            3 => call_method(
                t,
                id(t, string_view::of(c"Math")) as *mut Expression,
                string_view::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8>::of(&[
                        c"abs".as_ptr(),
                        c"floor".as_ptr(),
                        c"round".as_ptr(),
                        c"sqrt".as_ptr(),
                        c"trunc".as_ptr(),
                        c"fround".as_ptr(),
                        c"sign".as_ptr(),
                    ]),
                )),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[e]),
                ))
                .0,
            ) as *mut Expression,
            4 => array(
                t,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[e]),
                ))
                .0,
            ) as *mut Expression,
            5 => object(
                t,
                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                    initializer_list::of(&[prop(t, string_view::of(c"x"), e) as *mut Node]),
                ))
                .0,
            ) as *mut Expression,
            6 => {
                if exp_left {
                    return std::ptr::null_mut::<Expression>();
                }
                unary(t, CodeGen::random_unary_op(r), e) as *mut Expression
            }
            7 => cond(t, CodeGen::condition(cg, 1), e, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Expression,
            8 => cond(t, CodeGen::condition(cg, 1), CodeGen::value(cg, JsType::Unknown, 1), e) as *mut Expression,
            9 => seq(
                t,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1), e]),
                ))
                .0,
            ) as *mut Expression,
            10 => {
                if (*gen_).syntax.in_async && !(*gen_).syntax.in_static_block && !exp_left {
                    return await_(t, e) as *mut Expression;
                }
                if !can_move_into_accessor(e) {
                    return std::ptr::null_mut::<Expression>();
                }
                call(
                    t,
                    arrow_expr(t, &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0, e, false)
                        as *mut Expression,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                ) as *mut Expression
            }
            11 => {
                logical(t, CodeGen::random_logical_op(r), e, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Expression
            }
            12 => call_method(
                t,
                id(t, string_view::of(c"JSON")) as *mut Expression,
                string_view::of(c"parse"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[call_method(
                        t,
                        id(t, string_view::of(c"JSON")) as *mut Expression,
                        string_view::of(c"stringify"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[e]),
                        ))
                        .0,
                    ) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
            _ => {
                let p = Builder::fresh_name((*gen_).builder, string_view::of(c"x"));
                call(
                    t,
                    arrow_expr(
                        t,
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                            initializer_list::of(&[p]),
                        ))
                        .0,
                        id(t, p) as *mut Expression,
                        false,
                    ) as *mut Expression,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[e]),
                    ))
                    .0,
                ) as *mut Expression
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
                let e = Node::cast_mut::<AssignmentExpression>(n);
                if !matches!((*e).op, AssignOp::Assign)
                    || !matches!(Builder::role_of(b, &raw mut (*e).base.base), ExpressionRole::Value)
                    || !(*(*e).left).base.is::<{ MemberExpression::KIND as u8 }>()
                {
                    return false;
                }
                let m = Node::cast_mut::<MemberExpression>((*e).left as *mut Node);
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
                let prop = Node::cast_mut::<Property>(n);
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
                        && method_can_become_returned_function(Node::cast_mut::<FunctionExpression>(
                            (*prop).value as *mut Node,
                        ));
                }
                can_move_into_accessor((*prop).value)
            }
            NodeKind::MethodDefinition => {
                let m = Node::cast_mut::<MethodDefinition>(n);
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
                let f = Node::cast_mut::<PropertyDefinition>(n);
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
        rt::local!(candidates, vector<*mut Node, allocator<*mut Node>>);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<MutateAccessorClosure>(t.p(), MutateAccessorClosure { b });
            Builder::collect(candidates, b, t.live());
        }
        let _candidates = rt::guard(candidates);
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(EXPRESSION_MAX_ATTEMPTS.p())
            && !vector::<*mut Node, allocator<*mut Node>>::empty(candidates)
        {
            let node = *vector::<*mut Node, allocator<*mut Node>>::index_mut(
                candidates,
                Random::index(r, vector::<*mut Node, allocator<*mut Node>>::size(candidates)),
            );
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
                let e = Node::cast_mut::<AssignmentExpression>(node);
                let m = Node::cast_mut::<MemberExpression>((*e).left as *mut Node);
                let key_expr: *mut Expression = if (*m).computed {
                    (*m).property
                } else {
                    str_(t, (*Node::cast_mut::<Identifier>((*m).property as *mut Node)).name) as *mut Expression
                };
                let both = Random::chance(r, Tunable::call(EXPRESSION_ACCESSOR_BOTH_CHANCE.p()));
                let has_get = both || Random::chance(r, Tunable::call(EXPRESSION_ACCESSOR_GETTER_CHANCE.p()));
                let has_set = both || !has_get;
                rt::scoped!(
                    vector<*mut Node, allocator<*mut Node>>,
                    desc_props = vector::<*mut Node, allocator<*mut Node>>::new()
                );
                if has_get {
                    rt::object!(g_ctx = GenContext::nested(gen_, true, false, false, false));
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        g_body = CodeGen::body(&mut CodeGen::new(g_ctx), g_ctx, n_stmts)
                    );
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                        g_body,
                        return_(t, (*e).right) as *mut Statement,
                    );
                    vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                        &raw mut desc_props,
                        method(
                            t,
                            string_view::of(c"get"),
                            function(
                                t,
                                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(g_body))
                                    .0,
                                false,
                                false,
                            ),
                        ) as *mut Node,
                    );
                }
                if has_set {
                    let param = Builder::fresh_name(b, string_view::of(c"v"));
                    rt::object!(s_ctx = GenContext::nested(gen_, true, false, false, false));
                    GenContext::declare(s_ctx, param, JsType::Unknown, false);
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        s_body = CodeGen::body(&mut CodeGen::new(s_ctx), s_ctx, n_stmts)
                    );
                    if !has_get {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                            s_body,
                            expr_stmt(t, (*e).right) as *mut Statement,
                        );
                    }
                    vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                        &raw mut desc_props,
                        method(
                            t,
                            string_view::of(c"set"),
                            function(
                                t,
                                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                                &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                                    initializer_list::of(&[param]),
                                ))
                                .0,
                                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(s_body))
                                    .0,
                                false,
                                false,
                            ),
                        ) as *mut Node,
                    );
                }
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    &raw mut desc_props,
                    ast_builder::prop(t, string_view::of(c"configurable"), bool_(t, true) as *mut Expression)
                        as *mut Node,
                );
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    &raw mut desc_props,
                    ast_builder::prop(t, string_view::of(c"enumerable"), bool_(t, Random::coin(r)) as *mut Expression)
                        as *mut Node,
                );
                let replacement = call_method(
                    t,
                    id(t, string_view::of(c"Object")) as *mut Expression,
                    string_view::of(c"defineProperty"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[
                            (*m).object,
                            key_expr,
                            object(
                                t,
                                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(
                                    &raw mut desc_props,
                                ))
                                .0,
                            ) as *mut Expression,
                        ]),
                    ))
                    .0,
                ) as *mut Expression;
                rt::object!(string, old = describe(&raw mut (*e).base.base));
                if replace_anchored(b, &raw mut (*e).base.base, replacement as *mut Node).is_null() {
                    return false;
                }
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add_str_string(
                        t_3.p(),
                        {
                            add_str_copy(t_2.p(), c"expression `".as_ptr(), old);
                            t_2.live()
                        },
                        c"` -> accessor defineProperty".as_ptr(),
                    );
                    string::assign_move(&raw mut (*ctx).detail, t_3.live());
                }
                true
            }
            NodeKind::Property => {
                let prop = Node::cast_mut::<Property>(node);
                rt::object!(string, old = describe(prop as *mut Node));
                if (*prop).method {
                    let fn_ = Node::cast_mut::<FunctionExpression>((*prop).value as *mut Node);
                    (*rt::base_after::<Expression, _, FunctionData>(fn_)).name = std::ptr::null_mut::<Identifier>();
                    rt::object!(g_ctx = GenContext::nested(gen_, true, false, false, false));
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        g_body = CodeGen::body(&mut CodeGen::new(g_ctx), g_ctx, n_stmts)
                    );
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                        g_body,
                        return_(t, fn_ as *mut Expression) as *mut Statement,
                    );
                    let getter = function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(g_body)).0,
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        add_str_string(
                            t_3.p(),
                            {
                                add_str_copy(t_2.p(), c"property `".as_ptr(), old);
                                t_2.live()
                            },
                            c"` -> getter".as_ptr(),
                        );
                        string::assign_move(&raw mut (*ctx).detail, t_3.live());
                    }
                    return true;
                }
                if (*prop).key == (*prop).value && (*(*prop).key).base.is::<{ Identifier::KIND as u8 }>() {
                    (*prop).key =
                        id(t, (*Node::cast_mut::<Identifier>((*prop).key as *mut Node)).name) as *mut Expression;
                }
                let old_val = (*prop).value;
                let is_get = Random::chance(r, Tunable::call(EXPRESSION_ACCESSOR_GETTER_CHANCE.p()));
                let acc_fn: *mut FunctionExpression;
                if is_get {
                    rt::object!(g_ctx = GenContext::nested(gen_, true, false, false, false));
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        g_body = CodeGen::body(&mut CodeGen::new(g_ctx), g_ctx, n_stmts)
                    );
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                        g_body,
                        return_(t, old_val) as *mut Statement,
                    );
                    acc_fn = function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(g_body)).0,
                        false,
                        false,
                    );
                    (*prop).property_kind = PropertyKind::Get;
                } else {
                    let param = Builder::fresh_name(b, string_view::of(c"v"));
                    rt::object!(s_ctx = GenContext::nested(gen_, true, false, false, false));
                    GenContext::declare(s_ctx, param, JsType::Unknown, false);
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        s_body = CodeGen::body(&mut CodeGen::new(s_ctx), s_ctx, n_stmts)
                    );
                    if !old_val.is_null() {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                            s_body,
                            expr_stmt(t, old_val) as *mut Statement,
                        );
                    }
                    acc_fn = function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                            initializer_list::of(&[param]),
                        ))
                        .0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(s_body)).0,
                        false,
                        false,
                    );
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add_str_string(
                        t_3.p(),
                        {
                            add_str_copy(t_2.p(), c"property `".as_ptr(), old);
                            t_2.live()
                        },
                        if is_get { rt::literal(b"` -> getter\0") } else { rt::literal(b"` -> setter\0") } as *const i8,
                    );
                    string::assign_move(&raw mut (*ctx).detail, t_3.live());
                }
                true
            }
            NodeKind::MethodDefinition => {
                let m = Node::cast_mut::<MethodDefinition>(node);
                rt::object!(string, old = describe(m as *mut Node));
                let fn_ = (*m).value;
                (*fn_).base_function_data.name = std::ptr::null_mut::<Identifier>();
                rt::object!(g_ctx = GenContext::nested(gen_, true, false, false, false));
                let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                rt::object!(
                    vector<*mut Statement, allocator<*mut Statement>>,
                    g_body = CodeGen::body(&mut CodeGen::new(g_ctx), g_ctx, n_stmts)
                );
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    g_body,
                    return_(t, fn_ as *mut Expression) as *mut Statement,
                );
                let getter = function(
                    t,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(g_body)).0,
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add_str_string(
                        t_3.p(),
                        {
                            add_str_copy(t_2.p(), c"class method `".as_ptr(), old);
                            t_2.live()
                        },
                        c"` -> getter".as_ptr(),
                    );
                    string::assign_move(&raw mut (*ctx).detail, t_3.live());
                }
                true
            }
            NodeKind::PropertyDefinition => {
                let f = Node::cast_mut::<PropertyDefinition>(node);
                rt::object!(string, old = describe(f as *mut Node));
                let is_get = Random::chance(r, Tunable::call(EXPRESSION_ACCESSOR_GETTER_CHANCE.p()));
                let mut acc_fn: *mut FunctionExpression = if is_get {
                    rt::object!(g_ctx = GenContext::nested(gen_, true, false, false, false));
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    let mut cg = CodeGen::new(g_ctx);
                    rt::object!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        g_body = CodeGen::body(&raw mut cg, g_ctx, n_stmts)
                    );
                    let ret_val: *mut Expression = if !(*f).value.is_null() {
                        (*f).value
                    } else {
                        CodeGen::value(&raw mut cg, JsType::Unknown, 1)
                    };
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                        g_body,
                        return_(t, ret_val) as *mut Statement,
                    );
                    function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(g_body)).0,
                        false,
                        false,
                    )
                } else {
                    let param = Builder::fresh_name(b, string_view::of(c"v"));
                    rt::object!(s_ctx = GenContext::nested(gen_, true, false, false, false));
                    GenContext::declare(s_ctx, param, JsType::Unknown, false);
                    let n_stmts = Random::range(r, 0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        s_body = CodeGen::body(&mut CodeGen::new(s_ctx), s_ctx, n_stmts)
                    );
                    if !(*f).value.is_null() {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                            s_body,
                            expr_stmt(t, (*f).value) as *mut Statement,
                        );
                    }
                    function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                            initializer_list::of(&[param]),
                        ))
                        .0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(s_body)).0,
                        false,
                        false,
                    )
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add_str_string(
                        t_3.p(),
                        {
                            add_str_copy(t_2.p(), c"class field `".as_ptr(), old);
                            t_2.live()
                        },
                        if is_get { rt::literal(b"` -> getter\0") } else { rt::literal(b"` -> setter\0") } as *const i8,
                    );
                    string::assign_move(&raw mut (*ctx).detail, t_3.live());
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
    pub description: unsafe fn(*const ExpressionMutator) -> string_view,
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

rt::forward!(ExpressionMutator as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(MutateAccessorClosure as CallWithSeed<*mut Node, bool, 0, 0>: call(this: *const Self, n: *mut Node) -> bool = Self::call);

// --- Wrap mutator
// ---------------------------------------------------------------------

pub static WRAP_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrap_max_attempts() {
    Tunable::construct(
        WRAP_MAX_ATTEMPTS.p(),
        string_view::of(c"mutators.Wrap.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"statement slots the Wrap mutator tries before giving up"),
    );
}

pub static WRAP_MAX_EXTRA_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrap_max_extra_statements() {
    Tunable::construct(
        WRAP_MAX_EXTRA_STATEMENTS.p(),
        string_view::of(c"mutators.Wrap.max_extra_statements"),
        3.0,
        0.0,
        64.0,
        string_view::of(c"most statements after the first that one wrapper encloses"),
    );
}

pub static WRAP_EXTRA_STATEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrap_extra_statement_chance() {
    Tunable::construct(
        WRAP_EXTRA_STATEMENT_CHANCE.p(),
        string_view::of(c"mutators.Wrap.extra_statement_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability of extending the wrapped run by one more statement"),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapMutator {
    pub base: Mutator,
}

impl WrapMutator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const WrapMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }
}

rt::forward!(WrapMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl WrapMutator {
    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::with_s(c"Wrap".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"wraps statements in a loop, if, try, label or IIFE"),
            0.0,
            false,
            1,
        );
        (*this).base.base.vptr = rt::table!(WRAP_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Builder::statement_slots(b));
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(WRAP_MAX_ATTEMPTS.p())
            && !vector::<BuilderSlot, allocator<BuilderSlot>>::empty(slots)
        {
            'next: {
                let slot = *vector::<BuilderSlot, allocator<BuilderSlot>>::index_mut(
                    slots,
                    Random::index(r, vector::<BuilderSlot, allocator<BuilderSlot>>::size(slots)),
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
                count = count
                    .min(vector::<*mut Statement, allocator<*mut Statement>>::size(slot.list).wrapping_sub(slot.index));
                rt::scoped!(
                    vector<*mut Statement, allocator<*mut Statement>>,
                    run = vector::<*mut Statement, allocator<*mut Statement>>::new()
                );
                rt::scoped!(Requirements, req = Requirements::new());
                for i in 0..count {
                    let s = *vector::<*mut Statement, allocator<*mut Statement>>::index_mut(
                        slot.list,
                        slot.index.wrapping_add(i),
                    );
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
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut run, s);
                }
                if vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const run) {
                    break 'next;
                }
                // Moving block-scoped declarations into a block hides them from the
                // code that uses them; `var`s survive every wrapper except the IIFE.
                rt::scoped!(
                    vector<*mut Node, allocator<*mut Node>>,
                    run_nodes = vector::<*mut Node, allocator<*mut Node>>::with_first_first_3::<
                        __wrap_iter<*mut *mut Statement>,
                        *mut *mut Statement,
                    >(
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut run),
                        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut run)
                    )
                );
                if {
                    rt::temp!(t, vector<*mut Binding, allocator<*mut Binding>>);
                    Builder::escaping_bindings(t.p(), b, &raw const run_nodes, /* block_scoped_only= */ true);
                    !vector::<*mut Binding, allocator<*mut Binding>>::empty(t.live())
                } {
                    break 'next;
                }
                let vars_escape: bool = {
                    rt::temp!(t, vector<*mut Binding, allocator<*mut Binding>>);
                    Builder::escaping_bindings(t.p(), b, &raw const run_nodes, /* block_scoped_only= */ false);
                    !vector::<*mut Binding, allocator<*mut Binding>>::empty(t.live())
                };
                let t = Builder::tree(b);
                rt::object!(GenContext, gen_ = context_for_slot(b, &raw const slot, ctx));
                let mut cg = CodeGen::new(gen_);
                rt::scoped!(string, how = string::new());
                let wrapper: *mut Statement;
                match Random::index(r, 8) {
                    0 | 1 => {
                        let counter = Builder::fresh_name(b, string_view::of(c"i"));
                        wrapper = counted_loop(
                            t,
                            counter,
                            num(t, *(MUTATE_COUNTS.p() as *const f64).add(Random::index(r, 7))) as *mut Expression,
                            block(
                                t,
                                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_copy(
                                    &raw const run,
                                ))
                                .0,
                            ) as *mut Statement,
                        ) as *mut Statement;
                        string::assign_str_2(&raw mut how, c"loop".as_ptr());
                    }
                    2 => {
                        wrapper = if_(
                            t,
                            CodeGen::condition(&raw mut cg, 1),
                            block(
                                t,
                                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_copy(
                                    &raw const run,
                                ))
                                .0,
                            ) as *mut Statement,
                            std::ptr::null_mut::<Statement>(),
                        ) as *mut Statement;
                        string::assign_str_2(&raw mut how, c"if".as_ptr());
                    }
                    3 => {
                        wrapper = try_(
                            t,
                            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_copy(
                                &raw const run,
                            ))
                            .0,
                            Builder::fresh_name(b, string_view::of(c"e")),
                            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                        ) as *mut Statement;
                        string::assign_str_2(&raw mut how, c"try".as_ptr());
                    }
                    4 => {
                        rt::scoped!(
                            vector<*mut Statement, allocator<*mut Statement>>,
                            finalizer = vector::<*mut Statement, allocator<*mut Statement>>::new()
                        );
                        wrapper = try_(
                            t,
                            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_copy(
                                &raw const run,
                            ))
                            .0,
                            string_view::new(),
                            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                            &raw mut finalizer,
                        ) as *mut Statement;
                        string::assign_str_2(&raw mut how, c"try-finally".as_ptr());
                    }
                    5 => {
                        let label = Builder::fresh_name(b, string_view::of(c"L"));
                        wrapper = labeled(
                            t,
                            label,
                            block(
                                t,
                                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_copy(
                                    &raw const run,
                                ))
                                .0,
                            ) as *mut Statement,
                        ) as *mut Statement;
                        string::assign_str_2(&raw mut how, c"label".as_ptr());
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
                        let fn_ = arrow(
                            t,
                            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_copy(
                                &raw const run,
                            ))
                            .0,
                            req.needs_async,
                        ) as *mut Expression;
                        wrapper = expr_stmt(
                            t,
                            call(
                                t,
                                fn_,
                                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                            ) as *mut Expression,
                        ) as *mut Statement;
                        string::assign_str_2(&raw mut how, c"iife".as_ptr());
                    }
                    _ => {
                        let e = Builder::fresh_name(b, string_view::of(c"e"));
                        wrapper = for_of(
                            t,
                            VariableKind::Const,
                            e,
                            CodeGen::array_literal(&raw mut cg, 1),
                            block(
                                t,
                                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_copy(
                                    &raw const run,
                                ))
                                .0,
                            ) as *mut Statement,
                            false,
                        ) as *mut Statement;
                        string::assign_str_2(&raw mut how, c"for-of".as_ptr());
                    }
                }
                // Replace the run by the wrapper.
                vector::<*mut Statement, allocator<*mut Statement>>::erase_wrap_iter(
                    slot.list,
                    __wrap_iter::<*const *mut Statement>::from_ptr(
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(slot.list)
                            .add(slot.index as isize),
                    ),
                    __wrap_iter::<*const *mut Statement>::from_ptr(
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(slot.list).add(
                            slot.index
                                .wrapping_add(vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const run))
                                as isize,
                        ),
                    ),
                );
                Builder::invalidate(b);
                Builder::insert(b, &raw const slot, wrapper);
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    add_copy(
                        t_3.p(),
                        {
                            add_str_string(
                                t_4.p(),
                                {
                                    add_str(t_5.p(), c"wrapped ".as_ptr(), {
                                        to_string_usize(
                                            t_2.p(),
                                            vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const run),
                                        );
                                        t_2.live()
                                    });
                                    t_5.live()
                                },
                                c" statement(s) in ".as_ptr(),
                            );
                            t_4.live()
                        },
                        &raw const how,
                    );
                    string::assign_move(&raw mut (*ctx).detail, t_3.live());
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
    pub description: unsafe fn(*const WrapMutator) -> string_view,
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

rt::forward!(WrapMutator as Construct: construct(this: *mut Self) = Self::construct);

// --- Duplicate / Reorder
// ------------------------------------------------------------------

pub static DUPLICATE_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_duplicate_max_attempts() {
    Tunable::construct(
        DUPLICATE_MAX_ATTEMPTS.p(),
        string_view::of(c"mutators.Duplicate.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"statement slots the Duplicate mutator tries before giving up"),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DuplicateMutator {
    pub base: Mutator,
}

impl DuplicateMutator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DuplicateMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }
}

rt::forward!(DuplicateMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DuplicateMutator {
    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::with_s(c"Duplicate".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"duplicates a statement"),
            0.0,
            false,
            1,
        );
        (*this).base.base.vptr = rt::table!(DUPLICATE_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Builder::statement_slots(b));
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(DUPLICATE_MAX_ATTEMPTS.p())
            && !vector::<BuilderSlot, allocator<BuilderSlot>>::empty(slots)
        {
            'next: {
                let slot = *vector::<BuilderSlot, allocator<BuilderSlot>>::index_mut(
                    slots,
                    Random::index(r, vector::<BuilderSlot, allocator<BuilderSlot>>::size(slots)),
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
                        vector::<*mut Statement, allocator<*mut Statement>>::size(slot.list) as isize,
                    ) as usize
                };
                Builder::insert(b, &raw const where_, copy);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_6, string);
                    add_str_string(
                        t_6.p(),
                        {
                            add(
                                t_2.p(),
                                {
                                    add_str_string(
                                        t_3.p(),
                                        {
                                            add_str_string(
                                                t_4.p(),
                                                {
                                                    *t.p() = string::with_s(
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
                    string::assign_move(&raw mut (*ctx).detail, t_6.live());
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
    pub description: unsafe fn(*const DuplicateMutator) -> string_view,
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

rt::forward!(DuplicateMutator as Construct: construct(this: *mut Self) = Self::construct);

pub static REORDER_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_reorder_max_attempts() {
    Tunable::construct(
        REORDER_MAX_ATTEMPTS.p(),
        string_view::of(c"mutators.Reorder.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"statement slots the Reorder mutator tries before giving up"),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReorderMutator {
    pub base: Mutator,
}

impl ReorderMutator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ReorderMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }
}

rt::forward!(ReorderMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ReorderMutator {
    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::with_s(c"Reorder".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"swaps two adjacent statements"),
            0.0,
            false,
            1,
        );
        (*this).base.base.vptr = rt::table!(REORDER_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Builder::statement_slots(b));
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(REORDER_MAX_ATTEMPTS.p())
            && !vector::<BuilderSlot, allocator<BuilderSlot>>::empty(slots)
        {
            'next: {
                let slot = *vector::<BuilderSlot, allocator<BuilderSlot>>::index_mut(
                    slots,
                    Random::index(r, vector::<BuilderSlot, allocator<BuilderSlot>>::size(slots)),
                );
                if slot.index.wrapping_add(1) >= vector::<*mut Statement, allocator<*mut Statement>>::size(slot.list) {
                    break 'next;
                }
                let a = *vector::<*mut Statement, allocator<*mut Statement>>::index_mut(slot.list, slot.index);
                let c = *vector::<*mut Statement, allocator<*mut Statement>>::index_mut(
                    slot.list,
                    slot.index.wrapping_add(1),
                );
                if is_directive(a) || is_directive(c) {
                    break 'next;
                }
                // Do not move a declaration past a use of it (TDZ, undefined values).
                if {
                    let mut t = rt::room!([*mut Node; 1]);
                    rt::temp!(t_3, vector<*mut Node, allocator<*mut Node>>);
                    rt::temp!(t_4, vector<*mut Binding, allocator<*mut Binding>>);
                    let mut t_5 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_6, vector<*mut Node, allocator<*mut Node>>);
                    rt::temp!(t_2, vector<*mut Binding, allocator<*mut Binding>>);
                    Builder::escaping_bindings(
                        t_4.p(),
                        b,
                        {
                            t = [a as *mut Node];
                            *t_3.p() =
                                vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::<
                                    *mut Node,
                                >::of(
                                    &raw const t
                                ));
                            t_3.live()
                        },
                        false,
                    );
                    uses(b, c as *mut Node, t_4.live())
                        || uses(b, a as *mut Node, {
                            Builder::escaping_bindings(
                                t_2.p(),
                                b,
                                {
                                    t_5 = [c as *mut Node];
                                    *t_6.p() = vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                                        initializer_list::<*mut Node>::of(&raw const t_5),
                                    );
                                    t_6.live()
                                },
                                false,
                            );
                            t_2.live()
                        })
                } {
                    break 'next;
                }
                swap_mut::<*mut Statement>(
                    vector::<*mut Statement, allocator<*mut Statement>>::index_mut(slot.list, slot.index),
                    vector::<*mut Statement, allocator<*mut Statement>>::index_mut(
                        slot.list,
                        slot.index.wrapping_add(1),
                    ),
                );
                Builder::invalidate(b);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    add_str_string(
                        t_4.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_2.p(),
                                        {
                                            *t.p() = string::with_s(c"swapped ".as_ptr(), rt::zeroed!(allocator<i8>));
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
                    string::assign_move(&raw mut (*ctx).detail, t_4.live());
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
    pub description: unsafe fn(*const ReorderMutator) -> string_view,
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

rt::forward!(ReorderMutator as Construct: construct(this: *mut Self) = Self::construct);

// --- Call mutator
// ------------------------------------------------------------------------

pub static CALL_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_call_max_attempts() {
    Tunable::construct(
        CALL_MAX_ATTEMPTS.p(),
        string_view::of(c"mutators.Call.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"call/new expressions the Call mutator tries before giving up"),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMutator {
    pub base: Mutator,
}

impl CallMutator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CallMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }
}

rt::forward!(CallMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CallMutator {
    /// Closest Fuzzilli counterpart: PropertyAccessorMutator (weight 1, shared
    /// with Expression), up to 3 simultaneous.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::with_s(c"Call".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"adds/removes/spreads arguments, swaps callees, call <-> new"),
            0.5,
            false,
            3,
        );
        (*this).base.base.vptr = rt::table!(CALL_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        let r = Builder::rng(b);
        rt::local!(candidates, vector<*mut Node, allocator<*mut Node>>);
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
        while attempt < Tunable::as_int(CALL_MAX_ATTEMPTS.p())
            && !vector::<*mut Node, allocator<*mut Node>>::empty(candidates)
        {
            'next: {
                let node = *vector::<*mut Node, allocator<*mut Node>>::index_mut(
                    candidates,
                    Random::index(r, vector::<*mut Node, allocator<*mut Node>>::size(candidates)),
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
                let args: *mut vector<*mut Expression, allocator<*mut Expression>> =
                    if (*node).is::<{ CallExpression::KIND as u8 }>() {
                        &raw mut (*Node::cast_mut::<CallExpression>(node)).arguments
                    } else {
                        &raw mut (*Node::cast_mut::<NewExpression>(node)).arguments
                    };
                let callee: *mut *mut Expression = if (*node).is::<{ CallExpression::KIND as u8 }>() {
                    &raw mut (*Node::cast_mut::<CallExpression>(node)).callee
                } else {
                    &raw mut (*Node::cast_mut::<NewExpression>(node)).callee
                };
                match Random::index(r, 6) {
                    0 | 1 => {
                        let at = Random::index(
                            r,
                            vector::<*mut Expression, allocator<*mut Expression>>::size(args).wrapping_add(1),
                        );
                        vector::<*mut Expression, allocator<*mut Expression>>::insert(
                            args,
                            __wrap_iter::<*const *mut Expression>::from_ptr(
                                vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(args).add(at as isize),
                            ),
                            &mut CodeGen::value(&raw mut cg, JsType::Unknown, 1),
                        );
                        string::assign_str_2(&raw mut (*ctx).detail, c"added argument".as_ptr());
                    }
                    2 => {
                        if vector::<*mut Expression, allocator<*mut Expression>>::empty(args) {
                            break 'next;
                        }
                        let at = Random::index(r, vector::<*mut Expression, allocator<*mut Expression>>::size(args));
                        let old = *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(args, at);
                        if (*old).base.is::<{ SpreadElement::KIND as u8 }>() {
                            break 'next;
                        }
                        {
                            let mut t_2 = rt::room!([*mut Expression; 1]);
                            rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
                            *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(args, at) =
                                if Random::coin(r) {
                                    t_2 = [old];
                                    *t_3.p() =
                                        vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                            initializer_list::<*mut Expression>::of(&raw const t_2),
                                        );
                                    spread(t, array(t, t_3.live()) as *mut Expression) as *mut Expression
                                } else {
                                    CodeGen::value(&raw mut cg, JsType::Unknown, 1)
                                };
                        }
                        string::assign_str_2(&raw mut (*ctx).detail, c"replaced argument".as_ptr());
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
                            && eq((*Node::cast_mut::<Identifier>(*callee as *mut Node)).name, (*f).name)
                        {
                            break 'next;
                        }
                        {
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, string);
                            add_str(t_3.p(), c"callee -> ".as_ptr(), {
                                *t_2.p() = string::with_t((*f).name, rt::zeroed!(allocator<i8>));
                                t_2.live()
                            });
                            string::assign_move(&raw mut (*ctx).detail, t_3.live());
                        }
                        *callee = f as *mut Expression;
                    }
                    4 => {
                        // call <-> new
                        if (*node).is::<{ CallExpression::KIND as u8 }>() {
                            if (**callee).base.is::<{ MemberExpression::KIND as u8 }>()
                                && (*Node::cast_mut::<MemberExpression>(*callee as *mut Node)).optional
                            {
                                break 'next;
                            }
                            if (**callee).base.is::<{ ChainExpression::KIND as u8 }>()
                                || (**callee).base.is::<{ ArrowFunctionExpression::KIND as u8 }>()
                            {
                                break 'next;
                            }
                            let n = make(
                                t,
                                *callee,
                                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_copy(args))
                                    .0,
                            );
                            if replace_anchored(b, node, &raw mut (*n).base.base).is_null() {
                                break 'next;
                            }
                            string::assign_str_2(&raw mut (*ctx).detail, c"call -> new".as_ptr());
                        } else {
                            let c = call(
                                t,
                                *callee,
                                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_copy(args))
                                    .0,
                            );
                            if replace_anchored(b, node, &raw mut (*c).base.base).is_null() {
                                break 'next;
                            }
                            string::assign_str_2(&raw mut (*ctx).detail, c"new -> call".as_ptr());
                        }
                        return true;
                    }
                    _ => {
                        if !(*node).is::<{ CallExpression::KIND as u8 }>() {
                            break 'next;
                        }
                        // f(args) -> f.call(thisArg, args) / Reflect.apply
                        rt::scoped!(
                            vector<*mut Expression, allocator<*mut Expression>>,
                            new_args = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                initializer_list::of(&[CodeGen::object_like(&raw mut cg)])
                            )
                        );
                        vector::<*mut Expression, allocator<*mut Expression>>::insert_copy_with_last(
                            &raw mut new_args,
                            __wrap_iter::<*const *mut Expression>::from_ptr(vector::<
                                *mut Expression,
                                allocator<*mut Expression>,
                            >::end_mut(
                                &raw mut new_args
                            )),
                            vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(args),
                            vector::<*mut Expression, allocator<*mut Expression>>::end_mut(args),
                        );
                        let c = call_method(
                            t,
                            *callee,
                            if Random::coin(r) { string_view::of(c"call") } else { string_view::of(c"bind") },
                            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(
                                &raw mut new_args,
                            ))
                            .0,
                        );
                        if replace_anchored(b, node, &raw mut (*c).base.base).is_null() {
                            break 'next;
                        }
                        string::assign_str_2(&raw mut (*ctx).detail, c"call -> .call/.bind".as_ptr());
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
        let c = Node::as_mut::<CallExpression, { CallExpression::KIND as u8 }>(n);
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
    pub description: unsafe fn(*const CallMutator) -> string_view,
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

rt::forward!(CallMutator as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(CallMutatorMutateClosure as CallWithSeed<*mut Node, bool, 0, 0>: call(this: *const Self, n: *mut Node) -> bool = Self::call);

// --- Splice mutator
// ---------------------------------------------------------------------

pub static SPLICE_MIN_DONOR_NODES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_min_donor_nodes() {
    Tunable::construct(
        SPLICE_MIN_DONOR_NODES.p(),
        string_view::of(c"mutators.Splice.min_donor_nodes"),
        2.0,
        1.0,
        1024.0,
        string_view::of(c"fewest AST nodes a donor statement must have to be spliced"),
    );
}

pub static SPLICE_MAX_DONOR_NODES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_max_donor_nodes() {
    Tunable::construct(
        SPLICE_MAX_DONOR_NODES.p(),
        string_view::of(c"mutators.Splice.max_donor_nodes"),
        4e02,
        1.0,
        4096.0,
        string_view::of(c"most AST nodes a donor statement may have to be spliced"),
    );
}

pub static SPLICE_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_max_attempts() {
    Tunable::construct(
        SPLICE_MAX_ATTEMPTS.p(),
        string_view::of(c"mutators.Splice.max_attempts"),
        6.0,
        1.0,
        16.0,
        string_view::of(c"donor statements the Splice mutator tries before giving up"),
    );
}

pub static SPLICE_SLOT_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_slot_attempts() {
    Tunable::construct(
        SPLICE_SLOT_ATTEMPTS.p(),
        string_view::of(c"mutators.Splice.slot_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"insertion slots drawn to find one compatible with the donor statement"),
    );
}

pub static SPLICE_ANY_TYPE_REWIRE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_any_type_rewire_chance() {
    Tunable::construct(
        SPLICE_ANY_TYPE_REWIRE_CHANCE.p(),
        string_view::of(c"mutators.Splice.any_type_rewire_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability of rewiring an external input to a variable of any type when none of its type is visible",
        ),
    );
}

pub static SPLICE_SLICE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_slice_chance() {
    Tunable::construct(
        SPLICE_SLICE_CHANCE.p(),
        string_view::of(c"mutators.Splice.slice_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(
            c"probability of splicing earlier statements from the donor block that feed the spliced statement",
        ),
    );
}

pub static SPLICE_MAX_SLICE_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_max_slice_statements() {
    Tunable::construct(
        SPLICE_MAX_SLICE_STATEMENTS.p(),
        string_view::of(c"mutators.Splice.max_slice_statements"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most preceding statements from the donor block included in a slice"),
    );
}

pub static SPLICE_MUTATING_STATEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_mutating_statement_chance() {
    Tunable::construct(
        SPLICE_MUTATING_STATEMENT_CHANCE.p(),
        string_view::of(c"mutators.Splice.mutating_statement_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of including an earlier statement that uses or mutates a needed variable"),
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SpliceMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }
}

rt::forward!(SpliceMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SpliceMutator {
    /// Fuzzilli: SpliceMutator, weight 2, up to 7 simultaneous.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::with_s(c"Splice".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"copies a statement from another program and rewires its inputs"),
            2.0,
            true,
            7,
        );
        (*this).base.base.vptr = rt::table!(SPLICE_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        if eq_x_const::<program::Program>((*ctx).partner, std::ptr::null_mut::<rt::c_void>()) {
            return false;
        }
        let r = Builder::rng(b);
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, donor_tree = program::Program::copy_tree((*ctx).partner.arrow()));
        let mut donor_rng = Random::fork(r);
        rt::object!(donor = Builder::construct(donor_tree.get(), &raw mut donor_rng));
        rt::local!(candidates, vector<*mut Node, allocator<*mut Node>>);
        {
            rt::temp!(t, function_3<*mut Node>);
            <function_3<*mut Node>>::construct_2::<SpliceMutatorMutateClosure>(
                t.p(),
                SpliceMutatorMutateClosure { donor },
            );
            Builder::collect(candidates, donor, t.live());
        }
        let _candidates = rt::guard(candidates);
        if vector::<*mut Node, allocator<*mut Node>>::empty(candidates) {
            return false;
        }
        let mut attempt: i32 = 0;
        while attempt < Tunable::as_int(SPLICE_MAX_ATTEMPTS.p()) {
            'next: {
                let donor_node = *vector::<*mut Node, allocator<*mut Node>>::index_mut(
                    candidates,
                    Random::index(r, vector::<*mut Node, allocator<*mut Node>>::size(candidates)),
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
                if Self::splice(this, b, donor, Node::cast_mut::<Statement>(donor_node), &raw const slot, ctx) {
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
        let s = Node::cast_mut::<Statement>(n);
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
        let t = Builder::tree(b);
        let donor_scopes = Builder::scopes(donor);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            slice =
                vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::of(&[
                    donor_stmt
                ]))
        );
        let max_extra = Tunable::as_int(SPLICE_MAX_SLICE_STATEMENTS.p());
        if max_extra > 0 && Random::chance(r, Tunable::call(SPLICE_SLICE_CHANCE.p())) {
            let donor_slot = Builder::slot_of(donor, donor_stmt);
            if BuilderSlot::valid(&raw const donor_slot) && donor_slot.index > 0 {
                rt::object!(BuilderContext, dest_ctx = Builder::context_at_slot(b, slot));
                let max_nodes = Tunable::as_int(SPLICE_MAX_DONOR_NODES.p()) as usize;
                let mut idx = donor_slot.index;
                while idx > 0
                    && (vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const slice) as i32)
                        .wrapping_sub(1)
                        < max_extra
                {
                    rt::scoped!(FlatHashSetNode, slice_nodes = FlatHashSetNode::new());
                    for s in rt::values(
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut slice).__i,
                        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut slice).__i,
                    ) {
                        let slice_nodes = &raw mut slice_nodes;
                        walk(s as *mut Node, move |n: *mut Node| -> bool {
                            raw_hash_set_2::<FlatHashSetPolicy<*const Node>>::insert_0::<*mut Node>(
                                slice_nodes as *mut raw_hash_set_2<FlatHashSetPolicy<*const Node>>,
                                &raw const n,
                            );
                            true
                        });
                    }
                    rt::scoped!(FlatHashSetBinding_2, needed = FlatHashSetBinding_2::new());
                    for s in rt::values(
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut slice).__i,
                        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut slice).__i,
                    ) {
                        let slice_nodes = &raw mut slice_nodes;
                        let needed = &raw mut needed;
                        walk(s as *mut Node, move |n: *mut Node| -> bool {
                            let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>(n);
                            if !id.is_null() {
                                let binding = ScopeAnalysis::binding_of(donor_scopes, id);
                                if !binding.is_null() && !eq((*binding).name, string_view::of(c"arguments")) {
                                    let mut declared_in_slice = false;
                                    for d in rt::values(
                                        vector::<*mut Identifier, allocator<*mut Identifier>>::begin_mut(
                                            &raw mut (*binding).declarations,
                                        )
                                        .__i,
                                        vector::<*mut Identifier, allocator<*mut Identifier>>::end_mut(
                                            &raw mut (*binding).declarations,
                                        )
                                        .__i,
                                    ) {
                                        if raw_hash_set_2::<FlatHashSetPolicy<*const Node>>::count::<
                                            *mut Identifier,
                                            (),
                                            (),
                                            HashEqHash<*const Node>,
                                        >(
                                            slice_nodes as *const raw_hash_set_2<FlatHashSetPolicy<*const Node>>,
                                            &raw const d,
                                        ) != 0
                                        {
                                            declared_in_slice = true;
                                            break;
                                        }
                                    }
                                    if !declared_in_slice {
                                        raw_hash_set_2::<FlatHashSetPolicy<*mut Binding>>::insert(
                                            needed as *mut raw_hash_set_2<FlatHashSetPolicy<*mut Binding>>,
                                            binding,
                                        );
                                    }
                                }
                            }
                            true
                        });
                    }
                    if raw_hash_set_2::<FlatHashSetPolicy<*mut Binding>>::empty(&raw const needed.base) {
                        break;
                    }
                    idx -= 1;
                    let prev = *vector::<*mut Statement, allocator<*mut Statement>>::index_mut(donor_slot.list, idx);
                    if is_directive(prev)
                        || (*prev).base.is::<{ EmptyStatement::KIND as u8 }>()
                        || (*prev).base.is::<{ BreakStatement::KIND as u8 }>()
                        || (*prev).base.is::<{ ContinueStatement::KIND as u8 }>()
                        || (*prev).base.is::<{ ReturnStatement::KIND as u8 }>()
                        || (*prev).base.is::<{ DebuggerStatement::KIND as u8 }>()
                    {
                        continue;
                    }
                    let vd =
                        Node::as_mut::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(prev as *mut Node);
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
                    walk(prev as *mut Node, {
                        let needed = &raw mut needed;
                        let declares_needed = &raw mut declares_needed;
                        let uses_needed = &raw mut uses_needed;
                        move |n: *mut Node| -> bool {
                            let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>(n);
                            if !id.is_null() {
                                let binding = ScopeAnalysis::binding_of(donor_scopes, id);
                                if !binding.is_null()
                                    && raw_hash_set_2::<FlatHashSetPolicy<*mut Binding>>::count::<
                                        *mut Binding,
                                        (),
                                        (),
                                        HashEqHash<*mut Binding>,
                                    >(
                                        needed as *const raw_hash_set_2<FlatHashSetPolicy<*mut Binding>>,
                                        &raw const binding,
                                    ) != 0
                                {
                                    if !eq_wrap_iter::<*mut Identifier>(
                                        find_wrap_iter::<*mut *mut Identifier, *mut Identifier>(
                                            vector::<*mut Identifier, allocator<*mut Identifier>>::begin_mut(
                                                &raw mut (*binding).declarations,
                                            ),
                                            vector::<*mut Identifier, allocator<*mut Identifier>>::end_mut(
                                                &raw mut (*binding).declarations,
                                            ),
                                            &raw const id,
                                        ),
                                        vector::<*mut Identifier, allocator<*mut Identifier>>::end_mut(
                                            &raw mut (*binding).declarations,
                                        ),
                                    ) {
                                        *declares_needed = true;
                                    } else {
                                        *uses_needed = true;
                                    }
                                }
                            }
                            true
                        }
                    });
                    if declares_needed
                        || (uses_needed && Random::chance(r, Tunable::call(SPLICE_MUTATING_STATEMENT_CHANCE.p())))
                    {
                        vector::<*mut Statement, allocator<*mut Statement>>::insert_copy(
                            &raw mut slice,
                            __wrap_iter::<*const *mut Statement>::from_ptr(vector::<
                                *mut Statement,
                                allocator<*mut Statement>,
                            >::begin_mut(
                                &raw mut slice
                            )),
                            &raw const prev,
                        );
                    }
                }
            }
        }
        // Nodes inside the donor slice.
        rt::scoped!(FlatHashSetNode, inside = FlatHashSetNode::new());
        for s in rt::values(
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut slice).__i,
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut slice).__i,
        ) {
            let inside = &raw mut inside;
            walk(s as *mut Node, move |n: *mut Node| -> bool {
                raw_hash_set_2::<FlatHashSetPolicy<*const Node>>::insert_0::<*mut Node>(
                    inside as *mut raw_hash_set_2<FlatHashSetPolicy<*const Node>>,
                    &raw const n,
                );
                true
            });
        }
        // Clone and map donor nodes to clone nodes.
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            clones = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        vector::<*mut Statement, allocator<*mut Statement>>::reserve(
            &raw mut clones,
            vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const slice),
        );
        rt::scoped!(FlatHashMapNode, to_clone = FlatHashMapNode::new());
        let mut total_nodes: usize = 0;
        for s in rt::values(
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut slice).__i,
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut slice).__i,
        ) {
            let clone = Tree::clone_node::<Statement>(t, s);
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut clones, clone);
            let to_clone = &raw mut to_clone;
            parallel_walk(s as *mut Node, clone as *mut Node, move |a: *mut Node, c: *mut Node| {
                *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*const Node, *mut Node>>>::index_flat_hash_map_policy_2::<*mut Node>(to_clone as *mut raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<*const Node, *mut Node>>>, &raw const a) = c;
            });
            total_nodes = total_nodes.wrapping_add(count_nodes(s as *const Node));
        }
        // Classify bindings touched by the donor. They are collected in the
        // order of their first occurrence in the (source-ordered) walk so that
        // the renaming below is deterministic for a given seed.
        rt::scoped!(
            vector<*mut Binding, allocator<*mut Binding>>,
            internal = vector::<*mut Binding, allocator<*mut Binding>>::new()
        );
        rt::scoped!(
            vector<*mut Binding, allocator<*mut Binding>>,
            external = vector::<*mut Binding, allocator<*mut Binding>>::new()
        );
        rt::scoped!(FlatHashSetBinding_2, seen = FlatHashSetBinding_2::new());
        for s in rt::values(
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut slice).__i,
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut slice).__i,
        ) {
            let seen = &raw mut seen;
            let inside = &raw mut inside;
            let internal = &raw mut internal;
            let external = &raw mut external;
            walk(s as *mut Node, move |n: *mut Node| -> bool {
                let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>(n);
                if !id.is_null() {
                    let binding = ScopeAnalysis::binding_of(donor_scopes, id);
                    if binding.is_null()
                        || !raw_hash_set_2::<FlatHashSetPolicy<*mut Binding>>::insert(
                            seen as *mut raw_hash_set_2<FlatHashSetPolicy<*mut Binding>>,
                            binding,
                        )
                        .second
                    {
                        return true;
                    }
                    let mut declared_inside = false;
                    for d in rt::values(
                        vector::<*mut Identifier, allocator<*mut Identifier>>::begin_mut(
                            &raw mut (*binding).declarations,
                        )
                        .__i,
                        vector::<*mut Identifier, allocator<*mut Identifier>>::end_mut(
                            &raw mut (*binding).declarations,
                        )
                        .__i,
                    ) {
                        if raw_hash_set_2::<FlatHashSetPolicy<*const Node>>::count::<
                            *mut Identifier,
                            (),
                            (),
                            HashEqHash<*const Node>,
                        >(
                            inside as *const raw_hash_set_2<FlatHashSetPolicy<*const Node>>, &raw const d
                        ) != 0
                        {
                            declared_inside = true;
                        }
                    }
                    vector::<*mut Binding, allocator<*mut Binding>>::push_back_copy(
                        if declared_inside { internal } else { external },
                        binding,
                    );
                }
                true
            });
        }
        // Names in the destination and in the donor must not collide with fresh
        // names.
        Builder::reserve_names(b, ScopeAnalysis::all_names(donor_scopes));
        let dest_names = ScopeAnalysis::all_names(Builder::scopes(b));
        rt::object!(
            FlatHashSetStringView,
            used_names = FlatHashSetStringView::construct::<
                raw_hash_set_const_iterator<raw_hash_set_iterator<FlatHashSetPolicy<string_view>, string_view>>,
                *const StringHash,
                *const StringEq,
                *const allocator<string_view>,
                false,
            >(
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::begin::<string_view>(
                    dest_names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>
                ),
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::end::<string_view>(
                    dest_names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>
                ),
                0,
                &rt::zeroed!(StringHash),
                &rt::zeroed!(StringEq),
                &rt::zeroed!(allocator<string_view>)
            )
        );
        rt::object!(vector<Variable, allocator<Variable>>, visible = Builder::visible_at_slot(b, slot));
        let to_clone = &raw mut to_clone;
        let rename = move |binding: *mut Binding, new_name: string_view| {
            let interned = Tree::intern(t, new_name);
            for d in rt::values(
                vector::<*mut Identifier, allocator<*mut Identifier>>::begin_mut(&raw mut (*binding).declarations).__i,
                vector::<*mut Identifier, allocator<*mut Identifier>>::end_mut(&raw mut (*binding).declarations).__i,
            ) {
                let it = raw_hash_set_2::<FlatHashMapPolicy<*const Node, *mut Node>>::find_mut::<
                    *mut Identifier,
                    map_slot_type<*const Node, *mut Node>,
                    (),
                    (),
                    HashEqHash<*const Node>,
                >(&raw mut (*to_clone).base.base, &raw const d);
                if ne::<FlatHashMapPolicy<*const Node, *mut Node>, map_slot_type<*const Node, *mut Node>>(
                    &raw const it,
                    &raw_hash_set_2::<FlatHashMapPolicy<*const Node, *mut Node>>::end_mut::<
                        map_slot_type<*const Node, *mut Node>,
                    >(&raw mut (*to_clone).base.base),
                ) {
                    (*Node::cast_mut::<Identifier>((*RawHashSetIteratorNode::arrow(&raw const it)).second)).name =
                        interned;
                }
            }
            for ref_ in rt::values(
                vector::<*mut Identifier, allocator<*mut Identifier>>::begin_mut(&raw mut (*binding).references).__i,
                vector::<*mut Identifier, allocator<*mut Identifier>>::end_mut(&raw mut (*binding).references).__i,
            ) {
                let it = raw_hash_set_2::<FlatHashMapPolicy<*const Node, *mut Node>>::find_mut::<
                    *mut Identifier,
                    map_slot_type<*const Node, *mut Node>,
                    (),
                    (),
                    HashEqHash<*const Node>,
                >(&raw mut (*to_clone).base.base, &raw const ref_);
                if ne::<FlatHashMapPolicy<*const Node, *mut Node>, map_slot_type<*const Node, *mut Node>>(
                    &raw const it,
                    &raw_hash_set_2::<FlatHashMapPolicy<*const Node, *mut Node>>::end_mut::<
                        map_slot_type<*const Node, *mut Node>,
                    >(&raw mut (*to_clone).base.base),
                ) {
                    (*Node::cast_mut::<Identifier>((*RawHashSetIteratorNode::arrow(&raw const it)).second)).name =
                        interned;
                }
            }
        };
        let mut renamed: i32 = 0;
        let mut rewired: i32 = 0;
        let mut declared: i32 = 0;
        for binding in rt::values(
            vector::<*mut Binding, allocator<*mut Binding>>::begin_mut(&raw mut internal).__i,
            vector::<*mut Binding, allocator<*mut Binding>>::end_mut(&raw mut internal).__i,
        ) {
            if eq((*binding).name, string_view::of(c"arguments")) {
                continue;
            }
            if raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count::<
                string_view,
                string_view,
                FlatHashSetPolicy<string_view>,
                StringHash,
            >(
                used_names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>, &raw const (*binding).name
            ) != 0
            {
                let fresh = Builder::fresh_name(b, (*binding).name);
                rename(binding, fresh);
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert(
                    used_names as *mut raw_hash_set_2<FlatHashSetPolicy<string_view>>,
                    fresh,
                );
                renamed = renamed.wrapping_add(1);
            } else {
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert(
                    used_names as *mut raw_hash_set_2<FlatHashSetPolicy<string_view>>,
                    (*binding).name,
                );
            }
        }
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            prologue = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        for binding in rt::values(
            vector::<*mut Binding, allocator<*mut Binding>>::begin_mut(&raw mut external).__i,
            vector::<*mut Binding, allocator<*mut Binding>>::end_mut(&raw mut external).__i,
        ) {
            if eq((*binding).name, string_view::of(c"arguments")) {
                continue;
            }
            let type_ = Builder::guess_type_binding(donor, binding);
            rt::scoped!(
                vector<*const Variable, allocator<*const Variable>>,
                options = vector::<*const Variable, allocator<*const Variable>>::new()
            );
            for v in rt::each(
                vector::<Variable, allocator<Variable>>::begin_mut(visible).__i,
                vector::<Variable, allocator<Variable>>::end_mut(visible).__i,
            ) {
                if eq((*v).name, string_view::of(c"arguments")) {
                    continue;
                }
                if (*binding).assigned && (*v).is_constant {
                    continue;
                }
                if matches!(type_, JsType::Unknown) || (*v).type_ == type_ {
                    vector::<*const Variable, allocator<*const Variable>>::push_back_move(&raw mut options, v);
                }
            }
            if vector::<*const Variable, allocator<*const Variable>>::empty(&raw const options)
                && Random::chance(r, Tunable::call(SPLICE_ANY_TYPE_REWIRE_CHANCE.p()))
            {
                for v in rt::each(
                    vector::<Variable, allocator<Variable>>::begin_mut(visible).__i,
                    vector::<Variable, allocator<Variable>>::end_mut(visible).__i,
                ) {
                    if eq((*v).name, string_view::of(c"arguments")) || ((*binding).assigned && (*v).is_constant) {
                        continue;
                    }
                    vector::<*const Variable, allocator<*const Variable>>::push_back_move(&raw mut options, v);
                }
            }
            if !vector::<*const Variable, allocator<*const Variable>>::empty(&raw const options) {
                let choice = *vector::<*const Variable, allocator<*const Variable>>::index_mut(
                    &raw mut options,
                    Random::index(r, vector::<*const Variable, allocator<*const Variable>>::size(&raw const options)),
                );
                rename(binding, (*choice).name);
                rewired = rewired.wrapping_add(1);
            } else {
                // Declare a stand-in before the spliced statement.
                let name: string_view = if raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count::<
                    string_view,
                    string_view,
                    FlatHashSetPolicy<string_view>,
                    StringHash,
                >(
                    used_names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>,
                    &raw const (*binding).name,
                ) != 0
                {
                    Builder::fresh_name(b, (*binding).name)
                } else {
                    Tree::intern(t, (*binding).name)
                };
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert(
                    used_names as *mut raw_hash_set_2<FlatHashSetPolicy<string_view>>,
                    name,
                );
                if !eq(name, (*binding).name) {
                    rename(binding, name);
                }
                rt::object!(GenContext, gen_ = context_for_slot(b, slot, ctx));
                let mut cg = CodeGen::new(gen_);
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    &raw mut prologue,
                    let_(t, name, CodeGen::literal(&raw mut cg, type_)) as *mut Statement,
                );
                declared = declared.wrapping_add(1);
            }
        }
        for c in rt::values(
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut clones).__i,
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut clones).__i,
        ) {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut prologue, c);
        }
        Builder::insert_all(b, slot, &raw const prologue);
        {
            rt::temp!(t_2, string);
            string_printf(
                t_2.p(),
                c"spliced %s (%zu stmts, %zu nodes; %d renamed, %d rewired, %d declared)".as_ptr(),
                rt::va!(
                    (*donor_stmt).base.kind_name(),
                    vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const slice),
                    total_nodes,
                    renamed,
                    rewired,
                    declared
                ),
            );
            string::assign_move(&raw mut (*ctx).detail, t_2.live());
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpliceMutatorVtable {
    pub destroy: unsafe fn(*mut SpliceMutator),
    pub delete: unsafe fn(*mut SpliceMutator),
    pub description: unsafe fn(*const SpliceMutator) -> string_view,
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

rt::forward!(SpliceMutator as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(SpliceMutatorMutateClosure as CallWithSeed<*mut Node, bool, 0, 0>: call(this: *const Self, n: *mut Node) -> bool = Self::call);

// --- Combine mutator
// -----------------------------------------------------------------------

pub static COMBINE_IIFE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_iife_chance() {
    Tunable::construct(
        COMBINE_IIFE_CHANCE.p(),
        string_view::of(c"mutators.Combine.iife_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of merging the partner program as an IIFE rather than flat at the top level"),
    );
}

pub static COMBINE_SLOT_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_slot_attempts() {
    Tunable::construct(
        COMBINE_SLOT_ATTEMPTS.p(),
        string_view::of(c"mutators.Combine.slot_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"insertion slots drawn to find one whose strictness suits the partner program"),
    );
}

pub static COMBINE_IIFE_AT_END_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_iife_at_end_chance() {
    Tunable::construct(
        COMBINE_IIFE_AT_END_CHANCE.p(),
        string_view::of(c"mutators.Combine.iife_at_end_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the IIFE goes at the end of the program rather than at a random slot"),
    );
}

pub static COMBINE_FLAT_AT_END_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_flat_at_end_chance() {
    Tunable::construct(
        COMBINE_FLAT_AT_END_CHANCE.p(),
        string_view::of(c"mutators.Combine.flat_at_end_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that the flat merge is appended at the end rather than at a random top-level index",
        ),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineMutator {
    pub base: Mutator,
}

impl CombineMutator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CombineMutatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutator::destroy(this as *mut Mutator); }
}

rt::forward!(CombineMutator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CombineMutator {
    /// Fuzzilli: CombineMutator, weight 1, one program per application.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutator::construct(
            this as *mut Mutator,
            &mut rt::scoped(string::with_s(c"Combine".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"merges another whole program in (as an IIFE or flat with renaming)"),
            1.0,
            true,
            1,
        );
        (*this).base.base.vptr = rt::table!(COMBINE_MUTATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn mutate(this: *mut Self, b: *mut Builder, ctx: *mut MutationContext) -> bool {
        if eq_x_const::<program::Program>((*ctx).partner, std::ptr::null_mut::<rt::c_void>()) {
            return false;
        }
        let r = Builder::rng(b);
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, donor_tree = program::Program::copy_tree((*ctx).partner.arrow()));
        let mut donor_rng = Random::fork(r);
        rt::object!(donor = Builder::construct(donor_tree.get(), &raw mut donor_rng));
        let donor_root = Builder::root(donor);
        if vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const (*donor_root).body) {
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
                            index: vector::<*mut Statement, allocator<*mut Statement>>::size(
                                &raw const (*Builder::root(b)).body,
                            ),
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
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                body = vector::<*mut Statement, allocator<*mut Statement>>::new()
            );
            vector::<*mut Statement, allocator<*mut Statement>>::reserve(
                &raw mut body,
                vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const (*donor_root).body),
            );
            for s in rt::values(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut (*donor_root).body).__i,
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut (*donor_root).body).__i,
            ) {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    &raw mut body,
                    Tree::clone_node::<Statement>(t, s),
                );
            }
            let fn_ = function(
                t,
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
                false,
                false,
            ) as *mut Expression;
            Builder::insert(
                b,
                &raw const slot,
                expr_stmt(
                    t,
                    call(t, fn_, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0)
                        as *mut Expression,
                ) as *mut Statement,
            );
            {
                rt::temp!(t_2, string);
                string_printf(
                    t_2.p(),
                    c"combined as IIFE (%zu statements)".as_ptr(),
                    rt::va!(vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const (*donor_root).body)),
                );
                string::assign_move(&raw mut (*ctx).detail, t_2.live());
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
        rt::scoped!(
            vector<*mut Binding, allocator<*mut Binding>>,
            clashing = vector::<*mut Binding, allocator<*mut Binding>>::new()
        );
        let range = &raw mut (*ScopeAnalysis::root(donor_scopes)).bindings;
        for binding in rt::values(
            vector::<*mut Binding, allocator<*mut Binding>>::begin_mut(range).__i,
            vector::<*mut Binding, allocator<*mut Binding>>::end_mut(range).__i,
        ) {
            if raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count::<
                string_view,
                string_view,
                FlatHashSetPolicy<string_view>,
                StringHash,
            >(
                dest_names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>, &raw const (*binding).name
            ) != 0
            {
                vector::<*mut Binding, allocator<*mut Binding>>::push_back_copy(&raw mut clashing, binding);
            }
        }
        for binding in rt::values(
            vector::<*mut Binding, allocator<*mut Binding>>::begin_mut(&raw mut clashing).__i,
            vector::<*mut Binding, allocator<*mut Binding>>::end_mut(&raw mut clashing).__i,
        ) {
            rename_binding(donor_tree.get(), binding, Builder::fresh_name(b, (*binding).name));
            renamed = renamed.wrapping_add(1);
        }
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            statements = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        for s in rt::values(
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut (*donor_root).body).__i,
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut (*donor_root).body).__i,
        ) {
            if is_directive(s) {
                continue;
            }
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut statements,
                Tree::clone_node::<Statement>(t, s),
            );
        }
        if vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const statements) {
            return false;
        }
        let dest = &raw mut (*Builder::root(b)).body;
        let mut first: usize = 0;
        while first < vector::<*mut Statement, allocator<*mut Statement>>::size(dest)
            && is_directive(*vector::<*mut Statement, allocator<*mut Statement>>::index_mut(dest, first))
        {
            first += 1;
        }
        let index: usize = if Random::chance(r, Tunable::call(COMBINE_FLAT_AT_END_CHANCE.p())) {
            vector::<*mut Statement, allocator<*mut Statement>>::size(dest)
        } else {
            Random::range(r, first as isize, vector::<*mut Statement, allocator<*mut Statement>>::size(dest) as isize)
                as usize
        };
        let mut slot = BuilderSlot { list: dest, index, owner: Builder::root(b) as *mut Node };
        Builder::insert_all(b, &raw const slot, &raw const statements);
        {
            rt::temp!(t_2, string);
            string_printf(
                t_2.p(),
                c"combined flat (%zu statements, %d renamed)".as_ptr(),
                rt::va!(vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const statements), renamed),
            );
            string::assign_move(&raw mut (*ctx).detail, t_2.live());
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombineMutatorVtable {
    pub destroy: unsafe fn(*mut CombineMutator),
    pub delete: unsafe fn(*mut CombineMutator),
    pub description: unsafe fn(*const CombineMutator) -> string_view,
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

rt::forward!(CombineMutator as Construct: construct(this: *mut Self) = Self::construct);

impl MutatorSet {
    // --- MutatorSet
    // ------------------------------------------------------------------------------

    pub unsafe fn create_default() -> unique_ptr<Self, default_delete<Self>> {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, set = make_unique::<Self, unique_ptr<Self, default_delete<Self>>>(Self::new()));
        let add = {
            let set = &raw const set;
            move |mut m: unique_ptr<Mutator, default_delete<Mutator>>| {
                let _m = rt::guard(&raw mut m);
                vector::<*mut Mutator, allocator<*mut Mutator>>::push_back_move(
                    &raw mut (*(*set).arrow()).candidates,
                    m.get(),
                );
                VectorMutator::push_back(&raw mut (*(*set).arrow()).mutators, &raw mut m);
            }
        };
        // Fuzzilli: CodeGenMutator, weight 2, 1-3 insertion points per
        // application, each with about five instructions' worth of new code
        // (defaultCodeGenerationAmount) = 1-3 generator outputs here.
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<InsertMutator, default_delete<InsertMutator>>,
            InsertMutator,
        >(
            &mut rt::scoped(make_unique_0(
                rt::literal(b"CodeGen\0"),
                rt::literal(b"inserts freshly generated statements\0"),
                &mut 2,
                &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                &mut false,
                /* min_count= */ &mut 1,
                /* extra_count= */ &mut 2,
                /* at_top= */ &mut false,
                /* max_simultaneous= */ &mut 3,
            ))
            .0,
        ));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<ExploreMutator, default_delete<ExploreMutator>>,
            ExploreMutator,
        >(&mut rt::scoped(make_unique_2::<ExploreMutator>()).0));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<ProbingMutator, default_delete<ProbingMutator>>,
            ProbingMutator,
        >(&mut rt::scoped(make_unique_2::<ProbingMutator>()).0));
        // Weight 0: never picked at random; the worker applies it to the parent of
        // every mutation chain so that the mutators have fresh values to work with
        // (10-15 values, like Fuzzilli's buildPrefix()). Only generators that
        // cannot throw, in a context that makes CodeGen produce values that cannot
        // throw: an exception in the prefix would fail every mutant of the chain.
        rt::scoped!(vector<string, allocator<string>>, prefix_generators = {
            rt::temp!(t, [string; 12]);
            let a = t.p() as *mut string;
            *a = string::with_s(c"IntegerDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(1) = string::with_s(c"FloatDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(2) = string::with_s(c"StringDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(3) = string::with_s(c"BooleanDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(4) = string::with_s(c"BigIntDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(5) = string::with_s(c"RegExpDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(6) = string::with_s(c"SymbolDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(7) = string::with_s(c"ArrayDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(8) = string::with_s(c"ObjectDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(9) = string::with_s(c"TypedArrayDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(10) = string::with_s(c"ArrowDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            *a.add(11) = string::with_s(c"TemplateDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<string>::of(t.live()))
        });
        let range = cannot_throw_value_generators();
        for name in rt::each(
            vector::<string, allocator<string>>::begin(range).__i,
            vector::<string, allocator<string>>::end(range).__i,
        ) {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut prefix_generators, name);
        }
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<InsertMutator, default_delete<InsertMutator>>,
            InsertMutator,
        >(
            &mut rt::scoped(make_unique_bool(
                rt::literal(b"Prefix\0"),
                rt::literal(b"fresh value declarations at the top of a mutation chain's parent\0"),
                &mut 0,
                &raw mut prefix_generators,
                &mut false,
                /* min_count= */ &mut 10,
                /* extra_count= */ &mut 5,
                /* at_top= */ &mut true,
                /* max_simultaneous= */ &mut 1,
                /* cannot_throw= */ &mut true,
            ))
            .0,
        ));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<SpliceMutator, default_delete<SpliceMutator>>,
            SpliceMutator,
        >(&mut rt::scoped(make_unique_2::<SpliceMutator>()).0));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<CombineMutator, default_delete<CombineMutator>>,
            CombineMutator,
        >(&mut rt::scoped(make_unique_2::<CombineMutator>()).0));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<InputMutator, default_delete<InputMutator>>,
            InputMutator,
        >(&mut rt::scoped(make_unique_2::<InputMutator>()).0));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<OperationMutator, default_delete<OperationMutator>>,
            OperationMutator,
        >(&mut rt::scoped(make_unique_2::<OperationMutator>()).0));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<ExpressionMutator, default_delete<ExpressionMutator>>,
            ExpressionMutator,
        >(&mut rt::scoped(make_unique_2::<ExpressionMutator>()).0));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<CallMutator, default_delete<CallMutator>>,
            CallMutator,
        >(&mut rt::scoped(make_unique_2::<CallMutator>()).0));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<RemoveMutator, default_delete<RemoveMutator>>,
            RemoveMutator,
        >(&mut rt::scoped(make_unique_2::<RemoveMutator>()).0));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<WrapMutator, default_delete<WrapMutator>>,
            WrapMutator,
        >(&mut rt::scoped(make_unique_2::<WrapMutator>()).0));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<DuplicateMutator, default_delete<DuplicateMutator>>,
            DuplicateMutator,
        >(&mut rt::scoped(make_unique_2::<DuplicateMutator>()).0));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
            unique_ptr<ReorderMutator, default_delete<ReorderMutator>>,
            ReorderMutator,
        >(&mut rt::scoped(make_unique_2::<ReorderMutator>()).0));
        // No Fuzzilli counterpart as a mutator (Fuzzilli reaches the JIT through
        // its code generators, which CodeGen also has): weight 0 by default.
        {
            rt::temp!(t, [string; 8]);
            rt::temp!(t_2, vector<string, allocator<string>>);
            rt::temp!(t_3, unique_ptr<InsertMutator, default_delete<InsertMutator>>);
            *t_3.p() = make_unique_string(
                rt::literal(b"JitStress\0"),
                rt::literal(b"inserts JIT tiering/deopt/GC idioms around existing functions\0"),
                &mut 0,
                {
                    let a = t.p() as *mut string;
                    *a = string::with_s(c"JitOptimize".as_ptr(), rt::zeroed!(allocator<i8>));
                    *a.add(1) = string::with_s(c"JitBaseline".as_ptr(), rt::zeroed!(allocator<i8>));
                    *a.add(2) = string::with_s(c"Deopt".as_ptr(), rt::zeroed!(allocator<i8>));
                    *a.add(3) = string::with_s(c"OsrLoop".as_ptr(), rt::zeroed!(allocator<i8>));
                    *a.add(4) = string::with_s(c"NativeCall".as_ptr(), rt::zeroed!(allocator<i8>));
                    *a.add(5) = string::with_s(c"Gc".as_ptr(), rt::zeroed!(allocator<i8>));
                    *a.add(6) = string::with_s(c"ElementsKind".as_ptr(), rt::zeroed!(allocator<i8>));
                    *a.add(7) = string::with_s(c"ShapeChange".as_ptr(), rt::zeroed!(allocator<i8>));
                    *t_2.p() = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                        initializer_list::<string>::of(t.live()),
                    );
                    t_2.live()
                },
                &mut true,
            );
            add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr::<
                unique_ptr<InsertMutator, default_delete<InsertMutator>>,
                InsertMutator,
            >(t_3.live()));
        }
        rt::scoped!(string, error = string::new());
        if !Self::set_selector(
            set.arrow(),
            UniquePtrMutatorSelector::from_unique_ptr::<UniquePtrMutatorWeightedSelector, WeightedSelector<Mutator>>(
                &mut rt::scoped(make_unique_with_args_string_pair::<8, Mutator>(
                    rt::literal(b"mutator\0"),
                    &mut rt::scoped(VectorStringPairF64::new()).0,
                ))
                .0,
            ),
            &raw mut error,
        ) {
            redline_error!(
                c"mutators".as_ptr(),
                c"default mutator strategy: %s".as_ptr(),
                string::c_str(&raw const error)
            );
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr::new_move(&raw mut set)
    }

    /// Number of fresh values the Prefix mutator declares: min_values plus
    /// 0..extra_values (FuzzConfig::prefix_min_values/prefix_extra_values).
    pub unsafe fn configure_prefix(this: *mut Self, min_values: i32, extra_values: i32) -> bool {
        let prefix = Self::find(this, string_view::of(c"Prefix"));
        !prefix.is_null() && Mutator::dyn_set_insert_counts(prefix, min_values, extra_values)
    }

    /// Installs a selection strategy and initializes it with the mutators
    /// (weight names are validated here). Returns false with *error set.
    pub unsafe fn set_selector(this: *mut Self, mut selector: UniquePtrMutatorSelector, error: *mut string) -> bool {
        let _selector = rt::guard(&raw mut selector);
        if !Selector::<Mutator>::dyn_initialize(selector.arrow(), &raw const (*this).candidates, error) {
            return false;
        }
        UniquePtrMutatorSelector::assign_move::<*mut Mutator, (), ()>(&raw mut (*this).selector, &raw mut selector);
        true
    }

    pub unsafe fn find(this: *const Self, name: string_view) -> *mut Mutator {
        for m in rt::each(
            VectorMutator::begin(&raw const (*this).mutators).__i,
            VectorMutator::end(&raw const (*this).mutators).__i,
        ) {
            if eq(name, string::to_string_view(Component::name((*m).arrow() as *const Component))) {
                return (*m).get();
            }
        }
        std::ptr::null_mut::<Mutator>()
    }

    pub unsafe fn names(ret: *mut vector<string, allocator<string>>, this: *const Self) {
        *ret = vector::<string, allocator<string>>::new();
        let _names = rt::guard(ret);
        vector::<string, allocator<string>>::reserve(ret, VectorMutator::size(&raw const (*this).mutators));
        for m in rt::each(
            VectorMutator::begin(&raw const (*this).mutators).__i,
            VectorMutator::end(&raw const (*this).mutators).__i,
        ) {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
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
            Selector::<Mutator>::pick::<*mut Mutator>((*this).selector.arrow(), &raw const (*this).candidates, rng, {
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
            *vector::<*mut Mutator, allocator<*mut Mutator>>::index(&raw const (*this).candidates, index)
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

rt::forward!(MutatorSetPickClosure as CallWithSeed<*const Mutator, bool, 0, 0>: call(this: *const Self, m: *const Mutator) -> bool = Self::call);

// --- selection strategies for mutators -------------------------------------
//
// To add one: derive from Selector<Mutator>, then add a Register() line
// below. Parameters are declared in the Entry so that the configuration is
// validated before the fuzzer starts.

pub unsafe fn register_builtin_selectors(registry: *mut SelectorRegistry<Mutator>) {
    {
        rt::temp!(t, SelectorRegistryEntry<Mutator>);
        let v = t.p();
        (*v).name = string::with_t(*WEIGHTED_SELECTOR_NAME.p(), rt::zeroed!(allocator<i8>));
        (*v).doc = string::with_s(
            c"one weighted random draw among the eligible mutators".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        WeightedSelector::<Mutator>::specs(&raw mut (*v).params);
        (*v).factory = Some(|params: *const JsonValue, error: *mut string| -> UniquePtrMutatorSelector {
            rt::scoped!(VectorStringPairF64, overrides = VectorStringPairF64::new());
            if !read_weight_overrides(params, &raw mut overrides, error) {
                return UniquePtrMutatorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            // Names are checked against the mutators in
            // Initialize().
            UniquePtrMutatorSelector::from_unique_ptr::<UniquePtrMutatorWeightedSelector, WeightedSelector<Mutator>>(
                &mut rt::scoped(make_unique_with_args_string_pair::<8, Mutator>(
                    rt::literal(b"mutator\0"),
                    &raw mut overrides,
                ))
                .0,
            )
        });
        SelectorRegistry::<Mutator>::register(registry, t.live());
    }
    SelectorRegistry::<Mutator>::set_default(registry, *WEIGHTED_SELECTOR_NAME.p());
    {
        rt::temp!(t, SelectorRegistryEntry<Mutator>);
        let v = t.p();
        (*v).name = string::with_t(*ADAPTIVE_SELECTOR_NAME.p(), rt::zeroed!(allocator<i8>));
        (*v).doc = string::with_s(
            c"weighted draw whose weights follow each mutator's recent yield (new corpus programs per execution)"
                .as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        AdaptiveSelector::<Mutator>::specs(&raw mut (*v).params);
        (*v).factory = Some(|params: *const JsonValue, error: *mut string| -> UniquePtrMutatorSelector {
            rt::scoped!(VectorStringPairF64, overrides = VectorStringPairF64::new());
            if !read_weight_overrides(params, &raw mut overrides, error) {
                return UniquePtrMutatorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            let mut p = AdaptiveSelector::<Mutator>::read_params(params);
            if !AdaptiveSelector::<Mutator>::validate(&raw const p, error) {
                return UniquePtrMutatorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            UniquePtrMutatorSelector::from_unique_ptr::<UniquePtrMutatorAdaptiveSelector, AdaptiveSelector<Mutator>>(
                &mut rt::scoped(make_unique_with_args_i8::<8, Mutator>(
                    rt::literal(b"mutator\0"),
                    &raw mut overrides,
                    &raw mut p,
                ))
                .0,
            )
        });
        SelectorRegistry::<Mutator>::register(registry, t.live());
    }
}

impl MutatorSet {
    pub unsafe fn components(ret: *mut vector<*const Component, allocator<*const Component>>, this: *const Self) {
        *ret = vector::<*const Component, allocator<*const Component>>::new();
        let _components = rt::guard(ret);
        vector::<*const Component, allocator<*const Component>>::reserve(
            ret,
            VectorMutator::size(&raw const (*this).mutators),
        );
        for m in rt::each(
            VectorMutator::begin(&raw const (*this).mutators).__i,
            VectorMutator::end(&raw const (*this).mutators).__i,
        ) {
            vector::<*const Component, allocator<*const Component>>::push_back_move(
                ret,
                (*m).get() as *const Component,
            );
        }
        core::mem::forget(_components);
    }
}

impl MutationContext {
    pub unsafe fn construct(this: *mut Self) {
        (*this).parent = ProgramPtr::new();
        (*this).partner = ProgramPtr::new();
        (*this).env = std::ptr::null::<Environment>();
        (*this).generators = std::ptr::null::<GeneratorSet>();
        (*this).detail = string::new();
        (*this).probes = vector::<ExploreProbe, allocator<ExploreProbe>>::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        vector::<ExploreProbe, allocator<ExploreProbe>>::destroy_2(&raw mut (*this).probes);
        string::destroy(&raw mut (*this).detail);
        ProgramPtr::destroy(&raw mut (*this).partner);
        ProgramPtr::destroy(&raw mut (*this).parent);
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
    partner: *const ProgramPtr,
    rng: *mut Random,
    env: *const Environment,
    generators: *const GeneratorSet,
    mut rounds: i32,
    detail: *mut string,
    probes: *mut vector<ExploreProbe, allocator<ExploreProbe>>,
) -> unique_ptr<Tree, default_delete<Tree>> {
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = program::Program::copy_tree(parent));
    rt::object!(builder = Builder::construct(tree.get(), rng));
    rt::object!(ctx = MutationContext::construct());
    ProgramPtr::assign(&raw mut (*ctx).partner, *partner);
    (*ctx).env = env;
    (*ctx).generators = generators;
    let mut applied: i32 = 0;
    rt::scoped!(string, all = string::new());
    // Runtime-assisted mutators instrument once; their probes are completed
    // by the worker.
    if Mutator::dyn_runtime_assisted(mutator) {
        rounds = 1;
    }
    for _ in 0..rounds {
        string::clear(&raw mut (*ctx).detail);
        AtomicBaseTrue::<usize>::post_inc(
            &raw mut (*Component::stats_mut(mutator as *mut Component)).invocations.base,
            0,
        );
        if Mutator::mutate(mutator, builder, ctx) {
            applied = applied.wrapping_add(1);
            if !string::empty(&raw const all) {
                string::add_assign_2(&raw mut all, c"; ".as_ptr());
            }
            string::add_assign(&raw mut all, &raw const (*ctx).detail);
        }
    }
    if applied == 0 {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats_mut(mutator as *mut Component)).produced.base, 0);
    if !detail.is_null() {
        string::assign_str_str_2(detail, &raw const all);
    }
    if !probes.is_null() {
        vector::<ExploreProbe, allocator<ExploreProbe>>::assign_move_move(probes, &raw mut (*ctx).probes);
    }
    unique_ptr::new_move(&raw mut tree)
}
